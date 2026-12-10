# services

Zaru server-side services: one Rust Cargo workspace (`Cargo.toml`). Every service is a crate here and starts from the service skeleton (`skeleton/`, task E0.4).

Protected paths: every path here except this README is protected (`.github/protected-paths`): changes need the red-team check and a second independent review (see `CLAUDE.md`).

Licence: AGPL-3.0-only (D-022; owner answer E0.1-4, 2026-12-09), see `LICENSE`. Every source file carries the header `SPDX-License-Identifier: AGPL-3.0-only`.

## The service skeleton and the log crate

`skeleton/` is the crate `zaru-service-skeleton` (library `zaru_service`, binary `zaru-skeleton`). `log/` is the crate `zaru-log`, the only way a service writes a log line. Together they give every service:

- **Two listeners.** The public listener (`ZARU_LISTEN`, default `127.0.0.1:8080`) serves the service's routes and `GET /healthz`. The admin listener (`ZARU_ADMIN_LISTEN`, default `127.0.0.1:9090`) serves `GET /healthz` and `GET /metrics`, and only the platform reaches it; the service logs a warning if it is not on loopback. Metrics are never served to clients: polling counters would let a client time other users' requests. The admin router has its own type, so it cannot be mounted on the public listener, and only the skeleton renders the metrics.
- **Metrics** in the Prometheus text format: request counts by route template and status class, and the count of log events dropped. No latency histograms, no per-request times, no request paths.
- **No client addresses.** Connections are accepted in one place (`skeleton/src/net.rs`), which drops the peer address at once; nothing above it can read it. The same place closes a connection idle for 30 seconds (slow or silent clients) or whose request goes 60 seconds without a response (trickled requests), and caps open connections at 1024 per listener (owner question E0.4-3). The public router also removes headers that may carry a client address (`Forwarded`, `X-Forwarded-*`, `X-Real-IP` and similar) before the service sees a request.
- **Typed logs.** One JSON object per line on stdout, no timestamps. A log event (`zaru_log::Event`) holds only values from closed sets: a message, component, error kind and route template, each an entry of a catalog fixed at compile time (`zaru_log::catalog!`), a status class, a count bucket and a listener's port. There is no field for a string, a number or anything `Display`, so request data, identifiers and addresses cannot be logged. The log level comes from `ZARU_LOG` (`error`, `warn`, `info`, `debug` or `off`; default `info`).

### How the rule is enforced

The log schema is held by structure, not by matching words in the source:

- **Only `zaru-log` depends on `tracing`.** No other crate has `tracing`, `log` or another logging crate in its dependency graph, so none can reach a logging macro under any name. `log/tests/structure.rs` checks this over `cargo tree`.
- **Clippy refuses the other ways out** (`clippy.toml`): the print macros, `stdout` and `stderr` handles, child processes and files that could reach them, the panic hook, and every way to accept a connection or read a peer address. The workspace sets these lints to `forbid`, which an `#[allow]` cannot lower. The two audited crates (`zaru-log` and the skeleton) set them to `deny` and allow them only at the spots `log/tests/structure.rs` lists.
- **`log/tests/structure.rs` also checks** that every crate but the audited two uses the workspace lints, that `clippy.toml` holds every rule and is the only clippy config, that no `.cargo` config exists, that every `.rs` file in the workspace (whatever its directory is called) has no `#[path]` or `include!`, that `main` never returns a `Result`, and that every proof of concept from the reviews (`log/tests/poc/`) still fails to build.

Adding a field to `zaru_log::Event`, or changing `clippy.toml`, is a change to a protected path and gets the full review. Never add a field that can hold an identifier, a pseudonym, a nullifier, an IP address, a request path or a per-request time.

### Starting a new service

1. Add a crate under `services/<name>/` and list it in `members` in `Cargo.toml`. Use `edition.workspace`, `license.workspace` and `publish.workspace`, and `[lints] workspace = true` (the structure test fails otherwise).
2. Depend on `zaru-service-skeleton = { path = "../skeleton" }`, `zaru-log.workspace = true` and the workspace's pinned dependencies (`axum.workspace = true`, and so on). Not on `tracing`.
3. Declare the service's routes with `zaru_log::catalog!` as a `RouteTemplate` table, build the router from it with `template()`, and make `main` the one call `zaru_service::run(router)` (see `skeleton/src/main.rs`).
4. Declare the service's messages, components and error kinds as catalogs, and log with `zaru_log::Event`. Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `cargo deny --locked check` from `services/`.

A new dependency needs the owner first (`CLAUDE.md`, "Always ask").

### Running the skeleton

```sh
cd services
cargo run --bin zaru-skeleton
curl -s http://127.0.0.1:8080/healthz
curl -s http://127.0.0.1:9090/metrics
```
