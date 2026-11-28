use axum::response::Html;

use crate::view;

pub async fn run() -> Html<String> {
    html::render(view::login(None))
}
