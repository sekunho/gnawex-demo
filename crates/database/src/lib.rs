pub mod error;

use su_sqlite::handle::Handle;

use crate::error::DatabaseError;

pub async fn ping(db_handle: &Handle) -> Result<(), DatabaseError> {
    let conn = db_handle.get_read_conn().await?;
    conn.interact(|conn| conn.query_row("SELECT 1", [], |row| row.get::<_, i64>(0)))
        .await??;
    Ok(())
}
