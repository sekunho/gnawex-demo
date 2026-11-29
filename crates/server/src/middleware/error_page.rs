use axum::{
    body::Body,
    extract::Request,
    http::{HeaderValue, StatusCode, header},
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
        return render_bare_error(res);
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

fn render_bare_error(res: Response) -> Response {
    let status = res.status();
    let is_html = res
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|value| value.as_bytes().starts_with(b"text/html"));

    if !(status.is_client_error() || status.is_server_error()) || is_html {
        return res;
    }

    let message = match status {
        StatusCode::BAD_REQUEST => "That address or form is not valid",
        StatusCode::METHOD_NOT_ALLOWED => "That page does not accept this kind of request",
        StatusCode::REQUEST_TIMEOUT => "That took too long. Try again.",
        StatusCode::NOT_FOUND => "That page does not exist",
        _ => "",
    };
    let page = html::status::ErrorPage { status, message }.render();

    let (mut parts, _) = res.into_parts();
    parts.headers.remove(header::CONTENT_LENGTH);
    parts.headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/html; charset=utf-8"),
    );
    Response::from_parts(parts, Body::from(page.into_string()))
}
