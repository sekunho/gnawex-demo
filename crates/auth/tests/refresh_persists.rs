mod common;

use std::{
    marker::PhantomData,
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use auth::SqliteBackend;
use axum::{Router, http::StatusCode, routing};
use deadpool_sqlite::rusqlite;
use su_auth::middleware::{SessionManagerLayer, SessionRefreshLayer};

use common::{
    Fixture, SESSION_COOKIE, cookie_value, database, get, login, post, session_cookie, whoami,
};

const REFRESH_WINDOW: Duration = Duration::from_secs(60 * 60 * 24 * 7);

fn fixture() -> Fixture {
    let (path, backend) = database("refresh-persists");

    let app = Router::new()
        .route("/login", routing::post(login))
        .route("/whoami", routing::get(whoami))
        .layer(SessionRefreshLayer::<SqliteBackend> {
            session_name: SESSION_COOKIE,
            phantom: PhantomData,
            refresh_after: None,
        })
        .layer(SessionManagerLayer {
            backend,
            session_name: SESSION_COOKIE,
            max_session_duration: REFRESH_WINDOW,
            max_session_lifetime: auth::MAX_SESSION_LIFETIME,
            refresh_buffer: None,
        });

    Fixture { app, path }
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

fn stored_expires_at(path: &Path) -> i64 {
    rusqlite::Connection::open(path)
        .unwrap()
        .query_row("SELECT expires_at FROM session", [], |row| row.get(0))
        .unwrap()
}

#[tokio::test]
async fn a_request_persists_the_extended_expiry() {
    let f = fixture();

    let res = post(&f.app, "/login", None).await;
    assert_eq!(res.status(), StatusCode::OK);
    let token = cookie_value(&session_cookie(&res)).to_string();

    let at_login = stored_expires_at(&f.path);
    let window = REFRESH_WINDOW.as_secs() as i64;
    assert!(
        at_login - now() > window,
        "login should stamp the backend's own TTL, got {at_login}"
    );

    let (_, body) = get(&f.app, "/whoami", Some(&token)).await;
    assert_eq!(body, "signed-in");

    let after = stored_expires_at(&f.path);
    assert_ne!(
        after, at_login,
        "the refresh wrote nothing: the row still holds the value login stamped"
    );

    let expected = now() + window;
    assert!(
        (after - expected).abs() <= 5,
        "expected the row at ~{expected} (now + the refresh window), found {after}"
    );
}
