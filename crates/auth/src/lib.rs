pub mod client_ip;
pub mod handler;
pub mod ip_limit;
pub mod login_limit;
pub mod sql;
pub mod view;

use std::{
    sync::{Arc, LazyLock},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use deadpool_sqlite::rusqlite;
use model::User;
use su_auth::{
    AuthnBackend, DeleteSessionsFilter,
    password::{Password, PasswordHash},
    session::{AuthSession, SessionToken, SessionTokenHash, UserSession},
    user::{AuthUser, UserId},
};

static PEPPER: LazyLock<String> = LazyLock::new(|| {
    std::env::var("APP_PASSWORD_PEPPER").expect("APP_PASSWORD_PEPPER is not present")
});

pub static ARGON2: LazyLock<argon2::Argon2<'static>> = LazyLock::new(|| {
    argon2::Argon2::new_with_secret(
        PEPPER.as_bytes(),
        argon2::Algorithm::default(),
        argon2::Version::default(),
        argon2::Params::default(),
    )
    .expect("APP_PASSWORD_PEPPER is too long")
});

static DUMMY_HASH: LazyLock<PasswordHash> =
    LazyLock::new(|| PasswordHash::argon2_dummy_hash(&ARGON2));

#[derive(Clone)]
pub struct SqliteBackend {
    database_handle: Arc<su_sqlite::handle::Handle>,
}

impl SqliteBackend {
    pub fn new(database_handle: Arc<su_sqlite::handle::Handle>) -> Self {
        Self { database_handle }
    }
}

impl std::fmt::Debug for SqliteBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SqliteBackend").finish_non_exhaustive()
    }
}

#[derive(Clone, Debug)]
pub enum AuthError {
    Db(String),
    Pool(String),
    InvalidCredentials,
}

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthError::Db(msg) => write!(f, "db: {msg}"),
            AuthError::Pool(msg) => write!(f, "pool: {msg}"),
            AuthError::InvalidCredentials => write!(f, "invalid credentials"),
        }
    }
}

impl std::error::Error for AuthError {}

impl From<deadpool_sqlite::PoolError> for AuthError {
    fn from(err: deadpool_sqlite::PoolError) -> Self {
        Self::Pool(err.to_string())
    }
}

impl From<deadpool_sqlite::InteractError> for AuthError {
    fn from(err: deadpool_sqlite::InteractError) -> Self {
        Self::Pool(err.to_string())
    }
}

impl From<rusqlite::Error> for AuthError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Db(err.to_string())
    }
}

pub struct Credentials {
    pub username: model::Username,
    pub password: Password,
}

impl AuthUser<SqliteBackend> for User {
    type Id = model::UserId;

    fn id(&self) -> UserId<SqliteBackend> {
        UserId::new(self.id)
    }
}

#[derive(Clone, Debug)]
pub struct Session {
    token_hash: SessionTokenHash,
    user_id: model::UserId,
    created_at: i64,
    expires_at: i64,
}

pub const SESSION_COOKIE: &str = "__Host-app_session";
pub const SESSION_TTL: Duration = Duration::from_secs(60 * 60 * 24 * 30);
pub const MAX_SESSION_LIFETIME: Duration = Duration::from_secs(60 * 60 * 24 * 90);
pub const REFRESH_AFTER: Duration = Duration::from_secs(60 * 60 * 24);
pub const REFRESH_BUFFER: usize = 256;
pub const REFRESH_FLUSH_INTERVAL: Duration = Duration::from_millis(500);
pub const REFRESH_BATCH_SIZE: usize = 64;

