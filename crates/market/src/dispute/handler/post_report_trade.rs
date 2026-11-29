use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Redirect,
};
use html::PageError;
use model::TradeId;
use su_auth::user::CurrentUser;
use su_axum::query::Query;

use crate::{HandlerEnv, dispute, rate_limit, route::TradeActionRedirectTo};

pub async fn run(
    State(env): State<Arc<HandlerEnv>>,
    CurrentUser(user): CurrentUser<auth::SqliteBackend>,
    Path(trade_id): Path<TradeId>,
    Query(redirect_to): Query<TradeActionRedirectTo>,
) -> Result<Redirect, PageError> {
    rate_limit::check(&env.action_limiter, user.id)?;

    let new_dispute = dispute::repository::CreateDispute {
        trade_id,
        reporter_user_id: user.id,
    };

    if !dispute::service::create(&env.database, new_dispute).await? {
        tracing::info!(
            event = "trade_report_rejected",
            user_id = %user.id,
            %trade_id,
            "trade report rejected"
        );
        return Err(PageError::new(StatusCode::NOT_FOUND, "Trade not found"));
    }

    tracing::info!(
        event = "trade_reported",
        user_id = %user.id,
        %trade_id,
        "trade reported"
    );
    Ok(Redirect::to(redirect_to.to_string()))
}
