use database::error::DbError;
use deadpool_sqlite::rusqlite;
use model::Item;

use crate::item;

pub async fn list(db_handle: &su_sqlite::handle::Handle) -> Result<Vec<Item>, DbError> {
    let conn = db_handle.get_read_conn().await?;
    let items = conn.interact(|conn| -> Result<Vec<Item>, rusqlite::Error> {
        let txn = conn.transaction()?;
        item::repository::list(&txn)
    }).await??;
    Ok(items)
}
