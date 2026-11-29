use database::error::DbError;
use deadpool_sqlite::rusqlite;
use model::{User, UserId, Username};
use su_auth::password::PasswordHash;

use crate::repository::{self, CreateUser};

#[derive(Debug)]
pub enum CreateUserError {
    UsernameTaken,
    Database(String),
}

impl std::fmt::Display for CreateUserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CreateUserError::UsernameTaken => write!(f, "username is already taken"),
            CreateUserError::Database(err) => write!(f, "database error: {err}"),
        }
    }
}

impl std::error::Error for CreateUserError {}

impl From<deadpool_sqlite::PoolError> for CreateUserError {
    fn from(err: deadpool_sqlite::PoolError) -> Self {
        CreateUserError::Database(err.to_string())
    }
}

impl From<deadpool_sqlite::InteractError> for CreateUserError {
    fn from(err: deadpool_sqlite::InteractError) -> Self {
        CreateUserError::Database(err.to_string())
    }
}

impl From<rusqlite::Error> for CreateUserError {
    fn from(err: rusqlite::Error) -> Self {
        match err {
            rusqlite::Error::SqliteFailure(e, Some(ref message))
                if e.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE
                    && message.contains("user.username") =>
            {
                CreateUserError::UsernameTaken
            }
            other => CreateUserError::Database(other.to_string()),
        }
    }
}

pub async fn create(
    db_handle: &su_sqlite::handle::Handle,
    new_user: CreateUser,
) -> Result<UserId, CreateUserError> {
    let conn = db_handle.get_write_conn().await?;

    let user_id = conn
        .interact(move |conn| -> Result<UserId, rusqlite::Error> {
            let txn = conn.transaction()?;
            let user_id = repository::create(&txn, &new_user)?;
            txn.commit()?;
            Ok(user_id)
        })
        .await??;

    Ok(user_id)
}

pub async fn get_by_username(
    db_handle: &su_sqlite::handle::Handle,
    username: Username,
) -> Result<Option<(User, PasswordHash)>, DbError> {
    let conn = db_handle.get_read_conn().await?;

    let user = conn
        .interact(move |conn| {
            let txn = conn.transaction()?;
            repository::get_by_username(&txn, &username)
        })
        .await??;

    Ok(user)
}
