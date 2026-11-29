use std::sync::Arc;

use axum::extract::State;
use html::PageError;
use maud::{Markup, Render};
use su_auth::user::CurrentUser;

use crate::{HandlerEnv, trade};

pub async fn run(
    State(env): State<Arc<HandlerEnv>>,
    CurrentUser(user): CurrentUser<auth::SqliteBackend>,
) -> Result<Markup, PageError> {
    let trades = trade::service::list(&env.database, user.id).await?;
    Ok(trade::view::TradeIndexPage {
        current_user: Some(&user),
        trades: &trades,
    }
    .render())
}
