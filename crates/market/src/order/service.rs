use database::error::DatabaseError;
use deadpool_sqlite::rusqlite::{self, TransactionBehavior};
use model::{Item, MatchedTrade, Order, OrderId, OrderType};

use super::repository::{self, CreateOrder, GetMatchingOpposites, UpdateOrder};
use crate::trade::repository::{self as trade_repository, CreateTrade};

pub async fn create(
    db_handle: &su_sqlite::handle::Handle,
    new_order: CreateOrder,
) -> Result<Option<OrderId>, DatabaseError> {
    let conn = db_handle.get_write_conn().await?;
    let order_id = conn
        .interact(move |conn| -> Result<Option<OrderId>, rusqlite::Error> {
            let txn = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;

            if crate::item::repository::get(&txn, new_order.item_id)?.is_none() {
                return Ok(None);
            }

            let opposite_type = match new_order.order_type {
                OrderType::Buy => OrderType::Sell,
                OrderType::Sell => OrderType::Buy,
            };

            let matching_orders = repository::get_matching_opposites(
                &txn,
                &GetMatchingOpposites {
                    user_id: new_order.user_id,
                    item_id: new_order.item_id,
                    order_type: opposite_type,
                    batch_price: new_order.batch_price,
                    batch_size: new_order.batch_size,
                    item_quantity: new_order.total_item_quantity,
                },
            )?;

            let matched_quantity: i64 = matching_orders
                .iter()
                .map(|order| order.remaining_item_quantity)
                .sum();
            let order_id = repository::create(
                &txn,
                &new_order,
                new_order.total_item_quantity - matched_quantity.min(new_order.total_item_quantity),
            )?;

            let mut new_order_remaining_quantity = new_order.total_item_quantity;
            let mut trades = Vec::new();
            let mut updates = Vec::new();

            for opposite in matching_orders {
                if new_order_remaining_quantity == 0 {
                    break;
                }

                let item_quantity =
                    new_order_remaining_quantity.min(opposite.remaining_item_quantity);
                new_order_remaining_quantity -= item_quantity;

                let (buy_order_id, sell_order_id) = match new_order.order_type {
                    OrderType::Buy => (order_id, opposite.order_id),
                    OrderType::Sell => (opposite.order_id, order_id),
                };

                trades.push(CreateTrade {
                    buy_order_id,
                    sell_order_id,
                    item_quantity,
                    total_price: item_quantity / new_order.batch_size * new_order.batch_price,
                });

                updates.push(UpdateOrder {
                    order_id: opposite.order_id,
                    remaining_item_quantity: opposite.remaining_item_quantity - item_quantity,
                });
            }

            repository::update(&txn, &updates)?;
            trade_repository::create(&txn, &trades)?;

            txn.commit()?;
            Ok(Some(order_id))
        })
        .await??;

    Ok(order_id)
}

pub async fn get(
    db_handle: &su_sqlite::handle::Handle,
    query: repository::GetOrder,
) -> Result<Option<(Order, Item, Vec<MatchedTrade>)>, DatabaseError> {
    let conn = db_handle.get_read_conn().await?;
    let order = conn
        .interact(
            move |conn| -> Result<Option<(Order, Item, Vec<MatchedTrade>)>, rusqlite::Error> {
                let txn = conn.transaction()?;
                let Some(order) = repository::get(&txn, &query)? else {
                    return Ok(None);
                };
                let Some(item) = crate::item::repository::get(&txn, order.item_id)? else {
                    return Ok(None);
                };
                let trades = trade_repository::list_by_order(&txn, order.order_id)?;
                Ok(Some((order, item, trades)))
            },
        )
        .await??;
    Ok(order)
}

pub async fn cancel(
    db_handle: &su_sqlite::handle::Handle,
    cancel: repository::CancelOrder,
) -> Result<bool, DatabaseError> {
    let conn = db_handle.get_write_conn().await?;
    let cancelled = conn
        .interact(move |conn| -> Result<bool, rusqlite::Error> {
            let txn = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let cancelled = repository::cancel(&txn, &cancel)?;
            txn.commit()?;
            Ok(cancelled)
        })
        .await??;
    Ok(cancelled)
}

pub async fn list(
    db_handle: &su_sqlite::handle::Handle,
    user_id: model::UserId,
) -> Result<Vec<model::ListedOrder>, DatabaseError> {
    let conn = db_handle.get_read_conn().await?;
    let orders = conn
        .interact(
            move |conn| -> Result<Vec<model::ListedOrder>, rusqlite::Error> {
                let txn = conn.transaction()?;
                repository::list_by_user(&txn, user_id)
            },
        )
        .await??;
    Ok(orders)
}
