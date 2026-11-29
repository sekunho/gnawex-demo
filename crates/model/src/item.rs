use deadpool_sqlite::rusqlite::{self, ToSql, types::FromSql};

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
}

impl std::fmt::Display for ItemId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl<'de> serde_core::Deserialize<'de> for ItemId {
    fn deserialize<D: serde_core::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        i64::deserialize(deserializer).map(Self)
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
