use database::error::DatabaseError;
use deadpool_sqlite::rusqlite;
use model::{MatchedTrade, UserId};

use super::repository;

pub async fn list(
    db_handle: &su_sqlite::handle::Handle,
    user_id: UserId,
) -> Result<Vec<MatchedTrade>, DatabaseError> {
    let conn = db_handle.get_read_conn().await?;
    let trades = conn
        .interact(move |conn| -> Result<Vec<MatchedTrade>, rusqlite::Error> {
            let txn = conn.transaction()?;
            repository::list_by_user(&txn, user_id)
        })
        .await??;
    Ok(trades)
}

pub async fn confirm(
    db_handle: &su_sqlite::handle::Handle,
    confirm: repository::ConfirmTrade,
) -> Result<bool, DatabaseError> {
    let conn = db_handle.get_write_conn().await?;
    let confirmed = conn
        .interact(move |conn| -> Result<bool, rusqlite::Error> {
            let txn = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            let confirmed = repository::confirm(&txn, &confirm)?;
            txn.commit()?;
            Ok(confirmed)
        })
        .await??;
    Ok(confirmed)
}
