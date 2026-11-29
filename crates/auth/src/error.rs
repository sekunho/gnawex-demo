use database::error::DbError;
use deadpool_sqlite::rusqlite;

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

impl From<DbError> for AuthError {
    fn from(err: DbError) -> Self {
        match err {
            DbError::Db(err) => Self::Db(err.to_string()),
            DbError::Pool(err) => Self::Pool(err.to_string()),
            DbError::Interact(err) => Self::Pool(err.to_string()),
        }
    }
}
