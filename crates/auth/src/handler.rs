pub mod get_login;
pub mod get_signup;
pub mod post_login;
pub mod post_logout;
pub mod post_signup;

use std::sync::Arc;

use crate::login_limit;

#[derive(Clone)]
pub struct HandlerEnv {
    pub database: Arc<su_sqlite::handle::Handle>,
    pub login_limiter: login_limit::LoginLimiter,
}
