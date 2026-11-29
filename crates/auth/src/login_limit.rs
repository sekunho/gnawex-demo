use std::{net::IpAddr, num::NonZeroU32, sync::Arc, time::Duration};

use governor::{DefaultKeyedRateLimiter, Quota, RateLimiter};
use model::Username;

pub type LoginLimiter = Arc<DefaultKeyedRateLimiter<(Option<IpAddr>, Username)>>;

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
    use std::net::IpAddr;

    use governor::RateLimiter;
    use model::Username;

    use super::{ATTEMPTS, quota};

    #[test]
    fn five_attempts_then_blocked_per_ip_and_username() {
        let limiter = RateLimiter::keyed(quota());
        let ip_a: Option<IpAddr> = Some("203.0.113.1".parse().unwrap());
        let ip_b: Option<IpAddr> = Some("203.0.113.2".parse().unwrap());
        let ada: Username = "ada".parse().unwrap();
        let grace: Username = "grace".parse().unwrap();

        for _ in 0..ATTEMPTS.get() {
            assert!(limiter.check_key(&(ip_a, ada.clone())).is_ok());
        }
        assert!(limiter.check_key(&(ip_a, ada.clone())).is_err());
        assert!(limiter.check_key(&(ip_b, ada.clone())).is_ok());
        assert!(limiter.check_key(&(ip_a, grace)).is_ok());
    }
}
