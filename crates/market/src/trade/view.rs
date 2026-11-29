use html::{BaseLayout, Nav};
use maud::{Markup, Render, html};
use model::{MatchedTrade, OrderType};

use crate::route::{OrderViewPath, TradeActionRedirectTo};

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

pub(crate) fn confirm_button(trade: &MatchedTrade, redirect_to: &TradeActionRedirectTo) -> Markup {
    let confirmed = match trade.order_type {
        OrderType::Buy => trade.trade.buyer_received_at.is_some(),
        OrderType::Sell => trade.trade.seller_received_at.is_some(),
    };

    html! {
        @if confirmed {
            "Confirmed"
        } @else {
            form method="post" action={ "/trades/" (trade.trade.trade_id) "/confirm?" (redirect_to.query()) } {
                button type="submit" { "I received it" }
            }
        }
    }
}

pub(crate) fn report_button(trade: &MatchedTrade, redirect_to: &TradeActionRedirectTo) -> Markup {
    let settled =
        trade.trade.buyer_received_at.is_some() && trade.trade.seller_received_at.is_some();

    html! {
        @if !settled && !trade.disputed {
            form method="post" action={ "/trades/" (trade.trade.trade_id) "/report?" (redirect_to.query()) } {
                button.secondary.outline type="submit" { "Report a problem" }
            }
        }
    }
}

pub(crate) fn no_trades() -> Markup {
    html! {
        div.empty-state {
            p { "No trades yet." }
        }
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
                @if self.trades.is_empty() {
                    (no_trades())
                } @else {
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
                                tr {
                                    td { a href=(OrderViewPath(trade.order_id)) { (trade.trade.trade_id) } }
                                    td { a href={ "/items/" (trade.item_id) } { (trade.item_name) } }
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
                                    td { (confirm_button(trade, &TradeActionRedirectTo::ListTrades)) }
                                    td { (report_button(trade, &TradeActionRedirectTo::ListTrades)) }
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
