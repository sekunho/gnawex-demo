use deadpool_sqlite::rusqlite::{self, Transaction};

pub fn get(txn: &Transaction<'_>) -> Result<i64, rusqlite::Error> {
    txn.query_row(crate::sql::SELECT_NUMBER_QUERY, [], |row| row.get("id"))
}

pub struct Foo {
    pub id: i64,
    pub name: String,
    pub status: String,
    pub quantity: i64,
}

impl TryFrom<&rusqlite::Row<'_>> for Foo {
    type Error = rusqlite::Error;

    fn try_from(row: &rusqlite::Row<'_>) -> Result<Self, Self::Error> {
        Ok(Foo {
            id: row.get("id")?,
            name: row.get("name")?,
            status: row.get("status")?,
            quantity: row.get("quantity")?,
        })
    }
}

pub fn list(txn: &Transaction<'_>) -> Result<Vec<Foo>, rusqlite::Error> {
    let mut statement = txn.prepare_cached(crate::sql::SELECT_NUMBERS_QUERY)?;
    let rows = statement.query_map([], |row| Foo::try_from(row))?;
    rows.collect()
}

#[cfg(test)]
mod tests {
    use deadpool_sqlite::rusqlite::Connection;

    #[test]
    fn select_number_returns_one() {
        let mut conn = Connection::open_in_memory().unwrap();
        let txn = conn.transaction().unwrap();
        assert_eq!(super::get(&txn).unwrap(), 1);
    }

    #[test]
    fn select_numbers_returns_all_rows() {
        let mut conn = Connection::open_in_memory().unwrap();
        let txn = conn.transaction().unwrap();
        let ids: Vec<i64> = super::list(&txn)
            .unwrap()
            .iter()
            .map(|row| row.id)
            .collect();
        assert_eq!(ids, vec![1, 2, 3]);
    }
}
