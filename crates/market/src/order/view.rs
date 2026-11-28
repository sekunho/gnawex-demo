use html::{BaseLayout, Nav, base_layout};
use maud::{Markup, html};
use model::{Item, MatchedTrade, Order, OrderType};

pub fn show(
    current_user: Option<model::User>,
    order: &Order,
    item: &Item,
    trades: &[MatchedTrade],
) -> Markup {
    let order_type = match order.order_type {
        OrderType::Buy => "Buy",
        OrderType::Sell => "Sell",
    };
    let status = if order.cancelled_at.is_some() {
        "Cancelled"
    } else if order.completed_at.is_some() {
        "Completed"
    } else {
        "Open"
    };
    let unit_price = order.batch_price as f64 / order.batch_size as f64;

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
