mod error;
pub mod form;
pub mod status;

use axum::response::Html;
use maud::{DOCTYPE, Markup, html};

pub use error::{PageError, fallback};

include!(concat!(env!("OUT_DIR"), "/assets.rs"));

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    None,
    Catalog,
    Orders,
    Trades,
}

pub fn render(markup: Markup) -> Html<String> {
    Html(markup.into_string())
}

fn nav_item(nav: Nav, link: Nav, href: &str, label: &str) -> Markup {
    html! {
        li {
            a href=(href) aria-current=[(nav == link).then_some("page")] { (label) }
        }
    }
}

pub struct BaseLayout<'t> {
    pub title: &'t str,
    pub nav: Nav,
    pub current_user: Option<model::User>,
    pub sidebar: Option<Markup>,
    pub body: Markup,
}

pub fn base_layout(page: BaseLayout) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1.0";
                meta name="color-scheme" content="light dark";
                title { "GNAWEX | " (page.title) }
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
                            (nav_item(page.nav, Nav::Catalog, "/", "Catalog"))
                            @match page.current_user {
                                Some(user) => {
                                    (nav_item(page.nav, Nav::Orders, "/orders", "Orders"))
                                    (nav_item(page.nav, Nav::Trades, "/trades", "Trades"))
                                    li { (user.username) }
                                    li { a href="/logout" { "Logout" } }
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
                    @match page.sidebar {
                        Some(sidebar) => {
                            div.grid {
                                div { (page.body) }
                                aside { (sidebar) }
                            }
                        }
                        None => {
                            (page.body)
                        }
                    }
                }
                script src=(static_asset!("app.js")) defer {}
            }
        }
    }
}
