use std::sync::Arc;

use deadpool_sqlite::rusqlite;
use model::User;
use su_auth::{
    AuthnBackend, DeleteSessionsFilter,
    password::{Password, PasswordHash},
    session::{SessionToken, SessionTokenHash, UserSession},
    user::{AuthUser, UserId},
};

use crate::{
    error::AuthError,
    password::{ARGON2, DUMMY_HASH},
    repository,
    session::{Session, now},
};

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
        let Credentials { username, password } = credentials;

        let row = user::service::get_by_username(&self.database_handle, username).await?;

        let ctx = &ARGON2;

        match row {
            Some((user, hash)) => {
                PasswordHash::argon2_verify(ctx, &password, &hash)
                    .map_err(|_| AuthError::InvalidCredentials)?;

                Ok(user)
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

        let user_session = conn
            .interact(move |conn| {
                let txn = conn.transaction()?;
                repository::get_session(&txn, token)
            })
            .await??;

        Ok(user_session)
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
                repository::create_session(&txn, &session)?;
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
                    DeleteSessionsFilter::Hash(token) => {
                        repository::delete_session_by_token_hash(&txn, token)?
                    }
                    DeleteSessionsFilter::User(user_id) => {
                        repository::delete_sessions_by_user(&txn, *user_id.raw_id())?
                    }
                    DeleteSessionsFilter::Expired => {
                        repository::delete_expired_sessions(&txn, now())?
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
                let updated = repository::update_session_expiry(&txn, &sessions)?;
                txn.commit()?;
                Ok(updated)
            })
            .await??;

        Ok(count)
    }
}
