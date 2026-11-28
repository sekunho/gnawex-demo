use std::collections::HashMap;

use maud::{Markup, html};
use su_axum::field::{FieldError, FieldErrors};

pub fn value<'a>(raw_form: Option<&'a HashMap<String, Vec<String>>>, key: &str) -> Option<&'a str> {
    raw_form
        .and_then(|form| form.get(key))
        .and_then(|values| values.first())
        .map(String::as_str)
}

pub fn aria_invalid(errors: Option<&FieldErrors>, fields: &[&str]) -> Option<&'static str> {
    errors
        .is_some_and(|errors| errors.0.iter().any(|(field, _)| fields.contains(field)))
        .then_some("true")
}

pub fn render_field_errors(errors: Option<&FieldErrors>) -> Markup {
    let mut messages: Vec<&str> = errors
        .map(|errors| {
            errors
                .0
                .iter()
                .map(|(_, error)| match error {
                    FieldError::Missing => "Fill in all required fields",
                    FieldError::Invalid(message) => message,
                })
                .collect()
        })
        .unwrap_or_default();
    messages.dedup();

    html! {
        @if !messages.is_empty() {
            div role="alert" {
                @for message in messages {
                    p { (message) }
                }
            }
        }
    }
}
