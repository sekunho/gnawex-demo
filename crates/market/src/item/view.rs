use std::collections::HashMap;

use html::{BaseLayout, Nav, base_layout};
use maud::{Markup, html};
use model::Item;
use su_axum::field::FieldErrors;

pub fn index(current_user: Option<model::User>, items: &[Item]) -> Markup {
    base_layout(BaseLayout {
        title: "Catalog",
        nav: Nav::Catalog,
        current_user,
        sidebar: None,
        body: html! {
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
    })
}

pub fn show(
    current_user: Option<model::User>,
    item: &Item,
    orders: &model::ItemOrders,
    raw_form: Option<&HashMap<String, Vec<String>>>,
    errors: Option<&FieldErrors>,
) -> Markup {
    let orders_table = |pooled_orders: &[model::PooledOrder]| {
        html! {
            table {
                thead {
                    tr {
                        th { "Price (SB)" }
                        th { "Quantity" }
                    }
                }
                tbody {
                    @for pooled_order in pooled_orders {
                        tr {
                            td { (format!("{:.2}", pooled_order.price)) }
                            td { (pooled_order.quantity) }
                        }
                    }
                }
            }
        }
    };

    base_layout(BaseLayout {
        title: &item.name,
        nav: Nav::Catalog,
        current_user,
        sidebar: None,
        body: html! {
            div.item-header {
                img src=(item.thumbnail) alt=(item.name);
                h1 { (item.name) }
            }
            (html::form::render_field_errors(errors))
            article {
                form.order-form method="post" action="/orders" {
                    input type="hidden" name="item_id" value=(item.item_id.as_i64());
                    input type="hidden" name="batch_price";
                    input type="hidden" name="batch_size";
                    div.grid {
                        label {
                            "Type"
                            select name="type" aria-invalid=[html::form::aria_invalid(errors, &["type"])] {
                                option value="buy" selected[html::form::value(raw_form, "type") == Some("buy")] { "Buy" }
                                option value="sell" selected[html::form::value(raw_form, "type") == Some("sell")] { "Sell" }
                            }
                        }
                        label {
                            "Unit price (SB)"
                            input data-unit-price name="unit_price" type="number" min="0.01" step="0.01" value=[html::form::value(raw_form, "unit_price")] aria-invalid=[html::form::aria_invalid(errors, &["unit_price", "batch_price", "batch_size"])] required;
                        }
                        label {
                            "Total quantity"
                            input name="total_item_quantity" type="number" min="1" value=[html::form::value(raw_form, "total_item_quantity")] aria-invalid=[html::form::aria_invalid(errors, &["total_item_quantity"])] required;
                        }
                        button type="submit" { "Place order" }
                    }
                }
            }
            div.grid {
                section {
                    h2 { "Buy orders" }
                    (orders_table(&orders.buy_orders))
                }
                section {
                    h2 { "Sell orders" }
                    (orders_table(&orders.sell_orders))
                }
            }
        },
    })
}
