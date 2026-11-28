pub mod item;

use std::sync::Arc;

use axum::{Router, routing};

pub struct HandlerEnv {
    pub database: Arc<su_sqlite::handle::Handle>,
}

impl HandlerEnv {
    pub fn new(database: Arc<su_sqlite::handle::Handle>) -> Self {
        Self { database }
    }

    pub fn routes(self) -> Router {
        axum::Router::new()
            .route("/", routing::get(item::handler::get_index::run))
            .with_state(Arc::new(self))
    }
}
