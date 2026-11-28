use axum::{
    extract::Request,
    http::{StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use su_auth::error::AuthFailure;

pub async fn render(req: Request, next: Next) -> Response {
    let mut res = next.run(req).await;

    if let Some(err) = res.extensions_mut().remove::<html::PageError>() {
        let page = match err.status {
            StatusCode::NOT_FOUND => html::status::not_found(&err.message),
            StatusCode::UNAUTHORIZED => html::status::unauthorized(&err.message),
            StatusCode::FORBIDDEN => html::status::forbidden(&err.message),
            StatusCode::TOO_MANY_REQUESTS => html::status::too_many_requests(&err.message),
            _ => html::status::server_error(),
        };

        return (err.status, html::render(page)).into_response();
    }

    let Some(failure) = res.extensions_mut().remove::<AuthFailure>() else {
        return res;
    };

    let page = match failure {
        AuthFailure::NoSession | AuthFailure::InvalidSession => {
            html::status::unauthorized("Log in to see this page")
        }
        AuthFailure::NoPermission => html::status::forbidden("You do not have access to this page"),
        _ => html::status::server_error(),
    };

    let cookies: Vec<_> = res
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .cloned()
        .collect();
    let mut page = (res.status(), html::render(page)).into_response();
    for cookie in cookies {
        page.headers_mut().append(header::SET_COOKIE, cookie);
    }
    page
}
