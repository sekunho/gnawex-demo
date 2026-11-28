use std::sync::Arc;

use axum::{extract::State, response::Html};
use html::PageError;

use crate::{HandlerEnv, item};

pub async fn run(State(env): State<Arc<HandlerEnv>>) -> Result<Html<String>, PageError> {
    let items = item::service::list(&env.database).await?;
    Ok(html::render(crate::item::view::index(items.as_slice())))
}
