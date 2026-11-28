use html::{Nav, base_layout};
use maud::{Markup, html};
use model::Item;

pub fn index(items: &[Item]) -> Markup {
    base_layout(
        "Table",
        Nav::Catalog,
        None,
        html! {
            h1 { "Catalog" }
            table {
                thead {
                    tr {
                        th { "ID" }
                        th { "Name" }
                        th { "Category" }
                    }
                }
                tbody {
                    @for item in items {
                        tr {
                            td { (item.item_id.as_i64()) }
                            td { a href={"/items/" (item.item_id.as_i64())} { (item.name) } }
                            td { (item.classification) }
                        }
                    }
                }
            }
        },
    )
}
