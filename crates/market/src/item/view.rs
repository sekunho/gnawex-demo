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

pub fn show(item: &Item, orders: &model::ItemOrders) -> Markup {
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

    base_layout(
        &item.name,
        Nav::Catalog,
        None,
        html! {
            div.item-header {
                img src=(item.thumbnail) alt=(item.name);
                h1 { (item.name) }
            }
            article {
                form.order-form method="post" action="/orders" {
                    input type="hidden" name="item_id" value=(item.item_id.as_i64());
                    input type="hidden" name="batch_price";
                    input type="hidden" name="batch_size";
                    div.grid {
                        label {
                            "Type"
                            select name="type" {
                                option value="buy" { "Buy" }
                                option value="sell" { "Sell" }
                            }
                        }
                        label {
                            "Unit price (SB)"
                            input data-unit-price type="number" min="0.01" step="0.01" required;
                        }
                        label {
                            "Total quantity"
                            input name="total_item_quantity" type="number" min="1" required;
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
    )
}
