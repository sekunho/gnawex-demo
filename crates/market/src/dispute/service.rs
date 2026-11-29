use database::error::DatabaseError;
use deadpool_sqlite::rusqlite::{self, TransactionBehavior};

use super::repository::{self, CreateDispute};

pub async fn create(
    db_handle: &su_sqlite::handle::Handle,
    dispute: CreateDispute,
) -> Result<bool, DatabaseError> {
    let conn = db_handle.get_write_conn().await?;
    let created = conn
        .interact(move |conn| -> Result<bool, rusqlite::Error> {
            let txn = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let created = repository::create(&txn, &dispute)?;
            txn.commit()?;
            Ok(created)
        })
        .await??;
    Ok(created)
}
