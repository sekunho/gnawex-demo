use axum::{
    body::Body,
    extract::State,
    http::{Response, StatusCode},
    response::{IntoResponse, Redirect},
};
use html::PageError;
use model::HunterSnuid;
use su_axum::{
    deserialize::DeserializeFormUrlEncoded,
    field::{FieldErrors, Fields},
    form::{Form, FormRejection},
};
use user::{CreateUserError, NewUser};

use crate::{AuthState, client_ip::ClientIp, view};

const PASSWORD_MIN: usize = 16;
const PASSWORD_MAX: usize = 80;
const USERNAME_MIN: usize = 3;

pub struct SignupForm {
    pub username: String,
    pub password: String,
    pub hunter_snuid: HunterSnuid,
}

impl DeserializeFormUrlEncoded for SignupForm {
    fn deserialize(mut fields: Fields) -> Result<Self, FieldErrors> {
        let username = fields.required::<String>("username", "must be a string");
        let password = fields.required::<String>("password", "must be a string");
        let hunter_snuid = fields.required::<String>("hunter_snuid", "must be a string");

        match (username, password, hunter_snuid) {
            (Some(username), Some(password), Some(hunter_snuid)) if fields.is_valid() => {
                Ok(SignupForm {
                    username,
                    password,
                    hunter_snuid: HunterSnuid(hunter_snuid),
                })
            }
            _ => Err(fields.into_error())?,
        }
    }
}

pub async fn run(
    State(state): State<AuthState>,
    ip: ClientIp,
    form: Result<Form<SignupForm>, FormRejection>,
) -> Result<Response<Body>, PageError> {
    let Ok(Form(form)) = form else {
        return Ok(render_error("Enter a username and password"));
    };

    if form.username.chars().count() < USERNAME_MIN {
        return Ok(render_error(&format!(
            "Username must be at least {USERNAME_MIN} characters"
        )));
    }

    if form.hunter_snuid.0.chars().any(char::is_whitespace) {
        return Ok(render_error("Hunter SNUID can't have spaces"));
    }

    let length = form.password.chars().count();
    if !(PASSWORD_MIN..=PASSWORD_MAX).contains(&length) {
        return Ok(render_error(&format!(
            "Password must be {PASSWORD_MIN} to {PASSWORD_MAX} characters"
        )));
    }

    let username = form.username.clone();

    let new_user = NewUser {
        username: form.username,
        password: form.password.into(),
        hunter_snuid: form.hunter_snuid,
    };

    match user::create(&state.database, new_user).await {
        Ok(_) => {
            tracing::info!(event = "signup_succeeded", %username, %ip, "account created");
            Ok(Redirect::to("/login").into_response())
        }
        Err(CreateUserError::UsernameTaken) => {
            tracing::info!(event = "signup_username_taken", %username, %ip, "signup rejected");
            Ok(render_error("That username is taken"))
        }
        Err(err) => {
            tracing::error!(event = "signup_failed", %username, %ip, error = %err, "signup failed");
            Err(PageError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Something went wrong",
            ))
        }
    }
}

fn render_error(message: &str) -> Response<Body> {
    (
        StatusCode::UNPROCESSABLE_ENTITY,
        html::render(view::SignupPage {
            error: Some(message),
        }),
    )
        .into_response()
}
