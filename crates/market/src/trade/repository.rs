use deadpool_sqlite::rusqlite::{self, ToSql, Transaction};
use model::OrderId;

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
