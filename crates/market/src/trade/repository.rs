use deadpool_sqlite::rusqlite::{self, ToSql, Transaction};
use model::{MatchedTrade, OrderId, UserId};

pub struct CreateTrade {
    pub buy_order_id: OrderId,
    pub sell_order_id: OrderId,
    pub item_quantity: i64,
    pub total_price: i64,
}

pub fn create(txn: &Transaction<'_>, trades: &[CreateTrade]) -> Result<(), rusqlite::Error> {
    let mut statement = txn.prepare_cached(super::sql::INSERT_TRADE_QUERY)?;
    for trade in trades {
        let params: [&dyn ToSql; 4] = [
            &trade.buy_order_id,
            &trade.sell_order_id,
            &trade.item_quantity,
            &trade.total_price,
        ];
        statement.execute(params)?;
    }
    Ok(())
}

pub fn list_by_order(
    txn: &Transaction<'_>,
    order_id: OrderId,
) -> Result<Vec<MatchedTrade>, rusqlite::Error> {
    let mut statement = txn.prepare_cached(super::sql::LIST_TRADES_BY_ORDER_QUERY)?;
    let rows = statement.query_map([order_id], |row| MatchedTrade::try_from(row))?;
    rows.collect()
}

pub fn list_by_user(
    txn: &Transaction<'_>,
    user_id: UserId,
) -> Result<Vec<MatchedTrade>, rusqlite::Error> {
    let mut statement = txn.prepare_cached(super::sql::LIST_TRADES_BY_USER_QUERY)?;
    let rows = statement.query_map([user_id], |row| MatchedTrade::try_from(row))?;
    rows.collect()
}
