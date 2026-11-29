use std::collections::HashMap;

use html::{BaseLayout, Nav};
use maud::{Markup, Render, html};
use model::Item;
use su_axum::field::FieldErrors;

pub struct CatalogPage<'a> {
    pub current_user: Option<&'a model::User>,
    pub items: &'a [Item],
}

impl Render for CatalogPage<'_> {
    fn render(&self) -> Markup {
        BaseLayout {
            title: "Catalog",
            current_page: Nav::Catalog,
            current_user: self.current_user,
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
                        @for item in self.items {
                            tr {
                                td { (item.item_id.as_i64()) }
                                td { a href={"/items/" (item.item_id.as_i64())} { (item.name) } }
                                td { (item.classification) }
                            }
                        }
                    }
                }
            },
        }
        .render()
    }
}

pub struct ViewItemPage<'a> {
    pub current_user: Option<&'a model::User>,
    pub item: &'a Item,
    pub orders: &'a model::ItemOrders,
    pub raw_form: Option<&'a HashMap<String, Vec<String>>>,
    pub errors: Option<&'a FieldErrors>,
}

impl Render for ViewItemPage<'_> {
    fn render(&self) -> Markup {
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

        BaseLayout {
            title: &self.item.name,
            current_page: Nav::Catalog,
            current_user: self.current_user,
            sidebar: None,
            body: html! {
                div.item-header {
                    img src=(self.item.thumbnail) alt=(self.item.name);
                    h1 { (self.item.name) }
                }
                (html::form::render_field_errors(self.errors))
                article {
                    form.order-form method="post" action="/orders" {
                        input type="hidden" name="item_id" value=(self.item.item_id.as_i64());
                        input type="hidden" name="batch_price";
                        input type="hidden" name="batch_size";
                        div.grid {
                            label {
                                "Type"
                                select name="type" aria-invalid=[html::form::aria_invalid(self.errors, &["type"])] {
                                    option value="buy" selected[html::form::value(self.raw_form, "type") == Some("buy")] { "Buy" }
                                    option value="sell" selected[html::form::value(self.raw_form, "type") == Some("sell")] { "Sell" }
                                }
                            }
                            label {
                                "Unit price (SB)"
                                input data-unit-price name="unit_price" type="number" min="0.01" step="0.01" value=[html::form::value(self.raw_form, "unit_price")] aria-invalid=[html::form::aria_invalid(self.errors, &["unit_price", "batch_price", "batch_size"])] required;
                            }
                            label {
                                "Total quantity"
                                input name="total_item_quantity" type="number" min="1" value=[html::form::value(self.raw_form, "total_item_quantity")] aria-invalid=[html::form::aria_invalid(self.errors, &["total_item_quantity"])] required;
                            }
                            button type="submit" { "Place order" }
                        }
                    }
                }
                div.grid {
                    section {
                        h2 { "Buy orders" }
                        (orders_table(&self.orders.buy_orders))
                    }
                    section {
                        h2 { "Sell orders" }
                        (orders_table(&self.orders.sell_orders))
                    }
                }
            },
        }
        .render()
    }
}
