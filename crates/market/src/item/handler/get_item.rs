use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Html,
};
use html::PageError;
use model::ItemId;

use crate::{HandlerEnv, item};

pub async fn run(
    State(env): State<Arc<HandlerEnv>>,
    Path(item_id): Path<i64>,
) -> Result<Html<String>, PageError> {
    let Some((item, orders)) = item::service::get(&env.database, ItemId::new(item_id)).await?
    else {
        return Err(PageError::new(StatusCode::NOT_FOUND, "Item not found"));
    };
    Ok(html::render(item::view::show(&item, &orders)))
}
