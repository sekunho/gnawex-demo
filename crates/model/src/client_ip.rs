use std::{convert::Infallible, fmt, net::IpAddr};

use axum_core::extract::FromRequestParts;
use http::{HeaderMap, request::Parts};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClientIp(pub Option<IpAddr>);

impl ClientIp {
    pub fn from_headers(headers: &HeaderMap) -> Self {
        Self(
            headers
                .get("fly-client-ip")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.trim().parse().ok()),
        )
    }
}

impl fmt::Display for ClientIp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(ip) => write!(f, "{ip}"),
            None => write!(f, "unknown"),
        }
    }
}

impl<S: Send + Sync> FromRequestParts<S> for ClientIp {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self::from_headers(&parts.headers))
    }
}

#[cfg(test)]
mod tests {
    use http::{HeaderMap, HeaderValue};

    use super::ClientIp;

    #[test]
    fn reads_fly_client_ip() {
        let mut headers = HeaderMap::new();
        headers.insert("fly-client-ip", HeaderValue::from_static("203.0.113.7"));
        assert_eq!(
            ClientIp::from_headers(&headers).0,
            Some("203.0.113.7".parse().unwrap())
        );
    }

    #[test]
    fn garbage_header_is_none() {
        let mut headers = HeaderMap::new();
        headers.insert("fly-client-ip", HeaderValue::from_static("not-an-ip"));
        assert_eq!(ClientIp::from_headers(&headers).0, None);
    }

    #[test]
    fn missing_header_is_none() {
        assert_eq!(ClientIp::from_headers(&HeaderMap::new()).0, None);
    }
}
