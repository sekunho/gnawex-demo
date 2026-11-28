use html::{BaseLayout, Nav, base_layout};
use maud::{Markup, html};

pub fn login(error: Option<&str>) -> Markup {
    base_layout(BaseLayout {
        title: "Log in",
        nav: Nav::None,
        current_user: None,
        sidebar: None,
        body: html! {
            h1 { "Log in" }
            form method="post" action="/login" {
                @if let Some(error) = error {
                    p role="alert" { (error) }
                }
                div {
                    label for="username" { "Username" }
                    input #username name="username" type="text" autocomplete="username" required;
                }
                div {
                    label for="password" { "Password" }
                    input #password name="password" type="password" autocomplete="current-password" required;
                }
                button type="submit" { "Log in" }
            }
            p { "No account? " a href="/signup" { "Sign up" } }
        },
    })
}

pub fn signup(error: Option<&str>) -> Markup {
    base_layout(BaseLayout {
        title: "Sign up",
        nav: Nav::None,
        current_user: None,
        sidebar: None,
        body: html! {
            h1 { "Sign up" }
            form method="post" action="/signup" {
                @if let Some(error) = error {
                    p role="alert" { (error) }
                }
                div {
                    label for="username" { "Username" }
                    input #username name="username" type="text" autocomplete="username" minlength="3" required;
                }
                div {
                    label for="hunter_snuid" { "Hunter SNUID" }
                    input #hunter_snuid name="hunter_snuid" type="text" autocomplete="hunter_snuid" required;
                }
                div {
                    label for="password" { "Password" }
                    input #password name="password" type="password" autocomplete="new-password" required;
                }
                button type="submit" { "Create account" }
            }
            p { "Already have an account? " a href="/login" { "Log in" } }
        },
    })
}
