use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Redirect,
};
use html::PageError;
use model::OrderId;
use su_auth::user::CurrentUser;

use crate::{HandlerEnv, order};

pub async fn run(
    State(env): State<Arc<HandlerEnv>>,
    CurrentUser(user): CurrentUser<auth::SqliteBackend>,
    Path(order_id): Path<i64>,
) -> Result<Redirect, PageError> {
    let cancel = order::repository::CancelOrder {
        order_id: OrderId::new(order_id),
        user_id: user.id,
    };

    if !order::service::cancel(&env.database, cancel).await? {
        tracing::info!(
            event = "order_cancel_rejected",
            user_id = user.id.as_i64(),
            order_id,
            "order cancel rejected"
        );
        return Err(PageError::new(StatusCode::NOT_FOUND, "Order not found"));
    }

    tracing::info!(
        event = "order_cancelled",
        user_id = user.id.as_i64(),
        order_id,
        "order cancelled"
    );
    Ok(Redirect::to("/orders"))
}
