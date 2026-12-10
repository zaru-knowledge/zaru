// SPDX-License-Identifier: AGPL-3.0-only

//! The skeleton service's entry point. A new service's `main` is the same
//! one call, with a function or closure that builds its routes in place of
//! `Router::new` and one that builds its log catalogs in place of
//! `Schema::new` (see `services/README.md`). Nothing else goes in `main`:
//! the closures run only after the standard streams are silent. `main`
//! returns an `ExitCode`, never a `Result`: a `Result` error is printed to
//! stderr, outside the log schema.

use std::process::ExitCode;

use axum::Router;
use zaru_log::Schema;

fn main() -> ExitCode {
    // The skeleton serves no routes and has no log catalogs of its own.
    zaru_service::run(Router::new, Schema::new)
}
