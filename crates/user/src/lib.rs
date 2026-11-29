mod sql;

use deadpool_sqlite::rusqlite;
use model::HunterSnuid;
use su_auth::password::{Password, PasswordHash};

pub struct NewUser {
    pub username: model::Username,
    pub password: Password,
    pub hunter_snuid: HunterSnuid,
}

#[derive(Debug)]
pub enum CreateUserError {
    UsernameTaken,
    Hash(argon2::password_hash::Error),
    Database(String),
}

impl std::fmt::Display for CreateUserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CreateUserError::UsernameTaken => write!(f, "username is already taken"),
            CreateUserError::Hash(err) => write!(f, "failed to hash password: {err}"),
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
    database: &su_sqlite::handle::Handle,
    new_user: NewUser,
) -> Result<model::UserId, CreateUserError> {
    let ctx = argon2::Argon2::default();
    let hash =
        PasswordHash::argon2_hash(&ctx, &new_user.password).map_err(CreateUserError::Hash)?;

    let conn = database.get_write_conn().await?;

    let id = conn
        .interact(move |conn| {
            conn.query_row(
                sql::INSERT_USER_QUERY,
                rusqlite::params![new_user.username, hash, new_user.hunter_snuid],
                |row| row.get(0),
            )
        })
        .await??;

    Ok(id)
}
