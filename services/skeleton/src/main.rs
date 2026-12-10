// SPDX-License-Identifier: AGPL-3.0-only

//! The skeleton service's entry point. A new service's `main` is the same
//! call with its own routes in place of `Router::new()` and its own log
//! catalogs in the `Schema` (see `services/README.md`). `main` returns an `ExitCode`, never a `Result`:
//! a `Result` error is printed to stderr, outside the log schema.

use std::process::ExitCode;

use axum::Router;
use zaru_log::Schema;

fn main() -> ExitCode {
    // The skeleton serves no routes and has no log catalogs of its own.
    zaru_service::run(Router::new(), Schema::new())
}
