use std::sync::Arc;

use axum::{Router, extract::State, http::StatusCode, routing};
use su_sqlite::handle::Handle;

pub fn routes(db_handle: Arc<Handle>) -> Router {
    Router::new()
        .route("/healthz", routing::get(get_health))
        .with_state(db_handle)
}

async fn get_health(State(db_handle): State<Arc<Handle>>) -> StatusCode {
    match database::ping(&db_handle).await {
        Ok(()) => StatusCode::OK,
        Err(err) => {
            tracing::error!(event = "health_check_failed", reason = %err, "health check failed");
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
}
