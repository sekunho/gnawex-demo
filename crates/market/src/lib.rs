pub mod dispute;
pub mod item;
pub mod order;
pub mod rate_limit;
pub mod route;
pub mod trade;

use std::sync::Arc;

use axum::{Router, routing};

pub struct HandlerEnv {
    pub database: Arc<su_sqlite::handle::Handle>,
    pub place_order_limiter: rate_limit::UserLimiter,
    pub action_limiter: rate_limit::UserLimiter,
}

impl HandlerEnv {
    pub fn new(database: Arc<su_sqlite::handle::Handle>) -> Self {
        Self {
            database,
            place_order_limiter: rate_limit::place_order_limiter(),
            action_limiter: rate_limit::action_limiter(),
        }
    }

    pub fn routes(self) -> Router {
        axum::Router::new()
            .route("/", routing::get(item::handler::get_list_items::run))
            .route(
                "/items/{item_id}",
                routing::get(item::handler::get_view_item::run),
            )
            .route(
                "/orders",
                routing::get(order::handler::get_list_orders::run)
                    .post(order::handler::post_place_order::run),
            )
            .route(
                route::OrderViewPath::PATH,
                routing::get(order::handler::get_view_order::run),
            )
            .route(
                "/orders/{order_id}/cancel",
                routing::post(order::handler::post_cancel_order::run),
            )
            .route(
                route::TradeIndexPath::PATH,
                routing::get(trade::handler::get_list_trades::run),
            )
            .route(
                "/trades/{trade_id}/confirm",
                routing::post(trade::handler::post_confirm_trade::run),
            )
            .route(
                "/trades/{trade_id}/report",
                routing::post(dispute::handler::post_report_trade::run),
            )
            .with_state(Arc::new(self))
    }
}
