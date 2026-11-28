use deadpool_sqlite::rusqlite::{self, Transaction};
use model::Item;

pub fn list(txn: &Transaction<'_>) -> Result<Vec<Item>, rusqlite::Error> {
    let mut statement = txn.prepare_cached(super::sql::LIST_ITEMS_QUERY)?;
    let rows = statement.query_map([], |row| Item::try_from(row))?;
    rows.collect()
}
