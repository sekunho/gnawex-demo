use axum::{
    body::Body,
    extract::State,
    http::{Response, StatusCode},
    response::{IntoResponse, Redirect},
};
use su_auth::auth::AuthHandle;
use su_axum::{
    deserialize::DeserializeFormUrlEncoded,
    field::{FieldErrors, Fields},
    form::{Form, FormRejection},
};

use html::PageError;

use crate::{AuthState, Credentials, SqliteBackend, client_ip::ClientIp, view};

pub struct LoginForm {
    pub username: String,
    pub password: String,
}

impl DeserializeFormUrlEncoded for LoginForm {
    fn deserialize(mut fields: Fields) -> Result<Self, FieldErrors> {
        let username = fields.required::<String>("username", "must be a string");
        let password = fields.required::<String>("password", "must be a string");

        match (username, password) {
            (Some(username), Some(password)) if fields.is_valid() => {
                Ok(LoginForm { username, password })
            }
            _ => Err(fields.into_error())?,
        }
    }
}

pub async fn run(
    State(state): State<AuthState>,
    ip: ClientIp,
    auth: AuthHandle<SqliteBackend>,
    form: Result<Form<LoginForm>, FormRejection>,
) -> Result<Response<Body>, PageError> {
    let Ok(Form(form)) = form else {
        return render_error("Enter a username and password");
    };

    if state
        .login_limiter
        .check_key(&(ip.0, form.username.clone()))
        .is_err()
    {
        tracing::warn!(
            event = "login_rate_limited",
            username = ?form.username,
            %ip,
            "too many login attempts for username"
        );
        return Err(PageError::new(
            StatusCode::TOO_MANY_REQUESTS,
            "Too many login attempts for this account. Wait a few minutes and try again.",
        ));
    }

    let username = form.username.clone();
    let credentials = Credentials {
        username: form.username,
        password: form.password.into(),
    };

    match auth.login(credentials).await {
        Ok(()) => {
            tracing::info!(event = "login_succeeded", ?username, %ip, "login succeeded");
            Ok(Redirect::to("/").into_response())
        }
        Err(err) => {
            tracing::warn!(event = "login_failed", ?username, %ip, reason = %err, "login failed");
            render_error("Those credentials did not match")
        }
    }
}

fn render_error(message: &str) -> Result<Response<Body>, PageError> {
    Ok((
        StatusCode::UNPROCESSABLE_ENTITY,
        html::render(view::LoginPage {
            error: Some(message),
        }),
    )
        .into_response())
}
