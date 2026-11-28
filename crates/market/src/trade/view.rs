use maud::{Markup, html};
use model::MatchedTrade;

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
        (Some(_), None) => "Waiting on seller",
        (None, Some(_)) => "Waiting on buyer",
        (None, None) => "Waiting on both",
    }
}
