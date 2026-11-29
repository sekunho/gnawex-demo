use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
};
use html::PageError;
use maud::{Markup, Render};
use model::OrderId;
use su_auth::user::CurrentUser;

use crate::{HandlerEnv, order};

pub async fn run(
    State(env): State<Arc<HandlerEnv>>,
    CurrentUser(user): CurrentUser<auth::SqliteBackend>,
    Path(order_id): Path<i64>,
) -> Result<Markup, PageError> {
    let query = order::repository::GetOrder {
        order_id: OrderId::new(order_id),
        user_id: user.id,
    };
    let Some((order, item, trades)) = order::service::get(&env.database, query).await? else {
        return Err(PageError::new(StatusCode::NOT_FOUND, "Order not found"));
    };
    Ok(order::view::ViewOrderPage {
        current_user: Some(&user),
        order: &order,
        item: &item,
        trades: &trades,
    }
    .render())
}
