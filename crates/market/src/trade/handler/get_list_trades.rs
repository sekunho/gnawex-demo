use std::sync::Arc;

use axum::{extract::State, response::Html};
use html::PageError;
use su_auth::user::CurrentUser;

use crate::{HandlerEnv, trade};

pub async fn run(
    State(env): State<Arc<HandlerEnv>>,
    CurrentUser(user): CurrentUser<auth::SqliteBackend>,
) -> Result<Html<String>, PageError> {
    let trades = trade::service::list(&env.database, user.id).await?;
    Ok(html::render(trade::view::TradeIndexPage {
        current_user: Some(&user),
        trades: &trades,
    }))
}
