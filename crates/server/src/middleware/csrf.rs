use auth::client_ip::ClientIp;
use axum::{
    extract::Request,
    http::{HeaderMap, Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};

pub async fn check(req: Request, next: Next) -> Response {
    if is_allowed(req.method(), req.headers()) {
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

fn is_allowed(method: &Method, headers: &HeaderMap) -> bool {
    if matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS) {
        return true;
    }

    headers
        .get("sec-fetch-site")
        .is_some_and(|site| matches!(site.as_bytes(), b"same-origin" | b"none"))
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderMap, HeaderValue, Method};

    use super::is_allowed;

    fn headers(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            map.insert(*name, HeaderValue::from_static(value));
        }
        map
    }

    fn check(method: Method, pairs: &[(&'static str, &'static str)]) -> bool {
        is_allowed(&method, &headers(pairs))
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
    fn post_without_fetch_metadata_is_blocked() {
        assert!(!check(
            Method::POST,
            &[("origin", "https://app.example"), ("host", "app.example")],
        ));
    }
}
