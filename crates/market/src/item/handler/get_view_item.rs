use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
};
use html::PageError;
use maud::{Markup, Render};
use model::ItemId;
use su_auth::user::CurrentUser;

use crate::{HandlerEnv, item};

pub async fn run(
    State(env): State<Arc<HandlerEnv>>,
    current_user: Option<CurrentUser<auth::SqliteBackend>>,
    Path(item_id): Path<i64>,
) -> Result<Markup, PageError> {
    let Some((item, orders)) = item::service::get(&env.database, ItemId::new(item_id)).await?
    else {
        return Err(PageError::new(StatusCode::NOT_FOUND, "Item not found"));
    };
    let current_user = current_user.map(|CurrentUser(user)| user);
    Ok(item::view::ViewItemPage {
        current_user: current_user.as_ref(),
        item: &item,
        orders: &orders,
        raw_form: None,
        errors: None,
    }
    .render())
}
