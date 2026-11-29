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
        let page = match err.status {
            StatusCode::NOT_FOUND => html::status::NotFoundPage {
                message: &err.message,
            }
            .render(),
            StatusCode::UNAUTHORIZED => html::status::UnauthorizedPage {
                message: &err.message,
            }
            .render(),
            StatusCode::FORBIDDEN => html::status::ForbiddenPage {
                message: &err.message,
            }
            .render(),
            StatusCode::TOO_MANY_REQUESTS => html::status::TooManyRequestsPage {
                message: &err.message,
            }
            .render(),
            _ => html::status::ServerErrorPage.render(),
        };

        return (err.status, page).into_response();
    }

    let Some(failure) = res.extensions_mut().remove::<AuthFailure>() else {
        return res;
    };

    let page = match failure {
        AuthFailure::NoSession | AuthFailure::InvalidSession => html::status::UnauthorizedPage {
            message: "Log in to see this page",
        }
        .render(),
        AuthFailure::NoPermission => html::status::ForbiddenPage {
            message: "You do not have access to this page",
        }
        .render(),
        _ => html::status::ServerErrorPage.render(),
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
