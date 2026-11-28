use std::{
    convert::Infallible,
    fmt,
    net::{IpAddr, SocketAddr},
};

use axum::{
    extract::{ConnectInfo, FromRequestParts},
    http::{Extensions, HeaderMap, request::Parts},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClientIp(pub Option<IpAddr>);

impl ClientIp {
    pub fn from_request(headers: &HeaderMap, extensions: &Extensions) -> Self {
        let connection = extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|info| info.0.ip());

        // Ehh... this should be configurable instead of a fixed header but in
        // the future I suppose.
        let header = headers
            .get("fly-client-ip")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse().ok());

        Self(header.or(connection))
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
        Ok(Self::from_request(&parts.headers, &parts.extensions))
    }
}

#[cfg(test)]
mod tests {
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};

    use axum::{
        extract::ConnectInfo,
        http::{Extensions, HeaderMap, HeaderValue},
    };

    use super::ClientIp;

    const LOCAL: IpAddr = IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1));

    fn connected() -> Extensions {
        let mut extensions = Extensions::new();
        extensions.insert(ConnectInfo(SocketAddr::new(LOCAL, 4000)));
        extensions
    }

    #[test]
    fn fly_client_ip_wins_over_the_connection() {
        let mut headers = HeaderMap::new();
        headers.insert("fly-client-ip", HeaderValue::from_static("203.0.113.7"));
        assert_eq!(
            ClientIp::from_request(&headers, &connected()).0,
            Some("203.0.113.7".parse().unwrap())
        );
    }

    #[test]
    fn falls_back_to_the_connection() {
        assert_eq!(
            ClientIp::from_request(&HeaderMap::new(), &connected()).0,
            Some(LOCAL)
        );
    }

    #[test]
    fn garbage_header_falls_back_to_the_connection() {
        let mut headers = HeaderMap::new();
        headers.insert("fly-client-ip", HeaderValue::from_static("not-an-ip"));
        assert_eq!(
            ClientIp::from_request(&headers, &connected()).0,
            Some(LOCAL)
        );
    }

    #[test]
    fn nothing_known_is_none() {
        assert_eq!(
            ClientIp::from_request(&HeaderMap::new(), &Extensions::new()).0,
            None
        );
    }
}
