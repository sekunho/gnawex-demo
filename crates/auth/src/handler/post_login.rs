use axum::{
    body::Body,
    extract::State,
    http::{Response, StatusCode},
    response::{IntoResponse, Redirect},
};
use model::{ClientIp, Username};
use su_auth::{auth::AuthHandle, error::LoginError, password::Password};
use su_axum::{
    deserialize::DeserializeFormUrlEncoded,
    field::{FieldErrors, Fields},
    form::{Form, FormRejection},
};

use html::PageError;
use maud::Render;

use crate::{Credentials, SqliteBackend, handler::HandlerEnv, view};

pub struct LoginForm {
    pub username: Username,
    pub password: Password,
}

impl DeserializeFormUrlEncoded for LoginForm {
    fn deserialize(mut fields: Fields) -> Result<Self, FieldErrors> {
        let username = fields.required::<Username>("username", "Those credentials did not match");
        let password = fields.required::<String>("password", "must be a string");

        match (username, password) {
            (Some(username), Some(password)) if fields.is_valid() => Ok(LoginForm {
                username,
                password: password.into(),
            }),
            _ => Err(fields.into_error())?,
        }
    }
}

pub async fn run(
    State(env): State<HandlerEnv>,
    ip: ClientIp,
    auth: AuthHandle<SqliteBackend>,
    form: Result<Form<LoginForm>, FormRejection>,
) -> Result<Response<Body>, PageError> {
    let form = match form {
        Ok(Form(form)) => form,
        Err(FormRejection::InvalidBody { errors, .. }) => {
            return Ok((
                StatusCode::UNPROCESSABLE_ENTITY,
                view::LoginPage {
                    error: None,
                    errors: Some(&errors),
                }
                .render(),
            )
                .into_response());
        }
        Err(_) => return render_error("Enter a username and password"),
    };

    if env
        .login_limiter
        .check_key(&(ip.0, form.username.as_str().to_owned()))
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
        password: form.password,
    };

    match auth.login(credentials).await {
        Ok(()) => {
            tracing::info!(event = "login_succeeded", ?username, %ip, "login succeeded");
            Ok(Redirect::to("/").into_response())
        }
        Err(LoginError::Authenticate(err)) => {
            tracing::warn!(event = "login_failed", ?username, %ip, reason = %err, "login failed");
            render_error("Those credentials did not match")
        }
        Err(LoginError::CreateSession(err)) => {
            tracing::error!(event = "login_failed", ?username, %ip, reason = %err, "login failed");
            render_error("Those credentials did not match")
        }
        Err(err @ LoginError::AlreadyLoggedIn) => {
            tracing::warn!(event = "login_failed", ?username, %ip, reason = %err, "login failed");
            render_error("Those credentials did not match")
        }
    }
}

fn render_error(message: &str) -> Result<Response<Body>, PageError> {
    Ok((
        StatusCode::UNPROCESSABLE_ENTITY,
        view::LoginPage {
            error: Some(message),
            errors: None,
        }
        .render(),
    )
        .into_response())
}
