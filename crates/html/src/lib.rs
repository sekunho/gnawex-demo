mod error;
pub mod status;

use axum::response::Html;
use maud::{DOCTYPE, Markup, html};

pub use error::{PageError, fallback};

include!(concat!(env!("OUT_DIR"), "/assets.rs"));

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    None,
    Item1,
    Item2,
    Table,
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

pub fn base_layout(title: &str, nav: Nav, sidebar: Option<Markup>, body: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1.0";
                meta name="color-scheme" content="light dark";
                title { "Brand | " (title) }
                link rel="stylesheet" href=(static_asset!("app.css"));
            }
            body {
                header.container {
                    nav {
                        ul {
                            li { strong { "Brand" } }
                        }
                        ul {
                            (nav_item(nav, Nav::Table, "/table", "Table"))
                            (nav_item(nav, Nav::Item1, "/", "Item 1"))
                            (nav_item(nav, Nav::Item2, "/about", "Item 2"))
                        }
                    }
                }
                main.container {
                    @match sidebar {
                        Some(sidebar) => {
                            div.grid {
                                div { (body) }
                                aside { (sidebar) }
                            }
                        }
                        None => {
                            (body)
                        }
                    }
                }
                script src=(static_asset!("app.js")) defer {}
            }
        }
    }
}
