use database::error::DbError;
use deadpool_sqlite::rusqlite;
use model::{MatchedTrade, UserId};

use super::repository;

pub async fn list(
    db_handle: &su_sqlite::handle::Handle,
    user_id: UserId,
) -> Result<Vec<MatchedTrade>, DbError> {
    let conn = db_handle.get_read_conn().await?;
    let trades = conn
        .interact(move |conn| -> Result<Vec<MatchedTrade>, rusqlite::Error> {
            let txn = conn.transaction()?;
            repository::list_by_user(&txn, user_id)
        })
        .await??;
    Ok(trades)
}
