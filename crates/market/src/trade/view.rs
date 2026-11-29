use html::{BaseLayout, Nav};
use maud::{Markup, Render, html};
use model::{MatchedTrade, OrderType};

pub(crate) fn counterparty(trade: &MatchedTrade) -> Markup {
    html! {
        a href={ "https://www.mousehuntgame.com/profile.php?snuid=" (trade.counterparty_hunter_snuid) }
            target="_blank" rel="noopener noreferrer" {
            (trade.counterparty_username)
        }
    }
}

pub(crate) fn status(trade: &MatchedTrade) -> &'static str {
    match (
        trade.trade.buyer_received_at,
        trade.trade.seller_received_at,
    ) {
        (Some(_), Some(_)) => "Settled",
        _ if trade.disputed => "Disputed",
        (Some(_), None) => "Waiting on seller",
        (None, Some(_)) => "Waiting on buyer",
        (None, None) => "Waiting on both",
    }
}

pub struct TradeIndexPage<'a> {
    pub current_user: Option<&'a model::User>,
    pub trades: &'a [MatchedTrade],
}

impl Render for TradeIndexPage<'_> {
    fn render(&self) -> Markup {
        BaseLayout {
            title: "My trades",
            current_page: Nav::Trades,
            current_user: self.current_user,
            sidebar: None,
            body: html! {
                h1 { "My trades" }
                table {
                    thead {
                        tr {
                            th { "Trade" }
                            th { "Item" }
                            th { "Side" }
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
                            @let confirmed = match trade.order_type {
                                OrderType::Buy => trade.trade.buyer_received_at.is_some(),
                                OrderType::Sell => trade.trade.seller_received_at.is_some(),
                            };
                            tr {
                                td { a href={ "/orders/" (trade.order_id.as_i64()) } { (trade.trade.trade_id.as_i64()) } }
                                td { a href={ "/items/" (trade.item_id.as_i64()) } { (trade.item_name) } }
                                td {
                                    @match trade.order_type {
                                        OrderType::Buy => "Buy",
                                        OrderType::Sell => "Sell",
                                    }
                                }
                                td { (counterparty(trade)) }
                                td { (trade.trade.item_quantity) }
                                td { (trade.trade.total_price) }
                                td { (status(trade)) }
                                td {
                                    @if confirmed {
                                        "Confirmed"
                                    } @else {
                                        form method="post" action={ "/trades/" (trade.trade.trade_id.as_i64()) "/confirm" } {
                                            button type="submit" { "I received it" }
                                        }
                                    }
                                }
                                td {
                                    @let settled = trade.trade.buyer_received_at.is_some() && trade.trade.seller_received_at.is_some();
                                    @if !settled && !trade.disputed {
                                        form method="post" action={ "/trades/" (trade.trade.trade_id.as_i64()) "/report" } {
                                            button.secondary.outline type="submit" { "Report a problem" }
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
