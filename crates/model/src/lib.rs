use deadpool_sqlite::rusqlite::{self, ToSql};

#[derive(Clone, Debug)]
pub struct HunterSnuid(pub String);

impl ToSql for HunterSnuid {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        Ok(rusqlite::types::ToSqlOutput::Borrowed(
            rusqlite::types::ValueRef::Text(self.0.as_bytes()),
        ))
    }
}
