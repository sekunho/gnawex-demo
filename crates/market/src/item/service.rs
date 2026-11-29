use database::error::DatabaseError;
use deadpool_sqlite::rusqlite;
use model::Item;

use crate::item;

pub async fn list(db_handle: &su_sqlite::handle::Handle) -> Result<Vec<Item>, DatabaseError> {
    let conn = db_handle.get_read_conn().await?;
    let items = conn
        .interact(|conn| -> Result<Vec<Item>, rusqlite::Error> {
            let txn = conn.transaction()?;
            item::repository::list(&txn)
        })
        .await??;
    Ok(items)
}

pub async fn get(
    db_handle: &su_sqlite::handle::Handle,
    item_id: model::ItemId,
) -> Result<Option<(Item, model::ItemOrders)>, DatabaseError> {
    let conn = db_handle.get_read_conn().await?;
    let item = conn
        .interact(
            move |conn| -> Result<Option<(Item, model::ItemOrders)>, rusqlite::Error> {
                let txn = conn.transaction()?;
                let Some(item) = item::repository::get(&txn, item_id)? else {
                    return Ok(None);
                };
                let buy_orders =
                    crate::order::repository::list_open(&txn, item_id, model::OrderType::Buy)?;
                let sell_orders =
                    crate::order::repository::list_open(&txn, item_id, model::OrderType::Sell)?;
                Ok(Some((
                    item,
                    model::ItemOrders {
                        buy_orders,
                        sell_orders,
                    },
                )))
            },
        )
        .await??;
    Ok(item)
}
