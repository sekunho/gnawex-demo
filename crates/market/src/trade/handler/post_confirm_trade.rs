use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Redirect,
};
use html::PageError;
use model::TradeId;
use su_auth::user::CurrentUser;

use crate::{HandlerEnv, rate_limit, trade};

pub async fn run(
    State(env): State<Arc<HandlerEnv>>,
    CurrentUser(user): CurrentUser<auth::SqliteBackend>,
    Path(trade_id): Path<TradeId>,
) -> Result<Redirect, PageError> {
    rate_limit::check(&env.action_limiter, user.id)?;

    let confirm = trade::repository::ConfirmTrade {
        trade_id,
        user_id: user.id,
    };

    if !trade::service::confirm(&env.database, confirm).await? {
        tracing::info!(
            event = "trade_confirm_rejected",
            user_id = %user.id,
            %trade_id,
            "trade confirm rejected"
        );
        return Err(PageError::new(StatusCode::NOT_FOUND, "Trade not found"));
    }

    tracing::info!(
        event = "trade_confirmed",
        user_id = %user.id,
        %trade_id,
        "trade confirmed"
    );
    Ok(Redirect::to("/trades"))
}
