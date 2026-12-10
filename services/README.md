# services

Zaru server-side services: one Rust Cargo workspace (`Cargo.toml`). Every service is a crate here and starts from the service skeleton (`skeleton/`, task E0.4).

Protected paths: every path here except this README is protected (`.github/protected-paths`): changes need the red-team check and a second independent review (see `CLAUDE.md`).

Licence: AGPL-3.0-only (D-022; owner answer E0.1-4, 2026-12-09), see `LICENSE`. Every source file carries the header `SPDX-License-Identifier: AGPL-3.0-only`.

## The service skeleton

`skeleton/` is the crate `zaru-service-skeleton` (library `zaru_service`, binary `zaru-skeleton`). It gives every service:

- **Two listeners.** The public listener (`ZARU_LISTEN`, default `127.0.0.1:8080`) serves the service's routes and `GET /healthz`. The admin listener (`ZARU_ADMIN_LISTEN`, default `127.0.0.1:9090`) serves `GET /healthz` and `GET /metrics`, and only the platform reaches it. Metrics are never served to clients: polling counters would let a client time other users' requests.
- **Metrics** in the Prometheus text format: request counts by route template and status class, and counts of log events and fields the log layer dropped. No latency histograms, no per-request times, no request paths.
- **Tracing and privacy-safe logging.** One JSON object per line on stdout, through a layer that writes only fields of the log schema (`LOG_SCHEMA` in `skeleton/src/logging.rs`) and only events from Zaru code; everything else is dropped and counted. No timestamps. The log level comes from `ZARU_LOG` (default `info`).
- **No client addresses.** The routers are served without `ConnectInfo`, so no handler can read the peer address, and no code reads forwarding headers.

### The log schema is enforced twice

- At run time, by the schema layer (`skeleton/tests/log_schema.rs` tests it).
- On the source, by the lint `skeleton/tests/log_schema_lint.rs`. `cargo test` runs it on the production source of **every crate in this workspace**, so a new service is covered the moment it joins. It refuses: fields outside the schema; string fields that are not literals; `?` and `%` values; interpolated messages; `println!`-style output (clippy's `disallowed-macros` in `clippy.toml` refuses those too); `event!`, `span!` and the `log` crate; `#[instrument]` without `skip_all`; and any code that reads a peer address or a forwarding header. The rules are listed at the top of the lint.

Adding a field to the schema is a change to `skeleton/src/logging.rs` and gets the full review. Never add one that can hold an identifier, a pseudonym, a nullifier, an IP address, a request path or a per-request time.

### Starting a new service

1. Add a crate under `services/<name>/` and list it in `members` in `Cargo.toml`. Use `edition.workspace`, `license.workspace` and `publish.workspace`, and `[lints] workspace = true`.
2. Depend on `zaru-service-skeleton = { path = "../skeleton" }` and on the workspace's pinned dependencies (`axum.workspace = true`, and so on).
3. Copy `skeleton/src/main.rs` and pass the service's routes to `public_router` in place of `Router::new()`.
4. Log only with `tracing`'s level macros and schema fields. Run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test` from `services/`.

A new dependency needs the owner first (`CLAUDE.md`, "Always ask").

### Running the skeleton

```sh
cd services
cargo run --bin zaru-skeleton
curl -s http://127.0.0.1:8080/healthz
curl -s http://127.0.0.1:9090/metrics
```
