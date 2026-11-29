mod health;
mod middleware;

use std::{future::IntoFuture, net::SocketAddr, path::PathBuf, sync::Arc, time::Duration};

use axum::http::StatusCode;
use tokio::signal;

const APP_ENV: &str = "APP_ENV";
const DATABASE_PATH: &str = "APP_DATABASE_PATH";
const STATIC_ASSETS_PATH: &str = "APP_SERVER_STATIC_ASSETS_PATH";
const COMMIT_HASH: &str = "APP_SERVER_COMMIT_HASH";
const VERSION: &str = "APP_SERVER_VERSION";
const NIX_PATH: &str = "APP_SERVER_NIX_PATH";
const SERVER_PORT: &str = "APP_SERVER_PORT";
const HEALTH_PORT: u16 = 9090;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppEnv {
    Dev,
    Prod,
}

#[derive(Clone, Debug)]
pub struct BuildInfo {
    pub nix_path: Option<PathBuf>,
    pub commit_hash: Option<String>,
    pub version: String,
}

#[derive(Clone, Debug)]
pub struct ServerConfig {
    pub app_env: AppEnv,
    pub static_assets_path: PathBuf,
    pub build_info: BuildInfo,
    pub port: u16,
}

#[derive(Debug)]
pub enum ServerConfigError {
    Var {
        key: &'static str,
        source: std::env::VarError,
    },
    AppEnv(String),
}

impl std::fmt::Display for ServerConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServerConfigError::Var {
                key,
                source: std::env::VarError::NotPresent,
            } => write!(f, "{key} is not present"),
            ServerConfigError::Var {
                key,
                source: std::env::VarError::NotUnicode(_),
            } => write!(f, "{key} must be a valid unicode"),
            ServerConfigError::AppEnv(value) => {
                write!(f, "invalid {APP_ENV} value {value:?}. must be dev, or prod")
            }
        }
    }
}

impl std::error::Error for ServerConfigError {}

impl ServerConfig {
    pub fn from_env() -> Result<Self, ServerConfigError> {
        let app_env = match std::env::var(APP_ENV).ok().as_deref() {
            Some("dev") => AppEnv::Dev,
            Some("prod") | None => AppEnv::Prod,
            Some(other) => return Err(ServerConfigError::AppEnv(other.to_string())),
        };

        let static_assets_path =
            PathBuf::from(std::env::var(STATIC_ASSETS_PATH).map_err(|error| {
                ServerConfigError::Var {
                    key: STATIC_ASSETS_PATH,
                    source: error,
                }
            })?);

        let nix_path = std::env::var(NIX_PATH).ok().map(PathBuf::from);
        let commit_hash = std::env::var(COMMIT_HASH).ok();
        let version = std::env::var(VERSION).ok().unwrap_or("dev".to_string());
        let port = std::env::var(SERVER_PORT)
            .ok()
            .and_then(|port| port.parse::<u16>().ok())
            .unwrap_or(3000_u16);

        let config = Self {
            app_env,
            static_assets_path,
            build_info: BuildInfo {
                nix_path,
                commit_hash,
                version,
            },
            port,
        };
        Ok(config)
    }
}

#[derive(Debug)]
pub enum ServerError {
    Io(std::io::Error),
    Config(ServerConfigError),
    SqliteHandle(su_sqlite::handle::CreateHandleError),
}

impl std::error::Error for ServerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ServerError::Io(err) => Some(err),
            ServerError::Config(err) => Some(err),
            ServerError::SqliteHandle(err) => Some(err),
        }
    }
}

impl From<std::io::Error> for ServerError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<ServerConfigError> for ServerError {
    fn from(value: ServerConfigError) -> ServerError {
        Self::Config(value)
    }
}

impl From<su_sqlite::handle::CreateHandleError> for ServerError {
    fn from(err: su_sqlite::handle::CreateHandleError) -> Self {
        Self::SqliteHandle(err)
    }
}

impl std::fmt::Display for ServerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServerError::Io(error) => write!(f, "{}", error),
            ServerError::Config(config_error) => write!(f, "{}", config_error),
            ServerError::SqliteHandle(create_handle_error) => write!(f, "{}", create_handle_error),
        }
    }
}

pub async fn run() -> Result<(), ServerError> {
    let server_config = ServerConfig::from_env()?;
    tracing::info!("Server config: {:?}", server_config);

    // Database handle
    let database_path =
        PathBuf::from(
            std::env::var(DATABASE_PATH).map_err(|err| ServerConfigError::Var {
                key: DATABASE_PATH,
                source: err,
            })?,
        );

    let db_handle = su_sqlite::handle::Handle::builder(database_path).build()?;
    let db_handle = Arc::new(db_handle);

    let addr = SocketAddr::from(([0, 0, 0, 0], server_config.port));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    let health_addr = SocketAddr::from(([0, 0, 0, 0], HEALTH_PORT));
    let health_listener = tokio::net::TcpListener::bind(health_addr).await?;

    let market_env = market::HandlerEnv::new(db_handle.clone());

    let backend = auth::SqliteBackend::new(db_handle.clone());

    let (session_refresh_buffer_tx, session_refresh_buffer_rx) =
        tokio::sync::mpsc::channel(auth::REFRESH_BUFFER);
    let mut refresh_worker =
        su_auth::worker::SessionRefreshWorker::new(backend.clone(), session_refresh_buffer_rx);
    refresh_worker.flush_interval = auth::REFRESH_FLUSH_INTERVAL;
    refresh_worker.batch_size = auth::REFRESH_BATCH_SIZE;
    tokio::spawn(refresh_worker.run());

    let app = axum::Router::new()
        .merge(market_env.routes())
        .merge(auth::routes(db_handle.clone()))
        .fallback(html::fallback)
        .layer(
            su_auth::middleware::SessionRefreshLayer::<auth::SqliteBackend> {
                session_name: auth::SESSION_COOKIE,
                phantom: std::marker::PhantomData,
                refresh_after: Some(auth::REFRESH_AFTER),
            },
        )
        .layer(su_auth::middleware::SessionManagerLayer {
            backend,
            session_name: auth::SESSION_COOKIE,
            max_session_duration: auth::SESSION_TTL,
            max_session_lifetime: auth::MAX_SESSION_LIFETIME,
            refresh_buffer: Some(session_refresh_buffer_tx),
        })
        .layer(axum::middleware::from_fn(middleware::csrf::check))
        .nest_service(
            "/assets",
            tower_http::services::ServeDir::new(server_config.static_assets_path.as_path())
                .precompressed_br()
                .precompressed_gzip(),
        )
        .layer(tower_http::timeout::TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            REQUEST_TIMEOUT,
        ))
        .layer(axum::middleware::from_fn(middleware::error_page::render))
        .layer(axum::middleware::from_fn(middleware::security_headers::add));

    let health = axum::serve(health_listener, health::routes(db_handle.clone()))
        .with_graceful_shutdown(shutdown_signal());
    let app =
        axum::serve(listener, app.into_make_service()).with_graceful_shutdown(shutdown_signal());

    futures_util::future::join(health.into_future(), app.into_future()).await;

    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = std::pin::pin!(async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    });

    #[cfg(unix)]
    let terminate = std::pin::pin!(async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    });

    #[cfg(not(unix))]
    let terminate = std::pin::pin!(std::future::pending::<()>());

    futures_util::future::select(ctrl_c, terminate).await;
}
