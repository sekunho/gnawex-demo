use std::sync::Arc;

use axum::{extract::State, response::Html};
use html::PageError;
use su_auth::user::CurrentUser;

use crate::{HandlerEnv, order};

pub async fn run(
    State(env): State<Arc<HandlerEnv>>,
    CurrentUser(user): CurrentUser<auth::SqliteBackend>,
) -> Result<Html<String>, PageError> {
    let orders = order::service::list(&env.database, user.id).await?;
    Ok(html::render(order::view::OrderIndexPage {
        current_user: Some(&user),
        orders: &orders,
    }))
}
