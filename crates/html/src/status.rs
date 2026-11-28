use maud::{Markup, html};

use crate::{BaseLayout, Nav, base_layout};

pub fn not_found(message: &str) -> Markup {
    base_layout(BaseLayout {
        title: "Not found",
        nav: Nav::None,
        current_user: None,
        sidebar: None,
        body: html! {
            h1 { "404 Not found" }
            p { (message) }
            p { a href="/" { "Back home" } }
        },
    })
}

pub fn unauthorized(message: &str) -> Markup {
    base_layout(BaseLayout {
        title: "Log in required",
        nav: Nav::None,
        current_user: None,
        sidebar: None,
        body: html! {
            h1 { "401 Log in required" }
            p { (message) }
            p { a href="/login" { "Log in" } }
        },
    })
}

pub fn forbidden(message: &str) -> Markup {
    base_layout(BaseLayout {
        title: "Forbidden",
        nav: Nav::None,
        current_user: None,
        sidebar: None,
        body: html! {
            h1 { "403 Forbidden" }
            p { (message) }
            p { a href="/" { "Back home" } }
        },
    })
}

pub fn server_error() -> Markup {
    base_layout(BaseLayout {
        title: "Something went wrong",
        nav: Nav::None,
        current_user: None,
        sidebar: None,
        body: html! {
            h1 { "500 Server error" }
            p role="alert" { "The server hit an error. It has been logged." }
            p { a href="/" { "Back home" } }
        },
    })
}

pub fn too_many_requests(message: &str) -> Markup {
    base_layout(BaseLayout {
        title: "Too many requests",
        nav: Nav::None,
        current_user: None,
        sidebar: None,
        body: html! {
            h1 { "429 Too many requests" }
            p { (message) }
            p { a href="/" { "Back home" } }
        },
    })
}
