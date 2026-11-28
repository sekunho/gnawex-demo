mod common;

use std::{marker::PhantomData, path::Path, time::Duration};

use auth::SqliteBackend;
use axum::{Router, http::StatusCode, routing};
use deadpool_sqlite::rusqlite;
use su_auth::{
    auth::{AuthHandle, LogoutFilter},
    middleware::{SessionManagerLayer, SessionRefreshLayer},
};

use common::{
    Fixture, SESSION_COOKIE, cookie_value, database, get, login, post, send, session_cookie, whoami,
};

fn fixture(name: &str) -> Fixture {
    let (path, backend) = database(name);

    let app = Router::new()
        .route("/login", routing::post(login))
        .route("/logout", routing::post(logout))
        .route("/logout-all", routing::post(logout_all))
        .route("/whoami", routing::get(whoami))
        .layer(SessionRefreshLayer::<SqliteBackend> {
            session_name: SESSION_COOKIE,
            phantom: PhantomData,
            refresh_after: Some(Duration::from_secs(60 * 60)),
        })
        .layer(SessionManagerLayer {
            backend,
            session_name: SESSION_COOKIE,
            max_session_duration: auth::SESSION_TTL,
            max_session_lifetime: auth::MAX_SESSION_LIFETIME,
            refresh_buffer: None,
        });

    Fixture { app, path }
}

async fn logout(auth: AuthHandle<SqliteBackend>) -> StatusCode {
    match auth.logout(LogoutFilter::CurrentSession).await {
        Ok(()) => StatusCode::OK,
        Err(_) => StatusCode::BAD_REQUEST,
    }
}

async fn logout_all(auth: AuthHandle<SqliteBackend>) -> StatusCode {
    match auth.logout(LogoutFilter::AllSessions).await {
        Ok(()) => StatusCode::OK,
        Err(err) => {
            eprintln!("logout_all failed: {err}");
            StatusCode::BAD_REQUEST
        }
    }
}

fn session_count(path: &Path) -> i64 {
    rusqlite::Connection::open(path)
        .unwrap()
        .query_row("SELECT count(*) FROM session", [], |row| row.get(0))
        .unwrap()
}

#[tokio::test]
async fn anonymous_request_has_no_user() {
    let f = fixture("anon");
    let (status, body) = get(&f.app, "/whoami", None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "anonymous");
}

#[tokio::test]
async fn login_sets_a_session_cookie() {
    let f = fixture("login");
    let res = post(&f.app, "/login", None).await;

    assert_eq!(res.status(), StatusCode::OK);

    let cookie = session_cookie(&res);
    assert!(!cookie_value(&cookie).is_empty(), "cookie was {cookie}");
    assert!(cookie.contains("HttpOnly"));
    assert!(cookie.contains("SameSite=Lax"));
}

#[tokio::test]
async fn the_cookie_login_issues_authenticates_the_next_request() {
    let f = fixture("roundtrip");
    let res = post(&f.app, "/login", None).await;
    let cookie = session_cookie(&res);
    let token = cookie_value(&cookie).to_string();

    let (status, body) = get(&f.app, "/whoami", Some(&token)).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "signed-in");
}

#[tokio::test]
async fn refresh_does_not_replace_the_cookie_with_an_empty_one() {
    let f = fixture("refresh");
    let res = post(&f.app, "/login", None).await;
    let token = cookie_value(&session_cookie(&res)).to_string();

    let res = send(&f.app, "GET", "/whoami", Some(&token)).await;

    let reissued = cookie_value(&session_cookie(&res)).to_string();

    assert_eq!(
        reissued, token,
        "refresh reissued a different token, so the browser loses its session"
    );
}

#[tokio::test]
async fn logout_invalidates_the_cookie() {
    let f = fixture("logout");
    let res = post(&f.app, "/login", None).await;
    let token = cookie_value(&session_cookie(&res)).to_string();

    let res = post(&f.app, "/logout", Some(&token)).await;
    assert_eq!(res.status(), StatusCode::OK);

    let cookie = session_cookie(&res);
    assert!(
        cookie.contains("Max-Age=0") || cookie.contains("Expires="),
        "cookie was {cookie}"
    );

    let (_, body) = get(&f.app, "/whoami", Some(&token)).await;
    assert_eq!(body, "anonymous");
}

#[tokio::test]
async fn logout_all_drops_every_session_for_the_user() {
    let f = fixture("logout-all");

    let first = post(&f.app, "/login", None).await;
    let token = cookie_value(&session_cookie(&first)).to_string();
    post(&f.app, "/login", None).await;
    post(&f.app, "/login", None).await;

    assert_eq!(session_count(&f.path), 3);

    let res = post(&f.app, "/logout-all", Some(&token)).await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(session_count(&f.path), 0);

    let (_, body) = get(&f.app, "/whoami", Some(&token)).await;
    assert_eq!(body, "anonymous");
}
