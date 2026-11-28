pub(crate) const SELECT_USER_BY_USERNAME_QUERY: &str =
    include_str!("sql/select_user_by_username.sql");

pub(crate) const SELECT_USER_SESSION_BY_TOKEN_HASH_QUERY: &str =
    include_str!("sql/select_user_session_by_token_hash.sql");

pub(crate) const INSERT_SESSION_QUERY: &str = include_str!("sql/insert_session.sql");

pub(crate) const DELETE_SESSION_BY_TOKEN_HASH_QUERY: &str =
    include_str!("sql/delete_session_by_token_hash.sql");

pub(crate) const DELETE_SESSIONS_BY_USER_QUERY: &str =
    include_str!("sql/delete_sessions_by_user.sql");

pub(crate) const DELETE_EXPIRED_SESSIONS_QUERY: &str =
    include_str!("sql/delete_expired_sessions.sql");

pub(crate) const UPDATE_SESSION_EXPIRY_QUERY: &str = include_str!("sql/update_session_expiry.sql");
