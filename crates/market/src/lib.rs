pub mod dispute;
pub mod item;
pub mod order;
pub mod trade;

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
            .route(
                "/items/{item_id}",
                routing::get(item::handler::get_item::run),
            )
            .route(
                "/orders",
                routing::get(order::handler::get_orders::run).post(order::handler::post_order::run),
            )
            .route(
                "/orders/{order_id}",
                routing::get(order::handler::get_order::run),
            )
            .route(
                "/orders/{order_id}/cancel",
                routing::post(order::handler::post_order_cancel::run),
            )
            .route("/trades", routing::get(trade::handler::get_trades::run))
            .route(
                "/trades/{trade_id}/confirm",
                routing::post(trade::handler::post_trade_confirm::run),
            )
            .route(
                "/trades/{trade_id}/report",
                routing::post(dispute::handler::post_trade_report::run),
            )
            .with_state(Arc::new(self))
    }
}
