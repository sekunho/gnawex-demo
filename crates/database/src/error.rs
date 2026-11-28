use deadpool_sqlite::rusqlite;

#[derive(Debug)]
pub enum DbError {
    Db(rusqlite::Error),
    Pool(deadpool_sqlite::PoolError),
    Interact(deadpool_sqlite::InteractError),
}

impl std::fmt::Display for DbError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DbError::Db(_) => write!(f, "failed to query db"),
            DbError::Pool(_) => write!(f, "failed to acquire from pool"),
            DbError::Interact(_) => write!(f, "failed while interacting with db"),
        }
    }
}

impl std::error::Error for DbError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DbError::Db(err) => Some(err),
            DbError::Pool(err) => Some(err),
            DbError::Interact(err) => Some(err),
        }
    }
}

impl From<rusqlite::Error> for DbError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Db(err)
    }
}

impl From<deadpool_sqlite::PoolError> for DbError {
    fn from(err: deadpool_sqlite::PoolError) -> Self {
        Self::Pool(err)
    }
}

impl From<deadpool_sqlite::InteractError> for DbError {
    fn from(err: deadpool_sqlite::InteractError) -> Self {
        Self::Interact(err)
    }
}
