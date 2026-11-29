use deadpool_sqlite::rusqlite::{self, OptionalExtension, ToSql, Transaction};
use model::{ItemId, ListedOrder, Order, OrderId, OrderType, PooledOrder, UserId};
use su_sqlite::query::generate_value_rows;

pub struct CreateOrder {
    pub user_id: UserId,
    pub item_id: ItemId,
    pub order_type: OrderType,
    pub batch_price: i64,
    pub batch_size: i64,
    pub total_item_quantity: i64,
}

pub struct GetMatchingOpposites {
    pub user_id: UserId,
    pub item_id: ItemId,
    pub order_type: OrderType,
    pub batch_price: i64,
    pub batch_size: i64,
    pub item_quantity: i64,
}

pub struct UpdateOrder {
    pub order_id: OrderId,
    pub remaining_item_quantity: i64,
}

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

pub fn create(
    txn: &Transaction<'_>,
    order: &CreateOrder,
    remaining_item_quantity: i64,
) -> Result<OrderId, rusqlite::Error> {
    let mut statement = txn.prepare_cached(super::sql::INSERT_ORDER_QUERY)?;
    let params: [&dyn ToSql; 7] = [
        &order.user_id,
        &order.item_id,
        &order.order_type,
        &order.batch_price,
        &order.batch_size,
        &order.total_item_quantity,
        &remaining_item_quantity,
    ];
    statement.query_row(params, |row| row.get("order_id"))
}

pub fn get_matching_opposites(
    txn: &Transaction<'_>,
    query: &GetMatchingOpposites,
) -> Result<Vec<Order>, rusqlite::Error> {
    let mut statement = txn.prepare_cached(super::sql::SELECT_MATCHING_OPPOSITES_QUERY)?;
    let params: [&dyn ToSql; 6] = [
        &query.user_id,
        &query.item_id,
        &query.order_type,
        &query.batch_price,
        &query.batch_size,
        &query.item_quantity,
    ];
    let rows = statement.query_map(params, |row| Order::try_from(row))?;
    rows.collect()
}

pub fn update(txn: &Transaction<'_>, orders: &[UpdateOrder]) -> Result<(), rusqlite::Error> {
    if orders.is_empty() {
        return Ok(());
    }

    let values = generate_value_rows(orders.len(), 2);
    let query = format!(include_str!("sql/update_order.sql"), values = values);
    let params = orders.iter().flat_map(|order| {
        [
            &order.order_id as &dyn ToSql,
            &order.remaining_item_quantity,
        ]
    });

    txn.prepare_cached(&query)?
        .execute(rusqlite::params_from_iter(params))?;
    Ok(())
}

pub struct GetOrder {
    pub order_id: OrderId,
    pub user_id: UserId,
}

pub fn get(txn: &Transaction<'_>, query: &GetOrder) -> Result<Option<Order>, rusqlite::Error> {
    let mut statement = txn.prepare_cached(super::sql::GET_ORDER_QUERY)?;
    let params: [&dyn ToSql; 2] = [&query.order_id, &query.user_id];
    statement
        .query_row(params, |row| Order::try_from(row))
        .optional()
}

pub struct CancelOrder {
    pub order_id: OrderId,
    pub user_id: UserId,
}

pub fn cancel(txn: &Transaction<'_>, cancel: &CancelOrder) -> Result<bool, rusqlite::Error> {
    let mut statement = txn.prepare_cached(super::sql::CANCEL_ORDER_QUERY)?;
    let params: [&dyn ToSql; 2] = [&cancel.order_id, &cancel.user_id];
    let updated = statement.execute(params)?;
    Ok(updated > 0)
}

pub fn list_by_user(
    txn: &Transaction<'_>,
    user_id: UserId,
) -> Result<Vec<ListedOrder>, rusqlite::Error> {
    let mut statement = txn.prepare_cached(super::sql::LIST_ORDERS_BY_USER_QUERY)?;
    let rows = statement.query_map([user_id], |row| ListedOrder::try_from(row))?;
    rows.collect()
}
