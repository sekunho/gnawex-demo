use deadpool_sqlite::rusqlite::{self, ToSql, types::FromSql};

#[derive(Clone, Debug)]
pub struct HunterSnuid(pub String);

impl ToSql for HunterSnuid {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        Ok(rusqlite::types::ToSqlOutput::Borrowed(
            rusqlite::types::ValueRef::Text(self.0.as_bytes()),
        ))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UserId(i64);

impl UserId {
    pub fn new(id: i64) -> Self {
        Self(id)
    }

    pub fn as_i64(self) -> i64 {
        self.0
    }
}

impl ToSql for UserId {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        self.0.to_sql()
    }
}

impl FromSql for UserId {
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
        let id = value.as_i64()?;
        Ok(Self(id))
    }
}

#[derive(Clone, Debug)]
pub struct User {
    pub id: UserId,
    pub username: String,
}

impl std::fmt::Display for User {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.username)
    }
}

#[derive(Clone, Debug)]
pub struct Item {
    pub item_id: ItemId,
    pub item_type: String,
    pub name: String,
    pub slug: String,
    pub classification: Classification,
    pub thumbnail: String,
    pub mousehunt_wiki_link: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Classification {
    Bait,
    Collectible,
    Convertible,
    CraftingItem,
    MessageItem,
    Potion,
    Skin,
    Stat,
    Trinket,
    Weapon,
}

impl Classification {
    pub fn as_str(self) -> &'static str {
        match self {
            Classification::Bait => "bait",
            Classification::Collectible => "collectible",
            Classification::Convertible => "convertible",
            Classification::CraftingItem => "crafting_item",
            Classification::MessageItem => "message_item",
            Classification::Potion => "potion",
            Classification::Skin => "skin",
            Classification::Stat => "stat",
            Classification::Trinket => "trinket",
            Classification::Weapon => "weapon",
        }
    }
}

impl std::fmt::Display for Classification {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl ToSql for Classification {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        Ok(rusqlite::types::ToSqlOutput::Borrowed(
            rusqlite::types::ValueRef::Text(self.as_str().as_bytes()),
        ))
    }
}

impl FromSql for Classification {
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
        match value.as_str()? {
            "bait" => Ok(Classification::Bait),
            "collectible" => Ok(Classification::Collectible),
            "convertible" => Ok(Classification::Convertible),
            "crafting_item" => Ok(Classification::CraftingItem),
            "message_item" => Ok(Classification::MessageItem),
            "potion" => Ok(Classification::Potion),
            "skin" => Ok(Classification::Skin),
            "stat" => Ok(Classification::Stat),
            "trinket" => Ok(Classification::Trinket),
            "weapon" => Ok(Classification::Weapon),
            _ => Err(rusqlite::types::FromSqlError::InvalidType),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ItemId(i64);

impl ItemId {
    pub fn new(id: i64) -> Self {
        Self(id)
    }

    pub fn as_i64(self) -> i64 {
        self.0
    }
}

impl FromSql for ItemId {
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
        let id = value.as_i64()?;
        Ok(Self(id))
    }
}

impl TryFrom<&rusqlite::Row<'_>> for Item {
    type Error = rusqlite::Error;

    fn try_from(row: &rusqlite::Row<'_>) -> Result<Self, Self::Error> {
        Ok(Self {
            item_id: row.get("item_id")?,
            item_type: row.get("type")?,
            name: row.get("name")?,
            slug: row.get("slug")?,
            classification: row.get("classification")?,
            thumbnail: row.get("thumbnail")?,
            mousehunt_wiki_link: row.get("mousehunt_wiki_link")?,
        })
    }
}

impl ToSql for ItemId {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        self.0.to_sql()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OrderId(i64);

impl OrderId {
    pub fn new(id: i64) -> Self {
        Self(id)
    }

    pub fn as_i64(self) -> i64 {
        self.0
    }
}

impl ToSql for OrderId {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        self.0.to_sql()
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TradeId(i64);

impl TradeId {
    pub fn new(id: i64) -> Self {
        Self(id)
    }

    pub fn as_i64(self) -> i64 {
        self.0
    }
}

impl ToSql for TradeId {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        self.0.to_sql()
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
