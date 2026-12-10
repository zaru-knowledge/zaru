// SPDX-License-Identifier: AGPL-3.0-only

//! The skeleton service's entry point. A new service copies this file and
//! passes its own routes to `public_router` (see `services/README.md`).

use std::process::ExitCode;
use std::sync::Arc;

use axum::Router;
use zaru_service::metrics::Metrics;
use zaru_service::{Config, admin_router, logging, public_router, serve};

#[tokio::main]
async fn main() -> ExitCode {
    let metrics = Arc::new(Metrics::default());
    // Before the log layer exists there is no safe place to log; exit with
    // a status code only.
    let Ok(level) = logging::level_from_env() else {
        return ExitCode::from(2);
    };
    if logging::init(metrics.clone(), level).is_err() {
        return ExitCode::from(2);
    }
    let config = match Config::from_env() {
        Ok(c) => c,
        Err(_) => {
            tracing::error!(error_kind = "config", "invalid configuration");
            return ExitCode::from(2);
        }
    };
    // The skeleton serves no routes of its own.
    let public = public_router(Router::new(), metrics.clone());
    let admin = admin_router(metrics);
    match serve(config, public, admin).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => {
            tracing::error!(error_kind = "io", "server failed");
            ExitCode::FAILURE
        }
    }
}
