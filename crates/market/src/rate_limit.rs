use std::{num::NonZeroU32, sync::Arc, time::Duration};

use axum::http::StatusCode;
use governor::{DefaultKeyedRateLimiter, Quota, RateLimiter};
use html::PageError;
use model::UserId;

pub type UserLimiter = Arc<DefaultKeyedRateLimiter<UserId>>;

const PLACE_ORDER_PER_MINUTE: NonZeroU32 = NonZeroU32::new(10).unwrap();
const PLACE_ORDER_BURST: NonZeroU32 = NonZeroU32::new(5).unwrap();
const ACTION_PER_MINUTE: NonZeroU32 = NonZeroU32::new(30).unwrap();
const ACTION_BURST: NonZeroU32 = NonZeroU32::new(10).unwrap();
const CLEANUP_INTERVAL: Duration = Duration::from_secs(60);

pub fn place_order_limiter() -> UserLimiter {
    limiter(Quota::per_minute(PLACE_ORDER_PER_MINUTE).allow_burst(PLACE_ORDER_BURST))
}

pub fn action_limiter() -> UserLimiter {
    limiter(Quota::per_minute(ACTION_PER_MINUTE).allow_burst(ACTION_BURST))
}

pub fn check(limiter: &UserLimiter, user_id: UserId) -> Result<(), PageError> {
    limiter.check_key(&user_id).map_err(|_| {
        tracing::warn!(event = "user_rate_limited", %user_id, "too many requests from user");
        PageError::new(
            StatusCode::TOO_MANY_REQUESTS,
            "You are doing that too fast. Wait a minute and try again.",
        )
    })
}

fn limiter(quota: Quota) -> UserLimiter {
    let limiter = Arc::new(RateLimiter::keyed(quota));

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
