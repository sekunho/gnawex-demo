pub mod backend;
pub mod error;
pub mod handler;
pub mod ip_limit;
pub mod login_limit;
pub mod password;
pub mod repository;
pub mod session;
pub mod sql;
pub mod view;

use std::sync::{Arc, LazyLock};

pub use backend::{Credentials, SqliteBackend};
pub use error::AuthenticateError;
pub use password::ARGON2;
pub use session::{
    MAX_SESSION_LIFETIME, REFRESH_AFTER, REFRESH_BATCH_SIZE, REFRESH_BUFFER,
    REFRESH_FLUSH_INTERVAL, SESSION_COOKIE, SESSION_TTL, Session,
};

use handler::HandlerEnv;

pub fn routes(database: Arc<su_sqlite::handle::Handle>) -> axum::Router {
    LazyLock::force(&password::DUMMY_HASH);

    let state = HandlerEnv {
        database,
        login_limiter: login_limit::limiter(),
    };

    axum::Router::new()
        .route(
            "/login",
            axum::routing::get(handler::get_login::run).post(handler::post_login::run),
        )
        .route(
            "/signup",
            axum::routing::get(handler::get_signup::run).post(handler::post_signup::run),
        )
        .route("/logout", axum::routing::post(handler::post_logout::run))
        .with_state(state)
        .layer(axum::middleware::from_fn_with_state(
            ip_limit::limiter(),
            ip_limit::check,
        ))
}
