// SPDX-License-Identifier: AGPL-3.0-only

//! Zaru service skeleton (task E0.4).
//!
//! Every Zaru service starts from this crate: it depends on it for the
//! routers, metrics and serving, and its `main` calls [`run`] (see
//! `services/README.md`). What it gives:
//!
//! - a public router that adds `GET /healthz` and request counting to the
//!   service's own routes ([`public_router`]);
//! - an admin router with `GET /healthz` and `GET /metrics`
//!   ([`admin_router`]), served on a separate listener that is not exposed
//!   to clients; its type, [`AdminRouter`], cannot be passed as a public
//!   router, and only it renders the metrics;
//! - aggregate metrics with no identifiers ([`metrics`]);
//! - serving through [`net::PrivateListener`], which drops the peer address
//!   and bounds idle connections and the connection count;
//! - logging through the `zaru-log` crate, whose events are typed: no free
//!   text, no identifiers. This crate does not depend on `tracing`;
//! - the runtime guarantee: [`run`] first points stdin, stdout and stderr at
//!   `/dev/null`, so nothing written there reaches a log, then turns off
//!   core dumps; log lines go to the sink `ZARU_LOG_SOCKET` names, each
//!   checked against the service's [`Schema`]. What it does not cover
//!   (thread names, the exit status) is in `zaru_log`'s crate docs and
//!   ADR-0081.
//!
//! The server must never learn identities or IP addresses: nothing here
//! reads the peer address, and clippy refuses code in the services
//! workspace that does (`services/clippy.toml`).

pub mod metrics;
pub mod net;

use std::future::IntoFuture;
use std::net::SocketAddr;
use std::process::ExitCode;
use std::sync::Arc;

