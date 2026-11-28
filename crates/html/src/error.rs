use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use database::error::DbError;

#[derive(Debug, Clone)]
pub struct PageError {
    pub status: StatusCode,
    pub message: String,
}

impl PageError {
    pub fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }
}

pub async fn fallback() -> PageError {
    PageError::new(StatusCode::NOT_FOUND, "That page does not exist")
}

impl IntoResponse for PageError {
    fn into_response(self) -> Response {
        let mut res = self.status.into_response();
        res.extensions_mut().insert(self);
        res
    }
}

impl From<DbError> for PageError {
    fn from(_err: DbError) -> Self {
        Self{ status: StatusCode::INTERNAL_SERVER_ERROR, message: "Something wrong happened".to_string() }
    }
}
