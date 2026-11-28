use maud::{Markup, html};

use crate::{Nav, base_layout};

pub fn not_found(message: &str) -> Markup {
    base_layout(
        "Not found",
        Nav::None,
        None,
        html! {
            h1 { "404 Not found" }
            p { (message) }
            p { a href="/" { "Back home" } }
        },
    )
}

pub fn unauthorized(message: &str) -> Markup {
    base_layout(
        "Log in required",
        Nav::None,
        None,
        html! {
            h1 { "401 Log in required" }
            p { (message) }
            p { a href="/login" { "Log in" } }
        },
    )
}

pub fn forbidden(message: &str) -> Markup {
    base_layout(
        "Forbidden",
        Nav::None,
        None,
        html! {
            h1 { "403 Forbidden" }
            p { (message) }
            p { a href="/" { "Back home" } }
        },
    )
}

pub fn server_error() -> Markup {
    base_layout(
        "Something went wrong",
        Nav::None,
        None,
        html! {
            h1 { "500 Server error" }
            p role="alert" { "The server hit an error. It has been logged." }
            p { a href="/" { "Back home" } }
        },
    )
}

pub fn too_many_requests(message: &str) -> Markup {
    base_layout(
        "Too many requests",
        Nav::None,
        None,
        html! {
            h1 { "429 Too many requests" }
            p { (message) }
            p { a href="/" { "Back home" } }
        },
    )
}
