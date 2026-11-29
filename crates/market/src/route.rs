use std::fmt;

use model::OrderId;
use su_axum::{
    deserialize::DeserializeFormUrlEncoded,
    field::{FieldError, FieldErrors, Fields},
};

pub struct OrderViewPath(pub OrderId);

impl OrderViewPath {
    pub const PATH: &str = "/orders/{order_id}";
}

impl fmt::Display for OrderViewPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "/orders/{}", self.0)
    }
}

pub struct TradeIndexPath;

impl TradeIndexPath {
    pub const PATH: &str = "/trades";
}

impl fmt::Display for TradeIndexPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", Self::PATH)
    }
}

pub enum TradeActionRedirectTo {
    ViewOrder(OrderId),
    ListTrades,
}

impl TradeActionRedirectTo {
    pub fn query(&self) -> String {
        match self {
            Self::ViewOrder(order_id) => format!("redirect_to=view_order&order_id={order_id}"),
            Self::ListTrades => "redirect_to=list_trades".to_string(),
        }
    }
}

impl fmt::Display for TradeActionRedirectTo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ViewOrder(order_id) => OrderViewPath(*order_id).fmt(f),
            Self::ListTrades => TradeIndexPath.fmt(f),
        }
    }
}

impl DeserializeFormUrlEncoded for TradeActionRedirectTo {
    fn deserialize(mut fields: Fields) -> Result<Self, FieldErrors> {
        let Some(redirect_to) = fields.required::<String>("redirect_to", "must be a string") else {
            return Err(fields.into_error());
        };
        let order_id = fields.optional::<OrderId>("order_id", "must be an order id");

        match (redirect_to.as_str(), order_id) {
            ("view_order", Some(order_id)) if fields.is_valid() => Ok(Self::ViewOrder(order_id)),
            ("list_trades", None) if fields.is_valid() => Ok(Self::ListTrades),
            _ => Err(FieldErrors(vec![(
                "redirect_to",
                FieldError::Invalid("must be view_order with an order_id, or list_trades"),
            )])),
        }
    }
}

#[cfg(test)]
mod tests {
    use model::OrderId;

    use super::{OrderViewPath, TradeActionRedirectTo, TradeIndexPath};

    #[test]
    fn order_view_matches_its_pattern() {
        assert_eq!(
            OrderViewPath::PATH.replace("{order_id}", "7"),
            OrderViewPath("7".parse::<OrderId>().unwrap()).to_string()
        );
    }

    #[test]
    fn trade_index_matches_its_pattern() {
        assert_eq!(TradeIndexPath::PATH, TradeIndexPath.to_string());
    }

    #[test]
    fn redirect_renders_its_destination() {
        let order_id = "7".parse::<OrderId>().unwrap();
        assert_eq!(
            TradeActionRedirectTo::ViewOrder(order_id).to_string(),
            "/orders/7"
        );
        assert_eq!(TradeActionRedirectTo::ListTrades.to_string(), "/trades");
    }
}
