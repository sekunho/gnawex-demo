use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Redirect,
};
use html::PageError;
use model::TradeId;
use su_auth::user::CurrentUser;

use crate::{HandlerEnv, dispute};

pub async fn run(
    State(env): State<Arc<HandlerEnv>>,
    CurrentUser(user): CurrentUser<auth::SqliteBackend>,
    Path(trade_id): Path<i64>,
) -> Result<Redirect, PageError> {
    let new_dispute = dispute::repository::CreateDispute {
        trade_id: TradeId::new(trade_id),
        reporter_user_id: user.id,
    };

    if !dispute::service::create(&env.database, new_dispute).await? {
        tracing::info!(
            event = "trade_report_rejected",
            user_id = user.id.as_i64(),
            trade_id,
            "trade report rejected"
        );
        return Err(PageError::new(StatusCode::NOT_FOUND, "Trade not found"));
    }

    tracing::info!(
        event = "trade_reported",
        user_id = user.id.as_i64(),
        trade_id,
        "trade reported"
    );
    Ok(Redirect::to("/trades"))
}
