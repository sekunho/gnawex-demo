use axum::http::StatusCode;
use maud::{Markup, Render, html};

use crate::{BaseLayout, Nav};

pub struct ErrorPage<'a> {
    pub status: StatusCode,
    pub message: &'a str,
}

impl Render for ErrorPage<'_> {
    fn render(&self) -> Markup {
        let (title, heading, message) = match self.status {
            StatusCode::BAD_REQUEST => ("Bad request", "400 Bad request", Some(self.message)),
            StatusCode::METHOD_NOT_ALLOWED => (
                "Method not allowed",
                "405 Method not allowed",
                Some(self.message),
            ),
            StatusCode::REQUEST_TIMEOUT => {
                ("Request timeout", "408 Request timeout", Some(self.message))
            }
            StatusCode::NOT_FOUND => ("Not found", "404 Not found", Some(self.message)),
            StatusCode::UNAUTHORIZED => {
                ("Log in required", "401 Log in required", Some(self.message))
            }
            StatusCode::FORBIDDEN => ("Forbidden", "403 Forbidden", Some(self.message)),
            StatusCode::TOO_MANY_REQUESTS => (
                "Too many requests",
                "429 Too many requests",
                Some(self.message),
            ),
            _ => ("Something went wrong", "500 Server error", None),
        };

        BaseLayout {
            title,
            current_page: Nav::None,
            current_user: None,
            sidebar: None,
            body: html! {
                h1 { (heading) }
                @match message {
                    Some(message) => p { (message) },
                    None => p role="alert" { "The server hit an error. It has been logged." },
                }
                @if self.status == StatusCode::UNAUTHORIZED {
                    p { a href="/login" { "Log in" } }
                } @else {
                    p { a href="/" { "Back home" } }
                }
            },
        }
        .render()
    }
}
