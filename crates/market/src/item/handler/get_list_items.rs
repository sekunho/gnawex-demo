use std::sync::Arc;

use axum::extract::State;
use html::PageError;
use maud::{Markup, Render};
use su_auth::user::CurrentUser;

use crate::{HandlerEnv, item};

pub async fn run(
    State(env): State<Arc<HandlerEnv>>,
    current_user: Option<CurrentUser<auth::SqliteBackend>>,
) -> Result<Markup, PageError> {
    let items = item::service::list(&env.database).await?;
    let current_user = current_user.map(|CurrentUser(user)| user);
    Ok(item::view::CatalogPage {
        current_user: current_user.as_ref(),
        items: &items,
    }
    .render())
}
