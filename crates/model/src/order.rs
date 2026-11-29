use deadpool_sqlite::rusqlite::{self, ToSql, types::FromSql};

use crate::{ItemId, UserId};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OrderId(i64);

impl std::fmt::Display for OrderId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for OrderId {
    type Err = std::num::ParseIntError;

    fn from_str(id: &str) -> Result<Self, Self::Err> {
        id.parse().map(Self)
    }
}

impl ToSql for OrderId {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        self.0.to_sql()
    }
}

impl<'de> serde_core::Deserialize<'de> for OrderId {
    fn deserialize<D: serde_core::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        i64::deserialize(deserializer).map(Self)
    }
}

impl FromSql for OrderId {
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
        let id = value.as_i64()?;
        Ok(Self(id))
    }
}

#[derive(Clone, Debug)]
pub struct Order {
    pub order_id: OrderId,
    pub user_id: UserId,
    pub item_id: ItemId,
    pub order_type: OrderType,
    pub batch_price: i64,
    pub batch_size: i64,
    pub total_item_quantity: i64,
    pub remaining_item_quantity: i64,
    pub created_at: i64,
    pub updated_at: Option<i64>,
    pub completed_at: Option<i64>,
    pub cancelled_at: Option<i64>,
}

#[derive(Clone, Debug, Copy, Eq, PartialEq)]
pub enum OrderType {
    Buy,
    Sell,
}

impl ToSql for OrderType {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        let value = match self {
            OrderType::Buy => "buy",
            OrderType::Sell => "sell",
        };
        Ok(rusqlite::types::ToSqlOutput::Borrowed(
            rusqlite::types::ValueRef::Text(value.as_bytes()),
        ))
    }
}

impl std::str::FromStr for OrderType {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "buy" => Ok(OrderType::Buy),
            "sell" => Ok(OrderType::Sell),
            _ => Err(()),
        }
    }
}

impl FromSql for OrderType {
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
        match value.as_str()? {
            "buy" => Ok(OrderType::Buy),
            "sell" => Ok(OrderType::Sell),
            _ => Err(rusqlite::types::FromSqlError::InvalidType),
        }
    }
}

impl TryFrom<&rusqlite::Row<'_>> for Order {
    type Error = rusqlite::Error;

    fn try_from(row: &rusqlite::Row<'_>) -> Result<Self, Self::Error> {
        Ok(Self {
            order_id: row.get("order_id")?,
            user_id: row.get("user_id")?,
            item_id: row.get("item_id")?,
            order_type: row.get("type")?,
            batch_price: row.get("batch_price")?,
            batch_size: row.get("batch_size")?,
            total_item_quantity: row.get("total_item_quantity")?,
            remaining_item_quantity: row.get("remaining_item_quantity")?,
            created_at: row.get("created_at")?,
            updated_at: row.get("updated_at")?,
            completed_at: row.get("completed_at")?,
            cancelled_at: row.get("cancelled_at")?,
        })
    }
}

#[derive(Clone, Debug)]
pub struct PooledOrder {
    pub price: f64,
    pub quantity: i64,
}

impl TryFrom<&rusqlite::Row<'_>> for PooledOrder {
    type Error = rusqlite::Error;

    fn try_from(row: &rusqlite::Row<'_>) -> Result<Self, Self::Error> {
        Ok(Self {
            price: row.get("price")?,
            quantity: row.get("quantity")?,
        })
    }
}

#[derive(Clone, Debug)]
pub struct ItemOrders {
    pub buy_orders: Vec<PooledOrder>,
    pub sell_orders: Vec<PooledOrder>,
}

#[derive(Clone, Debug)]
pub struct ListedOrder {
    pub order: Order,
    pub item_name: String,
}

impl TryFrom<&rusqlite::Row<'_>> for ListedOrder {
    type Error = rusqlite::Error;

    fn try_from(row: &rusqlite::Row<'_>) -> Result<Self, Self::Error> {
        Ok(Self {
            order: Order::try_from(row)?,
            item_name: row.get("item_name")?,
        })
    }
}
