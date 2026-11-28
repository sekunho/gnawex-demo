pub(crate) const LIST_OPEN_ORDERS_QUERY: &str = include_str!("sql/list_open_orders.sql");
pub(crate) const INSERT_ORDER_QUERY: &str = include_str!("sql/insert_order.sql");
pub(crate) const SELECT_MATCHING_OPPOSITES_QUERY: &str =
    include_str!("sql/select_matching_opposites.sql");
pub(crate) const UPDATE_ORDER_QUERY: &str = include_str!("sql/update_order.sql");
pub(crate) const GET_ORDER_QUERY: &str = include_str!("sql/get_order.sql");
pub(crate) const CANCEL_ORDER_QUERY: &str = include_str!("sql/cancel_order.sql");
pub(crate) const LIST_ORDERS_BY_USER_QUERY: &str = include_str!("sql/list_orders_by_user.sql");
