use deadpool_sqlite::rusqlite::{self, ToSql, Transaction};
use model::{TradeId, UserId};

pub struct CreateDispute {
    pub trade_id: TradeId,
    pub reporter_user_id: UserId,
}

pub fn create(txn: &Transaction<'_>, dispute: &CreateDispute) -> Result<bool, rusqlite::Error> {
    let mut statement = txn.prepare_cached(super::sql::INSERT_DISPUTE_QUERY)?;
    let params: [&dyn ToSql; 2] = [&dispute.trade_id, &dispute.reporter_user_id];
    let inserted = statement.execute(params)?;
    Ok(inserted > 0)
}
