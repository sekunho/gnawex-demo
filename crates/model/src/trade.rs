use deadpool_sqlite::rusqlite::{self, ToSql, types::FromSql};

use crate::{ItemId, OrderId, OrderType};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TradeId(i64);

impl std::fmt::Display for TradeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl ToSql for TradeId {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        self.0.to_sql()
    }
}

impl<'de> serde_core::Deserialize<'de> for TradeId {
    fn deserialize<D: serde_core::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        i64::deserialize(deserializer).map(Self)
    }
}

impl FromSql for TradeId {
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
        let id = value.as_i64()?;
        Ok(Self(id))
    }
}

#[derive(Clone, Debug)]
pub struct Trade {
    pub trade_id: TradeId,
    pub buy_order_id: OrderId,
    pub sell_order_id: OrderId,
    pub item_quantity: i64,
    pub total_price: i64,
    pub buyer_received_at: Option<i64>,
    pub seller_received_at: Option<i64>,
    pub created_at: i64,
}

impl TryFrom<&rusqlite::Row<'_>> for Trade {
    type Error = rusqlite::Error;

    fn try_from(row: &rusqlite::Row<'_>) -> Result<Self, Self::Error> {
        Ok(Self {
            trade_id: row.get("trade_id")?,
            buy_order_id: row.get("buy_order_id")?,
            sell_order_id: row.get("sell_order_id")?,
            item_quantity: row.get("item_quantity")?,
            total_price: row.get("total_price")?,
            buyer_received_at: row.get("buyer_received_at")?,
            seller_received_at: row.get("seller_received_at")?,
            created_at: row.get("created_at")?,
        })
    }
}

#[derive(Clone, Debug)]
pub struct MatchedTrade {
    pub trade: Trade,
    pub item_id: ItemId,
    pub item_name: String,
    pub order_id: OrderId,
    pub order_type: OrderType,
    pub counterparty_username: String,
    pub counterparty_hunter_snuid: String,
    pub disputed: bool,
}

impl TryFrom<&rusqlite::Row<'_>> for MatchedTrade {
    type Error = rusqlite::Error;

    fn try_from(row: &rusqlite::Row<'_>) -> Result<Self, Self::Error> {
        Ok(Self {
            trade: Trade::try_from(row)?,
            item_id: row.get("item_id")?,
            item_name: row.get("item_name")?,
            order_id: row.get("order_id")?,
            order_type: row.get("order_type")?,
            counterparty_username: row.get("counterparty_username")?,
            counterparty_hunter_snuid: row.get("counterparty_hunter_snuid")?,
            disputed: row.get("disputed")?,
        })
    }
}
