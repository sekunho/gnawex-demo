pub mod handler;
pub mod repository;
pub mod service;
pub mod sql;
pub mod view;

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
            .route("/", routing::get(handler::get_index::run))
            .route("/greet", routing::post(handler::post_greet::run))
            .route("/about", routing::get(handler::get_about::run))
            .route("/table", routing::get(handler::get_table::run))
            .with_state(Arc::new(self))
    }
}
