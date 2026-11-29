use axum::{
    extract::Request,
    http::{StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use maud::Render;
use su_auth::error::AuthFailure;

pub async fn render(req: Request, next: Next) -> Response {
    let mut res = next.run(req).await;

    if let Some(err) = res.extensions_mut().remove::<html::PageError>() {
        let page = html::status::ErrorPage {
            status: err.status,
            message: &err.message,
        }
        .render();

        return (err.status, page).into_response();
    }

    let Some(failure) = res.extensions_mut().remove::<AuthFailure>() else {
        return res;
    };

    let (status, message) = match failure {
        AuthFailure::NoSession | AuthFailure::InvalidSession => {
            (StatusCode::UNAUTHORIZED, "Log in to see this page")
        }
        AuthFailure::NoPermission => (StatusCode::FORBIDDEN, "You do not have access to this page"),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, ""),
    };
    let page = html::status::ErrorPage { status, message }.render();

    let cookies: Vec<_> = res
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .cloned()
        .collect();
    let mut page = (res.status(), page).into_response();
    for cookie in cookies {
        page.headers_mut().append(header::SET_COOKIE, cookie);
    }
    page
}
