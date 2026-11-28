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

#[derive(Clone, Debug)]
pub struct Item {
    pub item_id: ItemId,
    pub item_type: String,
    pub name: String,
    pub slug: String,
    pub classification: String,
    pub thumbnail: String,
    pub mousehunt_wiki_link: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ItemId(i64);

impl ItemId {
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
