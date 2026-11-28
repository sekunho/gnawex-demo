use auth::client_ip::ClientIp;
use axum::{
    extract::Request,
    http::{HeaderMap, Method, StatusCode, Uri, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

pub async fn check(req: Request, next: Next) -> Response {
    if is_allowed(req.method(), req.headers(), req.uri()) {
        next.run(req).await
    } else {
        let header = |name: &str| {
            req.headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("-")
                .to_string()
        };
        tracing::warn!(
            event = "csrf_blocked",
            ip = %ClientIp::from_request(req.headers(), req.extensions()),
            method = %req.method(),
            path = %req.uri().path(),
            sec_fetch_site = %header("sec-fetch-site"),
            origin = %header("origin"),
            "blocked cross-site request"
        );
        html::PageError::new(
            StatusCode::FORBIDDEN,
            "This request came from another site, so it was blocked",
        )
        .into_response()
    }
}

fn is_allowed(method: &Method, headers: &HeaderMap, uri: &Uri) -> bool {
    if matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS) {
        return true;
    }

    if let Some(site) = headers.get("sec-fetch-site") {
        return matches!(site.as_bytes(), b"same-origin" | b"none");
    }

    let Some(origin) = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let host = headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .or_else(|| uri.authority().map(|a| a.as_str()));
    let Some(host) = host else {
        return false;
    };

    origin
        .split_once("://")
        .is_some_and(|(_, origin_host)| origin_host == host)
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderMap, HeaderValue, Method, Uri};

    use super::is_allowed;

    fn headers(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            map.insert(*name, HeaderValue::from_static(value));
        }
        map
    }

    fn check(method: Method, pairs: &[(&'static str, &'static str)]) -> bool {
        is_allowed(&method, &headers(pairs), &Uri::from_static("/login"))
    }

    #[test]
    fn get_is_always_allowed() {
        assert!(check(Method::GET, &[("sec-fetch-site", "cross-site")]));
        assert!(check(Method::GET, &[]));
    }

    #[test]
    fn same_origin_post_is_allowed() {
        assert!(check(Method::POST, &[("sec-fetch-site", "same-origin")]));
    }

    #[test]
    fn user_initiated_post_is_allowed() {
        assert!(check(Method::POST, &[("sec-fetch-site", "none")]));
    }

    #[test]
    fn cross_site_post_is_blocked() {
        assert!(!check(Method::POST, &[("sec-fetch-site", "cross-site")]));
    }

    #[test]
    fn same_site_post_is_blocked() {
        assert!(!check(Method::POST, &[("sec-fetch-site", "same-site")]));
    }

    #[test]
    fn matching_origin_is_allowed_without_fetch_metadata() {
        assert!(check(
            Method::POST,
            &[("origin", "https://app.example"), ("host", "app.example")],
        ));
    }

    #[test]
    fn foreign_origin_is_blocked_without_fetch_metadata() {
        assert!(!check(
            Method::POST,
            &[("origin", "https://evil.example"), ("host", "app.example")],
        ));
    }

    #[test]
    fn post_without_either_header_is_blocked() {
        assert!(!check(Method::POST, &[("host", "app.example")]));
    }
}
