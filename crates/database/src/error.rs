use deadpool_sqlite::rusqlite;

#[derive(Debug)]
pub enum DatabaseError {
    Db(rusqlite::Error),
    Pool(deadpool_sqlite::PoolError),
    Interact(deadpool_sqlite::InteractError),
}

impl std::fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DatabaseError::Db(err) => write!(f, "failed to query db: {err}"),
            DatabaseError::Pool(err) => write!(f, "failed to acquire from pool: {err}"),
            DatabaseError::Interact(err) => write!(f, "failed while interacting with db: {err}"),
        }
    }
}

impl std::error::Error for DatabaseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DatabaseError::Db(err) => Some(err),
            DatabaseError::Pool(err) => Some(err),
            DatabaseError::Interact(err) => Some(err),
        }
    }
}

impl From<rusqlite::Error> for DatabaseError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Db(err)
    }
}

impl From<deadpool_sqlite::PoolError> for DatabaseError {
    fn from(err: deadpool_sqlite::PoolError) -> Self {
        Self::Pool(err)
    }
}

impl From<deadpool_sqlite::InteractError> for DatabaseError {
    fn from(err: deadpool_sqlite::InteractError) -> Self {
        Self::Interact(err)
    }
}
