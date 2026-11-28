use html::{Nav, base_layout};

use crate::repository::Foo;
use maud::{Markup, html};

pub fn home(rows: &[Foo], error: Option<&str>, name: &str) -> Markup {
    let sidebar = html! {
        br;
        form method="post" action="/greet" {
            fieldset {
                legend { "Greet" }
                @if let Some(error) = error {
                    p role="alert" { (error) }
                }
                div {
                    label for="name" { "Name" }
                    input #name name="name" type="text" value=(name) required;
                }
                button type="submit" { "Submit" }
            }
        }
    };

    let body = html! {
        h1 { "Item 1" }
        p {
            "SQLite says " code { "SELECT 1" } " = "
            @match rows.first() {
                Some(row) => (row.id),
                None => "-",
            }
        }
        table {
            thead {
                tr {
                    th { "ID" }
                    th { "Name" }
                    th { "Status" }
                    th { "Quantity" }
                }
            }
            tbody {
                @for row in rows {
                    tr {
                        td { (row.id) }
                        td { (row.name) }
                        td { (row.status) }
                        td { (row.quantity) }
                    }
                }
            }
        }
    };

    base_layout("Item 1", Nav::Item1, Some(sidebar), body)
}

pub fn greet(name: &str) -> Markup {
    base_layout(
        "Hello",
        Nav::Item1,
        None,
        html! {
            h1 { "Hello, " (name) "!" }
            p { a href="/" { "Back" } }
        },
    )
}

pub fn about() -> Markup {
    base_layout(
        "Item 2",
        Nav::Item2,
        None,
        html! {
            h1 { "Item 2" }
            p { "Placeholder page." }
        },
    )
}

const TABLE_ROWS: &[(i64, &str, &str, i64)] = &[
    (1, "Alpha", "Active", 120),
    (2, "Bravo", "Pending", 45),
    (3, "Charlie", "Archived", 0),
    (4, "Delta", "Active", 300),
    (5, "Echo", "Active", 72),
];

pub fn table() -> Markup {
    base_layout(
        "Table",
        Nav::Table,
        None,
        html! {
            h1 { "Table" }
            table {
                thead {
                    tr {
                        th { "ID" }
                        th { "Name" }
                        th { "Status" }
                        th.right-align { "Numbers" }
                    }
                }
                tbody {
                    @for (id, name, status, number) in TABLE_ROWS {
                        tr {
                            td { (id) }
                            td { (name) }
                            td { (status) }
                            td.right-align { (number) }
                        }
                    }
                }
            }
        },
    )
}
