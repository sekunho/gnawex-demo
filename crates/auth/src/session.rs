use std::time::{Duration, SystemTime, UNIX_EPOCH};

use su_auth::{
    session::{AuthSession, SessionTokenHash},
    user::UserId,
};

use crate::SqliteBackend;

pub const SESSION_COOKIE: &str = "__Host-app_session";
pub const SESSION_TTL: Duration = Duration::from_secs(60 * 60 * 24 * 30);
pub const MAX_SESSION_LIFETIME: Duration = Duration::from_secs(60 * 60 * 24 * 90);
pub const REFRESH_AFTER: Duration = Duration::from_secs(60 * 60 * 24);
pub const REFRESH_BUFFER: usize = 256;
pub const REFRESH_FLUSH_INTERVAL: Duration = Duration::from_millis(500);
pub const REFRESH_BATCH_SIZE: usize = 64;

#[derive(Clone, Debug)]
pub struct Session {
    pub(crate) token_hash: SessionTokenHash,
    pub(crate) user_id: model::UserId,
    pub(crate) created_at: i64,
    pub(crate) expires_at: i64,
}

pub(crate) fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

impl AuthSession<SqliteBackend> for Session {
    fn token_hash(&self) -> SessionTokenHash {
        self.token_hash
    }

    fn expires_in(&self) -> Duration {
        Duration::from_secs(self.expires_at.saturating_sub(now()).max(0) as u64)
    }

    fn created_ago(&self) -> Duration {
        Duration::from_secs(now().saturating_sub(self.created_at).max(0) as u64)
    }

    fn extend_expiration(&mut self, duration: Duration) {
        self.expires_at = now() + duration.as_secs() as i64;
    }

    fn user_id(&self) -> UserId<SqliteBackend> {
        UserId::new(self.user_id)
    }

    fn new(user_id: UserId<SqliteBackend>, token_hash: SessionTokenHash) -> Self {
        let created_at = now();

        Self {
            token_hash,
            user_id: *user_id.raw_id(),
            created_at,
            expires_at: created_at + SESSION_TTL.as_secs() as i64,
        }
    }
}
