use std::sync::Arc;

use axum::extract::State;
use html::PageError;
use maud::{Markup, Render};
use su_auth::user::CurrentUser;

use crate::{HandlerEnv, order};

pub async fn run(
    State(env): State<Arc<HandlerEnv>>,
    CurrentUser(user): CurrentUser<auth::SqliteBackend>,
) -> Result<Markup, PageError> {
    let orders = order::service::list(&env.database, user.id).await?;
    Ok(order::view::OrderIndexPage {
        current_user: Some(&user),
        orders: &orders,
    }
    .render())
}
