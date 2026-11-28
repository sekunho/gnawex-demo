use std::sync::Arc;

use axum::{extract::State, http::StatusCode, response::Html};
use su_axum::{
    deserialize::DeserializeFormUrlEncoded,
    field::{FieldErrors, Fields},
    query::Query,
};

use html::PageError;

use crate::{HandlerEnv, service::GetNumberError, view};

pub struct Message {
    messages: Option<Vec<String>>,
    count: i64,
}

impl DeserializeFormUrlEncoded for Message {
    fn deserialize(mut f: Fields) -> Result<Self, FieldErrors> {
        let messages = f.optional_vec::<String>("message", "must be string");
        let count = f.optional::<i64>("count", "must be a number").unwrap_or(0);
        Ok(Message { messages, count })
    }
}

impl From<GetNumberError> for PageError {
    fn from(err: GetNumberError) -> Self {
        tracing::error!("{}", err.to_string());
        PageError::new(StatusCode::INTERNAL_SERVER_ERROR, "Something went wrong")
    }
}

pub async fn run(
    State(env): State<Arc<HandlerEnv>>,
    Query(msg): Query<Message>,
) -> Result<Html<String>, PageError> {
    tracing::info!("SECRET MESSAGE: {:#?} COUNT: {}", msg.messages, msg.count);
    let numbers = crate::service::get_numbers(&env.database).await?;
    Ok(html::render(view::home(&numbers, None, "")))
}
