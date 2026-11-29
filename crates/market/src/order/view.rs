use html::{BaseLayout, Nav};
use maud::{Markup, Render, html};
use model::{Item, ListedOrder, MatchedTrade, Order, OrderType};

use crate::route::{OrderViewPath, TradeActionRedirectTo};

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

pub struct ViewOrderPage<'a> {
    pub current_user: Option<&'a model::User>,
    pub order: &'a Order,
    pub item: &'a Item,
    pub trades: &'a [MatchedTrade],
}

impl Render for ViewOrderPage<'_> {
    fn render(&self) -> Markup {
        let order_type = order_type(self.order);
        let redirect_to = TradeActionRedirectTo::ViewOrder(self.order.order_id);
        let status = status(self.order);
        let unit_price = unit_price(self.order);

        BaseLayout {
            title: &format!("Order {}", self.order.order_id),
            current_page: Nav::None,
            current_user: self.current_user,
            sidebar: None,
            body: html! {
                h1 { "Order #" (self.order.order_id) }
                table {
                    tbody {
                        tr { th { "Item" } td { a href={"/items/" (self.item.item_id)} { (self.item.name) } } }
                        tr { th { "Type" } td { (order_type) } }
                        tr { th { "Status" } td { (status) } }
                        tr { th { "Unit price (SB)" } td { (format!("{unit_price:.2}")) } }
                        tr { th { "Total quantity" } td { (self.order.total_item_quantity) } }
                        tr { th { "Remaining" } td { (self.order.remaining_item_quantity) } }
                    }
                }
                @if status == "Open" {
                    form method="post" action={ "/orders/" (self.order.order_id) "/cancel" } {
                        button.secondary.outline type="submit" { "Cancel order" }
                    }
                }
                h2 { "Trades" }
                @if self.trades.is_empty() {
                    (crate::trade::view::no_trades())
                } @else {
                    table {
                        thead {
                            tr {
                                th { "Trade" }
                                th { "With" }
                                th { "Quantity" }
                                th { "Total (SB)" }
                                th { "Status" }
                                th {}
                                th {}
                            }
                        }
                        tbody {
                            @for trade in self.trades {
                                tr {
                                    td { (trade.trade.trade_id) }
                                    td { (crate::trade::view::counterparty(trade)) }
                                    td { (trade.trade.item_quantity) }
                                    td { (trade.trade.total_price) }
                                    td { (crate::trade::view::status(trade)) }
                                    td { (crate::trade::view::confirm_button(trade, &redirect_to)) }
                                    td { (crate::trade::view::report_button(trade, &redirect_to)) }
                                }
                            }
                        }
                    }
                }
            },
        }
        .render()
    }
}

pub struct OrderIndexPage<'a> {
    pub current_user: Option<&'a model::User>,
    pub orders: &'a [ListedOrder],
}

impl Render for OrderIndexPage<'_> {
    fn render(&self) -> Markup {
        BaseLayout {
            title: "My orders",
            current_page: Nav::Orders,
            current_user: self.current_user,
            sidebar: None,
            body: html! {
                h1 { "My orders" }
                @if self.orders.is_empty() {
                    div.empty-state {
                        p { "You have no orders yet." }
                        a href="/" role="button" { "View Catalog" }
                    }
                } @else {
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
                            @for listed in self.orders {
                                @let order = &listed.order;
                                tr {
                                    td { a href=(OrderViewPath(order.order_id)) { "#" (order.order_id) } }
                                    td { a href={ "/items/" (order.item_id) } { (listed.item_name) } }
                                    td { (order_type(order)) }
                                    td { (format!("{:.2}", unit_price(order))) }
                                    td { (order.total_item_quantity) }
                                    td { (order.remaining_item_quantity) }
                                    td { (status(order)) }
                                    td {
                                        @if status(order) == "Open" {
                                            form method="post" action={ "/orders/" (order.order_id) "/cancel" } {
                                                button.secondary.outline type="submit" { "Cancel" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
        }
        .render()
    }
}
