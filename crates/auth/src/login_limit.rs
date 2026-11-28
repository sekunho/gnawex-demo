use std::{num::NonZeroU32, sync::Arc, time::Duration};

use governor::{DefaultKeyedRateLimiter, Quota, RateLimiter};

pub type LoginLimiter = Arc<DefaultKeyedRateLimiter<String>>;

const ATTEMPTS: NonZeroU32 = NonZeroU32::new(5).unwrap();
const WINDOW: Duration = Duration::from_secs(15 * 60);
const CLEANUP_INTERVAL: Duration = Duration::from_secs(60);

pub fn quota() -> Quota {
    Quota::with_period(WINDOW / ATTEMPTS.get())
        .expect("non-zero period")
        .allow_burst(ATTEMPTS)
}

pub fn limiter() -> LoginLimiter {
    let limiter = Arc::new(RateLimiter::keyed(quota()));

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

#[cfg(test)]
mod tests {
    use governor::RateLimiter;

    use super::{ATTEMPTS, quota};

    #[test]
    fn five_attempts_then_blocked_per_username() {
        let limiter = RateLimiter::keyed(quota());

        for _ in 0..ATTEMPTS.get() {
            assert!(limiter.check_key(&"ada".to_string()).is_ok());
        }
        assert!(limiter.check_key(&"ada".to_string()).is_err());
        assert!(limiter.check_key(&"grace".to_string()).is_ok());
    }
}
