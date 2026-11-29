use maud::{Markup, Render};

use crate::view;

pub async fn run() -> Markup {
    view::LoginPage {
        error: None,
        errors: None,
    }
    .render()
}
