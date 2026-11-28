use std::{net::IpAddr, num::NonZeroU32, sync::Arc, time::Duration};

use axum::{
    extract::{Request, State},
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use governor::{DefaultKeyedRateLimiter, Quota, RateLimiter};

use crate::client_ip::ClientIp;

pub type Limiter = Arc<DefaultKeyedRateLimiter<IpAddr>>;

const PER_MINUTE: NonZeroU32 = NonZeroU32::new(10).unwrap();
const BURST: NonZeroU32 = NonZeroU32::new(5).unwrap();
const CLEANUP_INTERVAL: Duration = Duration::from_secs(60);

pub fn limiter() -> Limiter {
    let limiter = Arc::new(RateLimiter::keyed(
        Quota::per_minute(PER_MINUTE).allow_burst(BURST),
    ));

    let cleanup = limiter.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(CLEANUP_INTERVAL);
        loop {
            interval.tick().await;
            cleanup.retain_recent();
            cleanup.shrink_to_fit();
        }
    });

    limiter
}

pub async fn check(State(limiter): State<Limiter>, req: Request, next: Next) -> Response {
    if req.method() != Method::POST {
        return next.run(req).await;
    }

    let ip = ClientIp::from_request(req.headers(), req.extensions());
    let Some(key) = ip.0 else {
        return next.run(req).await;
    };

    if limiter.check_key(&key).is_ok() {
        next.run(req).await
    } else {
        tracing::warn!(
            event = "ip_rate_limited",
            %ip,
            path = %req.uri().path(),
            "too many requests from ip"
        );
        html::PageError::new(
            StatusCode::TOO_MANY_REQUESTS,
            "Too many attempts. Wait a minute and try again.",
        )
        .into_response()
    }
}

#[cfg(test)]
mod tests {
    use std::net::IpAddr;

    use governor::{Quota, RateLimiter};

    use super::{BURST, PER_MINUTE};

    #[test]
    fn burst_is_allowed_then_blocked_per_ip() {
        let limiter = RateLimiter::keyed(Quota::per_minute(PER_MINUTE).allow_burst(BURST));
        let a: IpAddr = "203.0.113.1".parse().unwrap();
        let b: IpAddr = "203.0.113.2".parse().unwrap();

        for _ in 0..BURST.get() {
            assert!(limiter.check_key(&a).is_ok());
        }
        assert!(limiter.check_key(&a).is_err());
        assert!(limiter.check_key(&b).is_ok());
    }
}
