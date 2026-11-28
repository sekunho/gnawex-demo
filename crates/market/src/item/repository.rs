use deadpool_sqlite::rusqlite::{self, OptionalExtension, Transaction};
use model::{Item, ItemId};

pub fn list(txn: &Transaction<'_>) -> Result<Vec<Item>, rusqlite::Error> {
    let mut statement = txn.prepare_cached(super::sql::LIST_ITEMS_QUERY)?;
    let rows = statement.query_map([], |row| Item::try_from(row))?;
    rows.collect()
}

pub fn get(txn: &Transaction<'_>, item_id: ItemId) -> Result<Option<Item>, rusqlite::Error> {
    let mut statement = txn.prepare_cached(super::sql::GET_ITEM_QUERY)?;
    statement
        .query_row([item_id], |row| Item::try_from(row))
        .optional()
}