fn now() -> i64 {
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

impl AuthnBackend for SqliteBackend {
    type User = User;
    type Credentials = Credentials;
    type Session = Session;

    type AuthenticateError = AuthError;
    type CreateSessionError = AuthError;
    type UpdateSessionError = AuthError;
    type DeleteSessionError = AuthError;
    type ValidateSessionError = AuthError;
    type CheckVerificationCodeError = AuthError;
    type GenerateVerificationCodeError = AuthError;
    type UpdateVerificationCodeError = AuthError;
    type DeleteVerificationCodeError = AuthError;

    async fn authenticate(&self, credentials: Credentials) -> Result<User, AuthError> {
        let conn = self.database_handle.get_read_conn().await?;
        let Credentials { username, password } = credentials;

        let row =
            conn
                .interact(
                    move |conn| -> Result<
                        Option<(model::UserId, String, PasswordHash)>,
                        rusqlite::Error,
                    > {
                        let txn = conn.transaction()?;
                        let mut statement =
                            txn.prepare_cached(sql::SELECT_USER_BY_USERNAME_QUERY)?;
                        let mut rows = statement.query_map([username], |row| {
                            Ok((
                                row.get("user_id")?,
                                row.get("username")?,
                                row.get("password_hash")?,
                            ))
                        })?;
                        rows.next().transpose()
                    },
                )
                .await??;

        let ctx = &ARGON2;

        match row {
            Some((id, username, hash)) => {
                PasswordHash::argon2_verify(ctx, &password, &hash)
                    .map_err(|_| AuthError::InvalidCredentials)?;

                Ok(User { id, username })
            }
            None => {
                let _ = PasswordHash::argon2_verify(ctx, &password, &DUMMY_HASH);
                Err(AuthError::InvalidCredentials)
            }
        }
    }

    async fn validate_session(
        &self,
        token: SessionTokenHash,
    ) -> Result<Option<UserSession<Self>>, AuthError> {
        let conn = self.database_handle.get_read_conn().await?;

        let row = conn
            .interact(
                move |conn| -> Result<Option<(model::UserId, i64, i64, String)>, rusqlite::Error> {
                    let txn = conn.transaction()?;
                    let mut statement =
                        txn.prepare_cached(sql::SELECT_USER_SESSION_BY_TOKEN_HASH_QUERY)?;
                    let mut rows = statement.query_map([token], |row| {
                        Ok((
                            row.get("user_id")?,
                            row.get("created_at")?,
                            row.get("expires_at")?,
                            row.get("username")?,
                        ))
                    })?;
                    rows.next().transpose()
                },
            )
            .await??;

        Ok(
            row.map(|(user_id, created_at, expires_at, username)| UserSession {
                session: Session {
                    token_hash: token,
                    user_id,
                    created_at,
                    expires_at,
                },
                user: User {
                    id: user_id,
                    username,
                },
            }),
        )
    }

    fn generate_session_token() -> SessionToken {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).expect("entropy source");
        SessionToken::new(bytes.to_vec())
    }

    async fn create_session(&self, session: Session) -> Result<Session, AuthError> {
        let conn = self.database_handle.get_write_conn().await?;
        let session = conn
            .interact(move |conn| -> Result<Session, rusqlite::Error> {
                let txn = conn.transaction()?;
                txn.execute(
                    sql::INSERT_SESSION_QUERY,
                    rusqlite::params![
                        session.token_hash,
                        session.user_id,
                        session.created_at,
                        session.expires_at,
                    ],
                )?;
                txn.commit()?;
                Ok(session)
            })
            .await??;

        Ok(session)
    }

    async fn delete_sessions(
        &self,
        filter: DeleteSessionsFilter<Self>,
    ) -> Result<usize, AuthError> {
        let conn = self.database_handle.get_write_conn().await?;

        let deleted = conn
            .interact(move |conn| -> Result<usize, rusqlite::Error> {
                let txn = conn.transaction()?;

                let deleted = match filter {
                    DeleteSessionsFilter::Hash(token) => txn.execute(
                        sql::DELETE_SESSION_BY_TOKEN_HASH_QUERY,
                        rusqlite::params![token],
                    )?,
                    DeleteSessionsFilter::User(user_id) => {
                        txn.execute(sql::DELETE_SESSIONS_BY_USER_QUERY, [*user_id.raw_id()])?
                    }
                    DeleteSessionsFilter::Expired => {
                        txn.execute(sql::DELETE_EXPIRED_SESSIONS_QUERY, [now()])?
                    }
                };

                txn.commit()?;
                Ok(deleted)
            })
            .await??;

        Ok(deleted)
    }

    async fn update_sessions(&self, sessions: &[Session]) -> Result<usize, AuthError> {
        let conn = self.database_handle.get_write_conn().await?;
        let sessions = sessions.to_vec();

        let count = conn
            .interact(move |conn| -> Result<usize, rusqlite::Error> {
                let txn = conn.transaction()?;
                let mut updated = 0;

                {
                    let mut statement = txn.prepare_cached(sql::UPDATE_SESSION_EXPIRY_QUERY)?;

                    for session in &sessions {
                        updated += statement
                            .execute(rusqlite::params![session.token_hash, session.expires_at])?;
                    }
                }

                txn.commit()?;
                Ok(updated)
            })
            .await??;

        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use deadpool_sqlite::rusqlite::{self, Connection};

    const DEPLOY: &str = include_str!("../../../sql/migrations/deploy/20261126141900_auth.sql");

    fn migrated() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(DEPLOY).unwrap();
        conn
    }

    #[test]
    fn deploy_applies_cleanly() {
        let conn = migrated();
        let tables: Vec<String> = conn
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();

        assert_eq!(tables, vec!["session", "user", "verification_code"]);
    }

    #[test]
    fn session_round_trips_against_its_user() {
        let conn = migrated();
        conn.execute(
            "INSERT INTO user (user_id, hunter_snuid, username, password_hash) VALUES (1, '1', 'alice', '$argon2id$x')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO session (token_hash, user_id, created_at, expires_at)
             VALUES (?1, 1, 100, 200)",
            rusqlite::params![[7u8; 32].as_slice()],
        )
        .unwrap();

        let (username, expires_at): (String, i64) = conn
            .query_row(
                "SELECT u.username, s.expires_at
                 FROM session s JOIN user u ON u.user_id = s.user_id
                 WHERE s.token_hash = ?1",
                rusqlite::params![[7u8; 32].as_slice()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();

        assert_eq!(username, "alice");
        assert_eq!(expires_at, 200);
    }

    #[test]
    fn deleting_a_user_takes_their_verification_code() {
        let conn = migrated();
        conn.pragma_update(None, "foreign_keys", true).unwrap();
        conn.execute(
            "INSERT INTO user (user_id, hunter_snuid, username, password_hash) VALUES (1, '1', 'alice', '$argon2id$x')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO verification_code (user_id, code, expires_at) VALUES (1, '123456', 200)",
            [],
        )
        .unwrap();

        conn.execute("DELETE FROM user WHERE user_id = 1", [])
            .unwrap();

        let remaining: i64 = conn
            .query_row("SELECT count(*) FROM verification_code", [], |row| {
                row.get(0)
            })
            .unwrap();

        assert_eq!(remaining, 0);
    }

    #[test]
    fn deleting_a_user_takes_their_sessions() {
        let conn = migrated();
        conn.pragma_update(None, "foreign_keys", true).unwrap();
        conn.execute(
            "INSERT INTO user (user_id, hunter_snuid, username, password_hash) VALUES (1, '1', 'alice', '$argon2id$x')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO session (token_hash, user_id, created_at, expires_at)
             VALUES (?1, 1, 100, 200)",
            rusqlite::params![[7u8; 32].as_slice()],
        )
        .unwrap();

        conn.execute("DELETE FROM user WHERE user_id = 1", [])
            .unwrap();

        let remaining: i64 = conn
            .query_row("SELECT count(*) FROM session", [], |row| row.get(0))
            .unwrap();

        assert_eq!(remaining, 0);
    }
}

#[derive(Clone)]
pub struct AuthState {
    pub database: Arc<su_sqlite::handle::Handle>,
    pub login_limiter: login_limit::LoginLimiter,
}

pub fn routes(database: Arc<su_sqlite::handle::Handle>) -> axum::Router {
    LazyLock::force(&DUMMY_HASH);

    let state = AuthState {
        database,
        login_limiter: login_limit::limiter(),
    };

    axum::Router::new()
        .route(
            "/login",
            axum::routing::get(handler::get_login::run).post(handler::post_login::run),
        )
        .route(
            "/signup",
            axum::routing::get(handler::get_signup::run).post(handler::post_signup::run),
        )
        .route("/logout", axum::routing::post(handler::post_logout::run))
        .with_state(state)
        .layer(axum::middleware::from_fn_with_state(
            ip_limit::limiter(),
            ip_limit::check,
        ))
}