use axum::Router;
use axum::extract::{MatchedPath, Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use zaru_log::{Event, MaxLevel, Port, RouteTemplate, Schema};

use crate::metrics::{Metrics, UNMATCHED_ROUTE};
use crate::net::{Limits, PrivateListener};

zaru_log::catalog! {
    /// The skeleton's routes. A service declares its own table the same
    /// way and builds its router from it with `template()`.
    pub enum SkeletonRoute: RouteTemplate {
        /// `GET /healthz`, on both listeners.
        Healthz => "/healthz",
        /// `GET /metrics`, on the admin listener only.
        Metrics => "/metrics",
    }
}

zaru_log::catalog! {
    /// The skeleton's log messages.
    pub enum SkeletonMessage: MessageText {
        /// A listener is bound.
        Listening => "listening",
        /// The service shut down.
        Stopped => "stopped",
        /// The configuration is invalid.
        InvalidConfig => "invalid configuration",
        /// A listener failed.
        ServerFailed => "server failed",
        /// The runtime did not start.
        RuntimeFailed => "runtime failed to start",
        /// The admin listener is bound to an address other than loopback.
        AdminNotLoopback => "admin listener is not on loopback",
    }
}

zaru_log::catalog! {
    /// The skeleton's components.
    pub enum SkeletonComponent: ComponentName {
        /// The public listener.
        Public => "public",
        /// The admin listener.
        Admin => "admin",
    }
}

zaru_log::catalog! {
    /// The skeleton's error kinds.
    pub enum SkeletonError: ErrorKindName {
        /// The configuration.
        Config => "config",
        /// Input or output.
        Io => "io",
    }
}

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
/// template and status class, and headers that may carry a client's
/// address removed before the service sees the request.
pub fn public_router(routes: Router, metrics: Arc<Metrics>) -> Router {
    routes
        .route(SkeletonRoute::Healthz.template(), get(healthz))
        .fallback(not_found)
        .route_layer(middleware::from_fn_with_state(
            metrics.clone(),
            count_requests,
        ))
        .layer(middleware::from_fn_with_state(metrics, count_unmatched))
        .layer(middleware::from_fn(strip_client_address_headers))
}

/// Headers in which a proxy may put a client's address. They are removed
/// before any handler or middleware of the service runs, so a service
/// cannot read them (behind OHTTP they hold a relay's address, but the rule
/// is that no code reads one).
const CLIENT_ADDRESS_HEADERS: &[&str] = &[
    "forwarded",
    "x-real-ip",
    "x-client-ip",
    "client-ip",
    "true-client-ip",
    "cf-connecting-ip",
    "fastly-client-ip",
    "x-cluster-client-ip",
    "x-envoy-external-address",
    "x-appengine-user-ip",
    "via",
];

/// Header name prefixes with the same meaning (`x-forwarded-for`,
/// `x-original-forwarded-for`, ...).
const CLIENT_ADDRESS_PREFIXES: &[&str] = &["x-forwarded", "x-original-forwarded"];

fn is_client_address_header(name: &str) -> bool {
    // Header names are lowercase in `http`.
    CLIENT_ADDRESS_HEADERS.contains(&name)
        || CLIENT_ADDRESS_PREFIXES.iter().any(|p| name.starts_with(p))
}

async fn strip_client_address_headers(mut request: Request, next: Next) -> Response {
    let names: Vec<_> = request
        .headers()
        .keys()
        .filter(|n| is_client_address_header(n.as_str()))
        .cloned()
        .collect();
    for name in names {
        request.headers_mut().remove(name);
    }
    next.run(request).await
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

/// The admin router. Its own type, so it cannot be passed where the public
/// router goes; [`serve`] binds it to the admin listener.
#[derive(Clone)]
pub struct AdminRouter(Router);

impl AdminRouter {
    /// The router, for tests that call it directly.
    pub fn router(&self) -> &Router {
        &self.0
    }
}

/// The admin router: `GET /healthz` and `GET /metrics`. Served on a
/// listener that only the platform reaches (the default binds loopback).
pub fn admin_router(metrics: Arc<Metrics>) -> AdminRouter {
    AdminRouter(
        Router::new()
            .route(SkeletonRoute::Healthz.template(), get(healthz))
            .route(SkeletonRoute::Metrics.template(), get(metrics_handler))
            .fallback(not_found)
            .with_state(metrics),
    )
}

/// Listener addresses and connection limits. Defaults bind loopback only; a
/// deployment sets the addresses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// The public listener (`ZARU_LISTEN`, default `127.0.0.1:8080`).
    pub listen: SocketAddr,
    /// The admin listener (`ZARU_ADMIN_LISTEN`, default `127.0.0.1:9090`).
    pub admin_listen: SocketAddr,
    /// Idle timeout and connection cap, per listener.
    pub limits: Limits,
}

impl Default for Config {
    /// Loopback on the default ports.
    fn default() -> Self {
        Self {
            listen: SocketAddr::from(([127, 0, 0, 1], 8080)),
            admin_listen: SocketAddr::from(([127, 0, 0, 1], 9090)),
            limits: Limits::default(),
        }
    }
}

impl Config {
    /// Read the configuration from the environment.
    pub fn from_env() -> Result<Self, String> {
        Ok(Self {
            listen: addr_from_env("ZARU_LISTEN", "127.0.0.1:8080")?,
            admin_listen: addr_from_env("ZARU_ADMIN_LISTEN", "127.0.0.1:9090")?,
            limits: Limits::default(),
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
/// Ctrl-C, then shut down gracefully. If either listener fails, both stop
/// and the error is returned, so the process exits and is restarted.
pub async fn serve(config: Config, public: Router, admin: AdminRouter) -> std::io::Result<()> {
    let public_listener = tokio::net::TcpListener::bind(config.listen).await?;
    let admin_listener = tokio::net::TcpListener::bind(config.admin_listen).await?;
    // The port only when it is a configured one (not an ephemeral port).
    for (component, listener) in [
        (SkeletonComponent::Public, &public_listener),
        (SkeletonComponent::Admin, &admin_listener),
    ] {
        let event = Event::info(SkeletonMessage::Listening).component(component);
        match Port::of_listener(listener) {
            Some(port) => event.port(port),
            None => event,
        }
        .emit();
    }
    if !config.admin_listen.ip().is_loopback() {
        // Allowed (a container must widen it), but only the platform may
        // reach it: say so in the log (red team 1, N3).
        Event::warn(SkeletonMessage::AdminNotLoopback)
            .component(SkeletonComponent::Admin)
            .emit();
    }
    let public = axum::serve(
        PrivateListener::new(public_listener, config.limits),
        public.into_make_service(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .into_future();
    let admin = axum::serve(
        PrivateListener::new(admin_listener, config.limits),
        admin.0.into_make_service(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .into_future();
    tokio::try_join!(public, admin)?;
    Event::info(SkeletonMessage::Stopped).emit();
    Ok(())
}

/// The log schema of a service: the skeleton's own catalogs, the configured
/// listener ports, and `service`, which holds the service's own catalogs
/// (`Schema::new().messages::<MyMessage>()...`). The log collector checks
/// what reaches the sink against the same schema.
pub fn schema(config: &Config, service: Schema) -> Schema {
    service
        .messages::<SkeletonMessage>()
        .components::<SkeletonComponent>()
        .error_kinds::<SkeletonError>()
        .routes::<SkeletonRoute>()
        .port(config.listen.port())
        .port(config.admin_listen.port())
}

/// A service's whole `main`, which is this one call and nothing else
/// (`log/tests/structure.rs` checks the shape):
///
/// ```ignore
/// fn main() -> ExitCode {
///     zaru_service::run(my_routes, || Schema::new().messages::<MyMessage>())
/// }
/// ```
///
/// In order: point stdin, stdout and stderr at `/dev/null`, before
/// anything else runs; harden the process (no core dump); install the
/// panic hook; read `ZARU_LOG` and the configuration; connect the log sink
/// (`ZARU_LOG_SOCKET`); start logging with the schema of [`schema`]; and
/// serve the public router on the public listener and the metrics on the
/// admin listener. `routes` builds the service's router and `service` its
/// log catalogs; both are closures, called only after the streams are
/// silent and the panic hook is ours, so nothing the service builds can
/// print. The runtime's threads have one fixed name.
///
/// Exit codes are fixed: 0 after a clean shutdown; 1 if the runtime or a
/// listener failed, or the service's code panicked on the main thread; 2
/// if the service could not start (the streams, the hardening, the log
/// level, the sink, logging or the configuration), with nothing printed.
/// Nothing else in the services workspace ends the process: clippy refuses
/// `std::process::exit` and `std::process::abort`. A crash that aborts (a
/// stack overflow, a double panic, an allocation failure) ends it with
/// SIGABRT and writes no core.
pub fn run(routes: impl FnOnce() -> Router, service: impl FnOnce() -> Schema) -> ExitCode {
    // First, before the runtime or any other code: nothing written to the
    // standard streams from here on, by any code, reaches a log.
    if zaru_log::silence_std_streams().is_err() {
        return ExitCode::from(2);
    }
    // Second: a crash writes no core, and /proc shows nothing to others.
    if zaru_log::harden_process().is_err() {
        return ExitCode::from(2);
    }
    // A panic from here on writes no payload.
    zaru_log::install_panic_hook();
    // A panic in the service's code (its closures, or a future on the main
    // thread) ends `run` with a fixed code, not std's.
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| start(routes, service)))
        .unwrap_or(ExitCode::FAILURE)
}

/// The name of every thread of the runtime: fixed, so no data names one.
pub const RUNTIME_THREAD_NAME: &str = "zaru-worker";

fn start(routes: impl FnOnce() -> Router, service: impl FnOnce() -> Schema) -> ExitCode {
    let Ok(level) = MaxLevel::from_env() else {
        return ExitCode::from(2);
    };
    let config = Config::from_env();
    let sink = if level == MaxLevel::Off {
        zaru_log::no_sink()
    } else {
        match zaru_log::sink_from_env() {
            Ok(sink) => sink,
            Err(_) => return ExitCode::from(2),
        }
    };
    let schema = match &config {
        Ok(config) => schema(config, service()),
        Err(_) => schema(&Config::default(), service()),
    };
    let metrics = Arc::new(Metrics::default());
    if zaru_log::init(level, sink, schema, metrics.log_drop_counter()).is_err() {
        return ExitCode::from(2);
    }
    let Ok(config) = config else {
        Event::error(SkeletonMessage::InvalidConfig)
            .error_kind(SkeletonError::Config)
            .emit();
        return ExitCode::from(2);
    };
    let runtime = match runtime() {
        Ok(r) => r,
        Err(_) => {
            Event::error(SkeletonMessage::RuntimeFailed)
                .error_kind(SkeletonError::Io)
                .emit();
            return ExitCode::FAILURE;
        }
    };
    let public = public_router(routes(), metrics.clone());
    let admin = admin_router(metrics);
    match runtime.block_on(serve(config, public, admin)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => {
            Event::error(SkeletonMessage::ServerFailed)
                .error_kind(SkeletonError::Io)
                .emit();
            ExitCode::FAILURE
        }
    }
}

/// The async runtime, its threads named [`RUNTIME_THREAD_NAME`].
// Audited spot (log/tests/structure.rs): the one thread name in the
// services workspace, a constant.
#[allow(clippy::disallowed_methods)]
fn runtime() -> std::io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_multi_thread()
        .thread_name(RUNTIME_THREAD_NAME)
        .enable_all()
        .build()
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
