use html::{BaseLayout, Nav};
use maud::{Markup, Render, html};

pub struct LoginPage<'a> {
    pub error: Option<&'a str>,
    pub errors: Option<&'a su_axum::field::FieldErrors>,
}

impl Render for LoginPage<'_> {
    fn render(&self) -> Markup {
        BaseLayout {
            title: "Log in",
            current_page: Nav::None,
            current_user: None,
            sidebar: None,
            body: html! {
                h1 { "Log in" }
                form method="post" action="/login" {
                    @if let Some(error) = self.error {
                        p role="alert" { (error) }
                    }
                    (html::form::render_field_errors(self.errors))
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
        }
        .render()
    }
}

pub struct SignupPage<'a> {
    pub error: Option<&'a str>,
    pub errors: Option<&'a su_axum::field::FieldErrors>,
}

impl Render for SignupPage<'_> {
    fn render(&self) -> Markup {
        BaseLayout {
            title: "Sign up",
            current_page: Nav::None,
            current_user: None,
            sidebar: None,
            body: html! {
                h1 { "Sign up" }
                form method="post" action="/signup" {
                    @if let Some(error) = self.error {
                        p role="alert" { (error) }
                    }
                    (html::form::render_field_errors(self.errors))
                    div {
                        label for="username" { "Username" }
                        input #username name="username" type="text" autocomplete="username" minlength=(model::Username::MIN) maxlength=(model::Username::MAX) pattern="[A-Za-z0-9_\\-]+" required;
                    }
                    div {
                        label for="hunter_snuid" { "Hunter SNUID" }
                        input #hunter_snuid name="hunter_snuid" type="text" autocomplete="hunter_snuid" maxlength=(model::HunterSnuid::MAX) pattern="[A-Za-z0-9_\\-]+" required;
                    }
                    div {
                        label for="password" { "Password" }
                        input #password name="password" type="password" autocomplete="new-password" required;
                    }
                    button type="submit" { "Create account" }
                }
                p { "Already have an account? " a href="/login" { "Log in" } }
            },
        }
        .render()
    }
}
