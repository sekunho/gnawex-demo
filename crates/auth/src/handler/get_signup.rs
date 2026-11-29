use maud::{Markup, Render};

use crate::view;

pub async fn run() -> Markup {
    view::SignupPage {
        error: None,
        errors: None,
    }
    .render()
}
