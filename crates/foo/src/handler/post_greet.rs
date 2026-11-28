use std::sync::Arc;

use axum::{
    body::Body,
    extract::State,
    http::{Response, StatusCode},
    response::IntoResponse,
};
use su_axum::{
    deserialize::DeserializeFormUrlEncoded,
    field::{FieldErrors, Fields},
    form::{Form, FormRejection},
};

use html::PageError;

use crate::{HandlerEnv, view};

pub struct GreetForm {
    pub name: String,
}

impl DeserializeFormUrlEncoded for GreetForm {
    fn deserialize(mut fields: Fields) -> Result<Self, FieldErrors> {
        let name = fields.required::<String>("name", "must be a string");

        match name {
            Some(name) if fields.is_valid() => Ok(GreetForm { name }),
            _ => Err(fields.into_error())?,
        }
    }
}

pub async fn run(
    State(env): State<Arc<HandlerEnv>>,
    form: Result<Form<GreetForm>, FormRejection>,
) -> Result<Response<Body>, PageError> {
    match form {
        Ok(Form(form)) => Ok(html::render(view::greet(&form.name)).into_response()),
        Err(FormRejection::InvalidBody { errors, raw_form }) => {
            let numbers = crate::service::get_numbers(&env.database).await?;

            let name = raw_form
                .get("name")
                .and_then(|values| values.first())
                .map(String::as_str)
                .unwrap_or("");
            let error = errors.to_string();
            let html = html::render(view::home(&numbers, Some(&error), name));

            Ok((StatusCode::UNPROCESSABLE_ENTITY, html).into_response())
        }
        Err(err) => Ok(err.into_response()),
    }
}
