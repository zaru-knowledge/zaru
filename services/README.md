# services

Zaru server-side services: one Rust Cargo workspace (`Cargo.toml`). Every service is a crate here and starts from the service skeleton (`skeleton/`, task E0.4).

Protected paths: every path here except this README is protected (`.github/protected-paths`): changes need the red-team check and a second independent review (see `CLAUDE.md`).

Licence: AGPL-3.0-only (D-022; owner answer E0.1-4, 2026-12-09), see `LICENSE`. Every source file carries the header `SPDX-License-Identifier: AGPL-3.0-only`.

## The service skeleton and the log crate

`skeleton/` is the crate `zaru-service-skeleton` (library `zaru_service`, binary `zaru-skeleton`). `log/` is the crate `zaru-log`, the only way a service writes a log line. Together they give every service:

- **Two listeners.** The public listener (`ZARU_LISTEN`, default `127.0.0.1:8080`) serves the service's routes and `GET /healthz`. The admin listener (`ZARU_ADMIN_LISTEN`, default `127.0.0.1:9090`) serves `GET /healthz` and `GET /metrics`, and only the platform reaches it; the service logs a warning if it is not on loopback. Metrics are never served to clients: polling counters would let a client time other users' requests. The admin router has its own type, so it cannot be mounted on the public listener, and only the skeleton renders the metrics.
- **Metrics** in the Prometheus text format: request counts by route template and status class, and the count of log events dropped. No latency histograms, no per-request times, no request paths.
- **No client addresses.** Connections are accepted in one place (`skeleton/src/net.rs`), which drops the peer address at once; nothing above it can read it. The same place closes a connection idle for 30 seconds (slow or silent clients) or whose request goes 60 seconds without a response (trickled requests), and caps open connections at 1024 per listener (owner question E0.4-3). The public router also removes headers that may carry a client address (`Forwarded`, `X-Forwarded-*`, `X-Real-IP` and similar) before the service sees a request.
- **Nothing on stdout or stderr, and no core dumps.** A service's `main` is the one call `zaru_service::run(routes, service)`, and the router and catalogs are built by those closures inside it. The first thing `run` does, before the async runtime or any service code, is point file descriptors 0, 1 and 2 at `/dev/null`: whatever is written there afterwards (a `println!`, a panic or abort message, a child process's output, an error returned from `main`) goes nowhere. The second is to set the core size limit to 0 and, on Linux, mark the process not dumpable, so a crash leaves no copy of memory and other users cannot read its `/proc` entries. That is the runtime guarantee. It does not cover state the operating system shows without a write to those descriptors: thread names and the exit status. For those, clippy refuses naming a thread and `std::process::exit` or `abort`, the runtime's threads have one fixed name, and `run` exits only with codes 0, 1 or 2. Other channels opened on purpose (a socket, syslog, a catalog entry chosen from data) are for review. ADR-0081 has the full list.
- **Typed logs, to one sink.** One JSON object per line, no timestamps, written by `zaru-log` alone to the Unix stream socket named by `ZARU_LOG_SOCKET`, where the log collector listens. A service without it does not start (exit code 2), unless `ZARU_LOG=off`. Every line must match a strict schema built only from the service's catalog values (`zaru_log::Schema::validate`): `zaru-log` checks each line before writing it, and the collector runs the same check, so free text written to the sink by any other code never reaches the log store. A log event (`zaru_log::Event`) holds only values from closed sets: a message, component, error kind and route template, each an entry of a catalog fixed at compile time (`zaru_log::catalog!`, the only way to declare one), a status class, a count bucket and the port of a configured listener. There is no field for a string, a number or anything `Display`, so request data, identifiers and addresses cannot be logged. The log level comes from `ZARU_LOG` (`error`, `warn`, `info`, `debug` or `off`; default `info`).

### How the rule is enforced

At run time, by the silenced streams, the one sink and the schema check above. Ahead of that, these build checks catch accidental leaks by class (deliberate evasion inside Zaru's own code is for the protected review and the runtime guarantee, ADR-0081):

- **Only `zaru-log` depends on `tracing`.** No other crate has `tracing`, `log` or another logging crate in its dependency graph, so none can reach a logging macro under any name. `log/tests/structure.rs` checks this over `cargo tree`.
- **Clippy refuses the other ways out** (`clippy.toml`): the print macros, `stdout` and `stderr` handles, child processes and files that could reach them, the panic hook, naming a thread, ending the process (`std::process::exit`, `abort`), and every way to accept a connection or read a peer address. The workspace sets these lints to `forbid`, which an `#[allow]` cannot lower. The two audited crates (`zaru-log` and the skeleton) set them to `deny` and allow them only at the spots `log/tests/structure.rs` lists.
- **`log/tests/structure.rs` also checks**, from parsed TOML and cargo metadata JSON rather than text: that every crate but the audited two has exactly `[lints] workspace = true`; that `clippy.toml` holds exactly the expected rules and nothing else, and is the only clippy config; that no `.cargo` config exists; that every package is a workspace member under `services/` or comes from crates.io (no path dependency outside, no git source, no `[patch]` or `[replace]`), that no member has a build-dependency or a build script, and that tokio's features are on an allow-list (no `io-std`, `process` or `fs`). Its token scan refuses `#[path]`, `include!`, `cfg(clippy)` and `cfg(not(clippy))`, and a hand-written `Catalog` impl, in every `.rs` file whatever its directory is called; every binary's `main` returns `ExitCode` and is exactly one call `zaru_service::run(..)` whose arguments are closures or paths, and `run` silences the streams first and hardens the process second. Every proof of concept from the reviews (`log/tests/poc/`) still fails to build, and every one that printed an identifier (`log/tests/poc-run/`) leaks it with the guarantee off and leaks nothing with it on.

Adding a field to `zaru_log::Event`, or changing `clippy.toml`, is a change to a protected path and gets the full review. Never add a field that can hold an identifier, a pseudonym, a nullifier, an IP address, a request path or a per-request time.

### Starting a new service

1. Add a crate under `services/<name>/` and list it in `members` in `Cargo.toml`. Use `edition.workspace`, `license.workspace` and `publish.workspace`, and `[lints] workspace = true` (the structure test fails otherwise).
2. Depend on `zaru-service-skeleton = { path = "../skeleton" }`, `zaru-log.workspace = true` and the workspace's pinned dependencies (`axum.workspace = true`, and so on). Not on `tracing`.
3. Declare the service's routes with `zaru_log::catalog!` as a `RouteTemplate` table, build the router from it with `template()`, and make `main` the one call `zaru_service::run(build_router, || schema)`: a function or closure that builds the router, and one that builds the schema (see `skeleton/src/main.rs`). Nothing else goes in `main`; load state inside the closures.
4. Declare the service's messages, components and error kinds as catalogs, list every catalog in that schema (`zaru_log::Schema::new().messages::<M>().components::<C>()...`; a line from a catalog not listed is dropped), and log with `zaru_log::Event`. Never log once per request: the collector's arrival time would time that request (owner question E0.4-2). Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `cargo deny --locked check` from `services/`.

A new dependency needs the owner first (`CLAUDE.md`, "Always ask").

### Running the skeleton

```sh
cd services
# A stand-in collector: print what arrives on the log socket.
sock="${TMPDIR:-/tmp}/zaru-log.sock"; rm -f "$sock"; nc -lkU "$sock" &
ZARU_LOG_SOCKET="$sock" cargo run --bin zaru-skeleton
curl -s http://127.0.0.1:8080/healthz
curl -s http://127.0.0.1:9090/metrics
```
