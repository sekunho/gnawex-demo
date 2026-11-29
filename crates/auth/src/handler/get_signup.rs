use axum::response::Html;

use crate::view;

pub async fn run() -> Html<String> {
    html::render(view::SignupPage {
        error: None,
        errors: None,
    })
}
