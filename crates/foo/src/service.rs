use deadpool_sqlite::rusqlite;

use crate::repository;

#[derive(Debug)]
pub enum GetNumberError {
    Db(rusqlite::Error),
    Pool(deadpool_sqlite::PoolError),
    Interact(deadpool_sqlite::InteractError),
}

impl std::fmt::Display for GetNumberError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GetNumberError::Db(_) => write!(f, "failed to query db"),
            GetNumberError::Pool(_) => write!(f, "failed to acquire from pool"),
            GetNumberError::Interact(_) => write!(f, "failed to while interacting with db"),
        }
    }
}

impl std::error::Error for GetNumberError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            GetNumberError::Db(err) => Some(err),
            GetNumberError::Pool(err) => Some(err),
            GetNumberError::Interact(err) => Some(err),
        }
    }
}

impl From<rusqlite::Error> for GetNumberError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Db(err)
    }
}

impl From<deadpool_sqlite::PoolError> for GetNumberError {
    fn from(err: deadpool_sqlite::PoolError) -> Self {
        Self::Pool(err)
    }
}

impl From<deadpool_sqlite::InteractError> for GetNumberError {
    fn from(err: deadpool_sqlite::InteractError) -> Self {
        Self::Interact(err)
    }
}

pub async fn get_number(db_handle: &su_sqlite::handle::Handle) -> Result<i64, GetNumberError> {
    let conn = db_handle.get_read_conn().await?;
    let number = conn
        .interact(|conn| -> Result<i64, rusqlite::Error> {
            let txn = conn.transaction()?;
            repository::get(&txn)
        })
        .await??;

    Ok(number)
}

pub async fn get_numbers(
    db_handle: &su_sqlite::handle::Handle,
) -> Result<Vec<repository::Foo>, GetNumberError> {
    let conn = db_handle.get_read_conn().await?;
    let numbers = conn
        .interact(|conn| -> Result<Vec<repository::Foo>, rusqlite::Error> {
            let txn = conn.transaction()?;
            repository::list(&txn)
        })
        .await??;

    Ok(numbers)
}
