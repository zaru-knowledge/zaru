// SPDX-License-Identifier: AGPL-3.0-only

//! Zaru service skeleton (task E0.4).
//!
//! Every Zaru service starts from this crate: it depends on it for the
//! routers, metrics and the privacy-safe log layer, and copies `main.rs`
//! for its entry point (see `services/README.md`). What it gives:
//!
//! - a public router that adds `GET /healthz` and request counting to the
//!   service's own routes ([`public_router`]);
//! - an admin router with `GET /healthz` and `GET /metrics`
//!   ([`admin_router`]), served on a separate listener that is not exposed
//!   to clients;
//! - aggregate metrics with no identifiers ([`metrics`]);
//! - tracing through a layer that enforces the log schema ([`logging`]).
//!
//! The server must never learn identities or IP addresses: nothing here
//! reads the peer address (the routers are served without `ConnectInfo`)
//! or any forwarding header, and the `log_schema_lint` test refuses code
//! in the services workspace that does.

pub mod logging;
pub mod metrics;

use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::extract::{MatchedPath, Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;

use crate::metrics::{Metrics, UNMATCHED_ROUTE};

/// The health response body.
pub const HEALTH_BODY: &str = "ok\n";

/// The content type of `GET /metrics`.
pub const METRICS_CONTENT_TYPE: &str = "text/plain; version=0.0.4; charset=utf-8";

async fn healthz() -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/plain; charset=utf-8"),
        )],
        HEALTH_BODY,
    )
}

async fn metrics_handler(State(metrics): State<Arc<Metrics>>) -> Response {
    (
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static(METRICS_CONTENT_TYPE),
        )],
        metrics.render(),
    )
        .into_response()
}

async fn count_requests(
    State(metrics): State<Arc<Metrics>>,
    request: Request,
    next: Next,
) -> Response {
    // The route template, never the request path.
    let route = request
        .extensions()
        .get::<MatchedPath>()
        .map(|p| p.as_str().to_owned());
    let mut response = next.run(request).await;
    metrics.request(
        route.as_deref().unwrap_or(UNMATCHED_ROUTE),
        response.status().as_u16(),
    );
    response.extensions_mut().insert(Counted);
    response
}

async fn not_found() -> StatusCode {
    StatusCode::NOT_FOUND
}

/// The public router: the service's `routes`, plus `GET /healthz` and a
/// plain 404 for anything else, with every request counted by route
/// template and status class.
pub fn public_router(routes: Router, metrics: Arc<Metrics>) -> Router {
    routes
        .route("/healthz", get(healthz))
        .fallback(not_found)
        .route_layer(middleware::from_fn_with_state(
            metrics.clone(),
            count_requests,
        ))
        .layer(middleware::from_fn_with_state(metrics, count_unmatched))
}

// `route_layer` only sees matched routes; this outer layer counts the rest
// (the fallback) once, under `unmatched`.
async fn count_unmatched(
    State(metrics): State<Arc<Metrics>>,
    request: Request,
    next: Next,
) -> Response {
    let response = next.run(request).await;
    if response.extensions().get::<Counted>().is_none() {
        metrics.request(UNMATCHED_ROUTE, response.status().as_u16());
    }
    response
}

/// Marks a response already counted by the route layer.
#[derive(Clone, Copy)]
struct Counted;

/// The admin router: `GET /healthz` and `GET /metrics`. Serve it on a
/// listener that only the platform reaches (the default binds loopback).
pub fn admin_router(metrics: Arc<Metrics>) -> Router {
    Router::new()
        .route("/healthz", get(healthz))
        .route("/metrics", get(metrics_handler))
        .fallback(not_found)
        .with_state(metrics)
}

/// Listener addresses. Defaults bind loopback only; a deployment sets them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// The public listener (`ZARU_LISTEN`, default `127.0.0.1:8080`).
    pub listen: SocketAddr,
    /// The admin listener (`ZARU_ADMIN_LISTEN`, default `127.0.0.1:9090`).
    pub admin_listen: SocketAddr,
}

impl Config {
    /// Read the configuration from the environment.
    pub fn from_env() -> Result<Self, String> {
        Ok(Self {
            listen: addr_from_env("ZARU_LISTEN", "127.0.0.1:8080")?,
            admin_listen: addr_from_env("ZARU_ADMIN_LISTEN", "127.0.0.1:9090")?,
        })
    }
}

fn addr_from_env(name: &str, default: &str) -> Result<SocketAddr, String> {
    let value = match std::env::var(name) {
        Ok(v) => v,
        Err(std::env::VarError::NotPresent) => default.to_owned(),
        Err(std::env::VarError::NotUnicode(_)) => return Err(format!("{name} is not valid UTF-8")),
    };
    value
        .parse()
        .map_err(|_| format!("{name} must be an address such as {default}"))
}

/// Serve `public` and `admin` on the configured listeners until SIGTERM or
/// Ctrl-C, then shut down gracefully.
pub async fn serve(config: Config, public: Router, admin: Router) -> std::io::Result<()> {
    let public_listener = tokio::net::TcpListener::bind(config.listen).await?;
    let admin_listener = tokio::net::TcpListener::bind(config.admin_listen).await?;
    tracing::info!(
        component = "public",
        port = u64::from(public_listener.local_addr()?.port()),
        "listening"
    );
    tracing::info!(
        component = "admin",
        port = u64::from(admin_listener.local_addr()?.port()),
        "listening"
    );
    // `into_make_service` without `ConnectInfo`: handlers cannot see the
    // peer address.
    let public = axum::serve(public_listener, public.into_make_service())
        .with_graceful_shutdown(shutdown_signal());
    let admin = axum::serve(admin_listener, admin.into_make_service())
        .with_graceful_shutdown(shutdown_signal());
    let (a, b) = tokio::join!(public, admin);
    a?;
    b?;
    tracing::info!("stopped");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(_) => std::future::pending::<()>().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
}
