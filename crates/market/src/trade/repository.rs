use deadpool_sqlite::rusqlite::{self, ToSql, Transaction};
use model::{MatchedTrade, OrderId, TradeId, UserId};
use su_sqlite::query::generate_value_rows;

pub struct CreateTrade {
    pub buy_order_id: OrderId,
    pub sell_order_id: OrderId,
    pub item_quantity: i64,
    pub total_price: i64,
}

pub fn create(txn: &Transaction<'_>, trades: &[CreateTrade]) -> Result<(), rusqlite::Error> {
    if trades.is_empty() {
        return Ok(());
    }

    let values = generate_value_rows(trades.len(), 4);
    let query = format!(include_str!("sql/insert_trade.sql"), values = values);
    let params = trades.iter().flat_map(|trade| {
        [
            &trade.buy_order_id as &dyn ToSql,
            &trade.sell_order_id,
            &trade.item_quantity,
            &trade.total_price,
        ]
    });

    txn.prepare_cached(&query)?
        .execute(rusqlite::params_from_iter(params))?;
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

pub struct ConfirmTrade {
    pub trade_id: TradeId,
    pub user_id: UserId,
}

pub fn confirm(txn: &Transaction<'_>, confirm: &ConfirmTrade) -> Result<bool, rusqlite::Error> {
    let mut statement = txn.prepare_cached(super::sql::CONFIRM_TRADE_QUERY)?;
    let params: [&dyn ToSql; 2] = [&confirm.trade_id, &confirm.user_id];
    let updated = statement.execute(params)?;
    Ok(updated > 0)
}
