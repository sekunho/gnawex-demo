use axum::{
    body::Body,
    extract::State,
    http::{Response, StatusCode},
    response::{IntoResponse, Redirect},
};
use html::PageError;
use maud::Render;
use model::{ClientIp, HunterSnuid, Username};
use su_auth::password::{Password, PasswordHash};
use su_axum::{
    deserialize::DeserializeFormUrlEncoded,
    field::{FieldError, FieldErrors, Fields},
    form::{Form, FormRejection},
};
use user::{repository::CreateUser, service::CreateUserError};

use crate::{handler::HandlerEnv, view};

const PASSWORD_MIN: usize = 16;
const PASSWORD_MAX: usize = 80;

pub struct SignupForm {
    pub username: Username,
    pub password: Password,
    pub hunter_snuid: HunterSnuid,
}

impl DeserializeFormUrlEncoded for SignupForm {
    fn deserialize(mut fields: Fields) -> Result<Self, FieldErrors> {
        let username = fields.required::<Username>(
            "username",
            "Username must be 3 to 32 letters, numbers, _ or -",
        );
        let password = fields.required::<String>("password", "must be a string");
        let hunter_snuid = fields.required::<HunterSnuid>(
            "hunter_snuid",
            "Hunter SNUID must be 1 to 64 letters, numbers, _ or -",
        );

        let password_is_invalid = password.as_ref().is_some_and(|password| {
            !(PASSWORD_MIN..=PASSWORD_MAX).contains(&password.chars().count())
        });

        match (username, password, hunter_snuid) {
            (Some(username), Some(password), Some(hunter_snuid))
                if fields.is_valid() && !password_is_invalid =>
            {
                Ok(SignupForm {
                    username,
                    password: password.into(),
                    hunter_snuid,
                })
            }
            _ => {
                let mut errors = fields.into_error();
                if password_is_invalid {
                    errors.0.push((
                        "password",
                        FieldError::Invalid("Password must be 16 to 80 characters"),
                    ));
                }
                Err(errors)
            }
        }
    }
}

pub async fn run(
    State(env): State<HandlerEnv>,
    ip: ClientIp,
    form: Result<Form<SignupForm>, FormRejection>,
) -> Result<Response<Body>, PageError> {
    let form = match form {
        Ok(Form(form)) => form,
        Err(FormRejection::InvalidBody { errors, .. }) => {
            return Ok((
                StatusCode::UNPROCESSABLE_ENTITY,
                view::SignupPage {
                    error: None,
                    errors: Some(&errors),
                }
                .render(),
            )
                .into_response());
        }
        Err(_) => return Ok(render_error("Enter a username and password")),
    };

    let username = form.username.clone();

    let password_hash = match PasswordHash::argon2_hash(&crate::ARGON2, &form.password) {
        Ok(password_hash) => password_hash,
        Err(err) => {
            tracing::error!(event = "signup_failed", ?username, %ip, error = %err, "signup failed");
            return Err(PageError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Something went wrong",
            ));
        }
    };

    let new_user = CreateUser {
        username: form.username,
        password_hash,
        hunter_snuid: form.hunter_snuid,
    };

    match user::service::create(&env.database, new_user).await {
        Ok(_) => {
            tracing::info!(event = "signup_succeeded", ?username, %ip, "account created");
            Ok(Redirect::to("/login").into_response())
        }
        Err(CreateUserError::UsernameTaken) => {
            tracing::info!(event = "signup_username_taken", ?username, %ip, "signup rejected");
            Ok(render_error("That username is taken"))
        }
        Err(err) => {
            tracing::error!(event = "signup_failed", ?username, %ip, error = %err, "signup failed");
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
        view::SignupPage {
            error: Some(message),
            errors: None,
        }
        .render(),
    )
        .into_response()
}
