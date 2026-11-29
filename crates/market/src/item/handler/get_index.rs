use std::sync::Arc;

use axum::{extract::State, response::Html};
use html::PageError;
use su_auth::user::CurrentUser;

use crate::{HandlerEnv, item};

pub async fn run(
    State(env): State<Arc<HandlerEnv>>,
    current_user: Option<CurrentUser<auth::SqliteBackend>>,
) -> Result<Html<String>, PageError> {
    let items = item::service::list(&env.database).await?;
    let current_user = current_user.map(|CurrentUser(user)| user);
    Ok(html::render(item::view::CatalogPage {
        current_user: current_user.as_ref(),
        items: &items,
    }))
}
