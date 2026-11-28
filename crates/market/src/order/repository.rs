use deadpool_sqlite::rusqlite::{self, ToSql, Transaction};
use model::{ItemId, OrderType, PooledOrder};

pub fn list_open(
    txn: &Transaction<'_>,
    item_id: ItemId,
    order_type: OrderType,
) -> Result<Vec<PooledOrder>, rusqlite::Error> {
    let mut statement = txn.prepare_cached(super::sql::LIST_OPEN_ORDERS_QUERY)?;
    let params: [&dyn ToSql; 2] = [&item_id, &order_type];
    let rows = statement.query_map(params, |row| PooledOrder::try_from(row))?;
    rows.collect()
}
