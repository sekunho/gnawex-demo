use std::{path::PathBuf, sync::Arc};

use argon2::PasswordHasher as _;
use auth::{Credentials, SqliteBackend};
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
    response::Response,
};
use deadpool_sqlite::rusqlite;
use su_auth::{auth::AuthHandle, user::CurrentUser};
use tower::ServiceExt as _;

pub use auth::SESSION_COOKIE;
pub const USERNAME: &str = "alice";
pub const PASSWORD: &str = "s3cret-pw";

pub struct Fixture {
    pub app: Router,
    pub path: PathBuf,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

pub fn database(name: &str) -> (PathBuf, SqliteBackend) {
    let path = std::env::temp_dir().join(format!("app-auth-{name}.db"));
    let _ = std::fs::remove_file(&path);

    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.execute_batch(include_str!(
        "../../../../sql/migrations/deploy/20261126141900_auth.sql"
    ))
    .unwrap();

    let hash = argon2::Argon2::default()
        .hash_password(PASSWORD.as_bytes())
        .unwrap()
        .to_string();

    conn.execute(
        "INSERT INTO user (user_id, hunter_snuid, username, password_hash) VALUES (?1, '1', ?2, ?3)",
        rusqlite::params![1_i64, USERNAME, hash],
    )
    .unwrap();
    drop(conn);

    let handle = su_sqlite::handle::Handle::builder(path.clone())
        .build()
        .unwrap();

    (path, SqliteBackend::new(Arc::new(handle)))
}

pub async fn login(auth: AuthHandle<SqliteBackend>) -> StatusCode {
    let credentials = Credentials {
        username: model::Username::new(USERNAME.to_string()).unwrap(),
        password: PASSWORD.to_string().into(),
    };

    match auth.login(credentials).await {
        Ok(()) => StatusCode::OK,
        Err(err) => {
            eprintln!("login failed: {err}");
            StatusCode::UNAUTHORIZED
        }
    }
}

pub async fn whoami(user: Option<CurrentUser<SqliteBackend>>) -> &'static str {
    match user {
        Some(_) => "signed-in",
        None => "anonymous",
    }
}

pub fn session_cookie(res: &Response) -> String {
    res.headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|v| v.to_str().unwrap())
        .find(|v| v.starts_with(SESSION_COOKIE))
        .expect("session cookie")
        .to_string()
}

pub fn cookie_value(set_cookie: &str) -> &str {
    set_cookie
        .split(';')
        .next()
        .unwrap()
        .split_once('=')
        .unwrap()
        .1
}

pub async fn get(app: &Router, uri: &str, cookie: Option<&str>) -> (StatusCode, String) {
    let res = send(app, "GET", uri, cookie).await;
    let status = res.status();
    let body = axum::body::to_bytes(res.into_body(), 64 * 1024)
        .await
        .unwrap();

    (status, String::from_utf8(body.to_vec()).unwrap())
}

pub async fn post(app: &Router, uri: &str, cookie: Option<&str>) -> Response {
    send(app, "POST", uri, cookie).await
}

pub async fn send(app: &Router, method: &str, uri: &str, cookie: Option<&str>) -> Response {
    let mut req = Request::builder().method(method).uri(uri);

    if let Some(cookie) = cookie {
        req = req.header(header::COOKIE, format!("{SESSION_COOKIE}={cookie}"));
    }

    app.clone()
        .oneshot(req.body(Body::empty()).unwrap())
        .await
        .unwrap()
}
