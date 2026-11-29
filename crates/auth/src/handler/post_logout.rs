use axum::{
    http::{HeaderName, HeaderValue},
    response::{IntoResponse, Redirect, Response},
};
use su_auth::auth::{AuthHandle, LogoutFilter};

use crate::{SqliteBackend, client_ip::ClientIp};

const CLEAR_SITE_DATA: HeaderName = HeaderName::from_static("clear-site-data");

pub async fn run(ip: ClientIp, auth: AuthHandle<SqliteBackend>) -> Response {
    let user_id = auth.session_user_id().await.map(|id| *id.raw_id());

    match auth.logout(LogoutFilter::CurrentSession).await {
        Ok(()) => {
            tracing::info!(event = "logout", user_id = user_id.map(tracing::field::display), %ip, "logged out")
        }
        Err(err) => tracing::info!(event = "logout_without_session", %ip, reason = %err, "logout"),
    }

    (
        [(
            CLEAR_SITE_DATA,
            HeaderValue::from_static(r#""cache", "cookies", "storage""#),
        )],
        Redirect::to("/login"),
    )
        .into_response()
}
