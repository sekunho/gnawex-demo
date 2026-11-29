use std::error::Error;

use database::error::DatabaseError;
use deadpool_sqlite::rusqlite;
use model::{User, UserId, Username};
use su_auth::password::PasswordHash;

use crate::repository::{self, CreateUser};

#[derive(Debug)]
pub enum CreateUserError {
    UsernameTaken,
    Database(DatabaseError),
}

impl std::fmt::Display for CreateUserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CreateUserError::UsernameTaken => write!(f, "username is already taken"),
            CreateUserError::Database(err) => write!(f, "{err}"),
        }
    }
}

impl Error for CreateUserError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            CreateUserError::UsernameTaken => None,
            CreateUserError::Database(err) => Some(err),
        }
    }
}

impl From<deadpool_sqlite::PoolError> for CreateUserError {
    fn from(err: deadpool_sqlite::PoolError) -> Self {
        CreateUserError::Database(err.into())
    }
}

impl From<deadpool_sqlite::InteractError> for CreateUserError {
    fn from(err: deadpool_sqlite::InteractError) -> Self {
        CreateUserError::Database(err.into())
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
            other => CreateUserError::Database(other.into()),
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
) -> Result<Option<(User, PasswordHash)>, DatabaseError> {
    let conn = db_handle.get_read_conn().await?;

    let user = conn
        .interact(move |conn| {
            let txn = conn.transaction()?;
            repository::get_by_username(&txn, &username)
        })
        .await??;

    Ok(user)
}
