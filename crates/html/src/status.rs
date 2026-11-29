use maud::{Markup, Render, html};

use crate::{BaseLayout, Nav};

pub struct NotFoundPage<'a> {
    pub message: &'a str,
}

impl Render for NotFoundPage<'_> {
    fn render(&self) -> Markup {
        BaseLayout {
            title: "Not found",
            current_page: Nav::None,
            current_user: None,
            sidebar: None,
            body: html! {
                h1 { "404 Not found" }
                p { (self.message) }
                p { a href="/" { "Back home" } }
            },
        }
        .render()
    }
}

pub struct UnauthorizedPage<'a> {
    pub message: &'a str,
}

impl Render for UnauthorizedPage<'_> {
    fn render(&self) -> Markup {
        BaseLayout {
            title: "Log in required",
            current_page: Nav::None,
            current_user: None,
            sidebar: None,
            body: html! {
                h1 { "401 Log in required" }
                p { (self.message) }
                p { a href="/login" { "Log in" } }
            },
        }
        .render()
    }
}

pub struct ForbiddenPage<'a> {
    pub message: &'a str,
}

impl Render for ForbiddenPage<'_> {
    fn render(&self) -> Markup {
        BaseLayout {
            title: "Forbidden",
            current_page: Nav::None,
            current_user: None,
            sidebar: None,
            body: html! {
                h1 { "403 Forbidden" }
                p { (self.message) }
                p { a href="/" { "Back home" } }
            },
        }
        .render()
    }
}

pub struct ServerErrorPage;

impl Render for ServerErrorPage {
    fn render(&self) -> Markup {
        BaseLayout {
            title: "Something went wrong",
            current_page: Nav::None,
            current_user: None,
            sidebar: None,
            body: html! {
                h1 { "500 Server error" }
                p role="alert" { "The server hit an error. It has been logged." }
                p { a href="/" { "Back home" } }
            },
        }
        .render()
    }
}

pub struct TooManyRequestsPage<'a> {
    pub message: &'a str,
}

impl Render for TooManyRequestsPage<'_> {
    fn render(&self) -> Markup {
        BaseLayout {
            title: "Too many requests",
            current_page: Nav::None,
            current_user: None,
            sidebar: None,
            body: html! {
                h1 { "429 Too many requests" }
                p { (self.message) }
                p { a href="/" { "Back home" } }
            },
        }
        .render()
    }
}
