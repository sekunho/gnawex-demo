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
            StatusCode::NOT_FOUND => html::render(html::status::NotFoundPage {
                message: &err.message,
            }),
            StatusCode::UNAUTHORIZED => html::render(html::status::UnauthorizedPage {
                message: &err.message,
            }),
            StatusCode::FORBIDDEN => html::render(html::status::ForbiddenPage {
                message: &err.message,
            }),
            StatusCode::TOO_MANY_REQUESTS => html::render(html::status::TooManyRequestsPage {
                message: &err.message,
            }),
            _ => html::render(html::status::ServerErrorPage),
        };

        return (err.status, page).into_response();
    }

    let Some(failure) = res.extensions_mut().remove::<AuthFailure>() else {
        return res;
    };

    let page = match failure {
        AuthFailure::NoSession | AuthFailure::InvalidSession => {
            html::render(html::status::UnauthorizedPage {
                message: "Log in to see this page",
            })
        }
        AuthFailure::NoPermission => html::render(html::status::ForbiddenPage {
            message: "You do not have access to this page",
        }),
        _ => html::render(html::status::ServerErrorPage),
    };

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
