mod error;
pub mod form;
pub mod status;

use axum::response::Html;
use maud::{DOCTYPE, Markup, Render, html};

pub use error::{PageError, fallback};

include!(concat!(env!("OUT_DIR"), "/assets.rs"));

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    None,
    Catalog,
    Orders,
    Trades,
}

pub fn render(page: impl Render) -> Html<String> {
    Html(page.render().into_string())
}

fn nav_item(current_page: Nav, link: Nav, href: &str, label: &str) -> Markup {
    html! {
        li {
            a href=(href) aria-current=[(current_page == link).then_some("page")] { (label) }
        }
    }
}

pub struct BaseLayout<'t> {
    pub title: &'t str,
    pub current_page: Nav,
    pub current_user: Option<&'t model::User>,
    pub sidebar: Option<Markup>,
    pub body: Markup,
}

impl Render for BaseLayout<'_> {
    fn render(&self) -> Markup {
        html! {
            (DOCTYPE)
            html lang="en" {
                head {
                    meta charset="utf-8";
                    meta name="viewport" content="width=device-width, initial-scale=1.0";
                    meta name="color-scheme" content="light dark";
                    title { "GNAWEX | " (self.title) }
                    link rel="icon" type="image/svg+xml" href="/assets/images/gnawex-logo.svg";
                    link rel="stylesheet" href=(static_asset!("app.css"));
                }
                body {
                    header.container {
                        nav {
                            ul {
                                li { a.brand href="/" { img src="/assets/images/gnawex-logo.svg" alt="GNAWEX" width="40" height="40"; } }
                            }
                            ul {
                                (nav_item(self.current_page, Nav::Catalog, "/", "Catalog"))
                                @match self.current_user {
                                    Some(user) => {
                                        (nav_item(self.current_page, Nav::Orders, "/orders", "Orders"))
                                        (nav_item(self.current_page, Nav::Trades, "/trades", "Trades"))
                                        li { (user.username) }
                                        li { form method="post" action="/logout" { button type="submit" { "Logout" } } }
                                    }
                                    None => {
                                        li { a href="/login" { "Login" } }
                                        li { a href="/signup" { "Signup" } }
                                    }
                                }
                            }
                        }
                    }
                    main.container {
                        @match &self.sidebar {
                            Some(sidebar) => {
                                div.grid {
                                    div { (self.body) }
                                    aside { (sidebar) }
                                }
                            }
                            None => {
                                (self.body)
                            }
                        }
                    }
                    script src=(static_asset!("app.js")) defer {}
                }
            }
        }
    }
}
