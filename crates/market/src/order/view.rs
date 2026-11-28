use html::{BaseLayout, Nav, base_layout};
use maud::{Markup, html};
use model::{Item, ListedOrder, MatchedTrade, Order, OrderType};

fn order_type(order: &Order) -> &'static str {
    match order.order_type {
        OrderType::Buy => "Buy",
        OrderType::Sell => "Sell",
    }
}

fn status(order: &Order) -> &'static str {
    if order.cancelled_at.is_some() {
        "Cancelled"
    } else if order.completed_at.is_some() {
        "Completed"
    } else {
        "Open"
    }
}

fn unit_price(order: &Order) -> f64 {
    order.batch_price as f64 / order.batch_size as f64
}

pub fn show(
    current_user: Option<model::User>,
    order: &Order,
    item: &Item,
    trades: &[MatchedTrade],
) -> Markup {
    let order_type = order_type(order);
    let status = status(order);
    let unit_price = unit_price(order);

    base_layout(BaseLayout {
        title: &format!("Order {}", order.order_id.as_i64()),
        nav: Nav::None,
        current_user,
        sidebar: None,
        body: html! {
            h1 { "Order #" (order.order_id.as_i64()) }
            table {
                tbody {
                    tr { th { "Item" } td { a href={"/items/" (item.item_id.as_i64())} { (item.name) } } }
                    tr { th { "Type" } td { (order_type) } }
                    tr { th { "Status" } td { (status) } }
                    tr { th { "Unit price (SB)" } td { (format!("{unit_price:.2}")) } }
                    tr { th { "Total quantity" } td { (order.total_item_quantity) } }
                    tr { th { "Remaining" } td { (order.remaining_item_quantity) } }
                }
            }
            h2 { "Trades" }
            table {
                thead {
                    tr {
                        th { "Trade" }
                        th { "With" }
                        th { "Quantity" }
                        th { "Total (SB)" }
                        th { "Status" }
                    }
                }
                tbody {
                    @for trade in trades {
                        tr {
                            td { (trade.trade.trade_id.as_i64()) }
                            td { (crate::trade::view::counterparty(trade)) }
                            td { (trade.trade.item_quantity) }
                            td { (trade.trade.total_price) }
                            td { (crate::trade::view::status(trade)) }
                        }
                    }
                }
            }
        },
    })
}

pub fn index(current_user: Option<model::User>, orders: &[ListedOrder]) -> Markup {
    base_layout(BaseLayout {
        title: "My orders",
        nav: Nav::Orders,
        current_user,
        sidebar: None,
        body: html! {
            h1 { "My orders" }
            table {
                thead {
                    tr {
                        th { "Order" }
                        th { "Item" }
                        th { "Type" }
                        th { "Unit price (SB)" }
                        th { "Total quantity" }
                        th { "Remaining" }
                        th { "Status" }
                        th {}
                    }
                }
                tbody {
                    @for listed in orders {
                        @let order = &listed.order;
                        tr {
                            td { a href={ "/orders/" (order.order_id.as_i64()) } { "#" (order.order_id.as_i64()) } }
                            td { a href={ "/items/" (order.item_id.as_i64()) } { (listed.item_name) } }
                            td { (order_type(order)) }
                            td { (format!("{:.2}", unit_price(order))) }
                            td { (order.total_item_quantity) }
                            td { (order.remaining_item_quantity) }
                            td { (status(order)) }
                            td {
                                @if status(order) == "Open" {
                                    form method="post" action={ "/orders/" (order.order_id.as_i64()) "/cancel" } {
                                        button.secondary.outline type="submit" { "Cancel" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    })
}
