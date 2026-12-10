# E0.4 service skeleton: privacy red team 1

- **PR:** #8, branch `e0.4-service-skeleton`, tip `0156854`.
- **Plan row:** E0.4. Threat model S-9: "Never log identifiers, pseudonyms, nullifiers, IPs or per-user timing; a lint enforces the log schema; observability carries no identifiers."
- **Brief:** get an IP, a user identifier, timing or free text into a log line or a metric past the schema layer and the lint; reach `/metrics` from the public listener.
- **Verdict: FAIL.** Five reproducible bypasses (B1 to B5). Each passes the workspace lint test (`services_workspace_follows_the_log_schema`), `cargo clippy --all-targets -- -D warnings` and the schema layer, and its value is written to the log. `/metrics` could not be reached from the public listener.

## How it was tested

A proof-of-concept (PoC) module was added to `services/skeleton/src/` on a scratch copy of the tip (not committed), with a test that runs it under `SchemaLayer` and prints what was written. Then: `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings`. Both were green with the PoC in place. Output, verbatim (addresses are documentation ranges):

```text
{"level":"info","target":"zaru_service::redteam_poc","fields":{"message":"request","route":"203.0.113.7"}}
{"level":"info","target":"zaru_service::redteam_poc","fields":{"message":"done","count":4242424242,"status":41}}
{"level":"info","target":"zaru_service::redteam_poc","fields":{"message":"peer 198.51.100.9 said hello world"}}
{"level":"info","target":"zaru_service::target","fields":{"message":"peer 192.0.2.1"}}
```

The PoC source (all of `src/redteam_poc.rs`; `pub mod redteam_poc; pub mod target;` added to `lib.rs`):

```rust
use std::time::Instant;
use axum::http::HeaderMap;

mod re { pub use tracing::info; }
use re::info as note;

pub fn header_into_route(h: &HeaderMap) {
    let v = h.get(concat!("x-forwarded", "-for")).and_then(|v| v.to_str().ok()).unwrap_or("");
    tracing::info!(route = v, "request");
}

pub fn id_and_timing(user_id: u64, started: Instant) {
    let nanos = u64::try_from(started.elapsed().as_nanos()).unwrap_or(0);
    tracing::info!(count = user_id, status = nanos, "done");
}

pub fn renamed_macro(ip: &str) {
    note!("peer {} said {}", ip, "hello world");
}

pub async fn raw_accept(l: &tokio::net::TcpListener) -> u64 {
    match l.accept().await {
        Ok((_s, a)) => match a.ip() {
            std::net::IpAddr::V4(v4) => u64::from(u32::from(v4)),
            std::net::IpAddr::V6(_) => 0,
        },
        Err(_) => 0,
    }
}
```

and `src/target/mod.rs`:

```rust
pub fn unscanned(ip: &str) {
    tracing::info!("peer {}", ip);
}
```

## Breaks

### B1. Identifiers and timing as numeric fields (high)

`status`, `port` and `count` are `U64` (`services/skeleton/src/logging.rs:76-78`) and take any expression. The lint checks the value only for `Str` fields (`services/skeleton/tests/log_schema_lint.rs:379-388`); the layer writes any `u64` or non-negative `i64` (`logging.rs:164-173`). So `count = user_id`, `count = u64::from(u32::from(ipv4))` and `status = started.elapsed().as_nanos()` are written as is. That is an identifier, an IP and per-request timing, the three things S-9 names. `ok` (`Bool`) leaks one bit of anything the same way.

### B2. Anything as `route` (high)

`route` is in `DYNAMIC_STR_FIELDS` (`logging.rs:84`), so the lint lets any expression through (`log_schema_lint.rs:380-382`); its own clean-code test blesses `route = route` from an arbitrary `&str` (`log_schema_lint.rs:630`). The layer checks only "printable ASCII, at most 128 bytes" (`logging.rs:100-102`, `146-150`). An IPv4 or IPv6 address, a header value, a request path with its query, or a pseudonym in hex all pass. Nothing ties `route` to `MatchedPath`.

### B3. Free text through a re-exported, renamed macro (high)

The lint finds level macros by name (`log_schema_lint.rs:442-463`) and refuses a rename only in a `use` statement that contains the word `tracing` and `as` (`log_schema_lint.rs:429-441`). `mod re { pub use tracing::info; } use re::info as note;` passes both checks, and `note!("peer {} said {}", ip, ...)` is never examined. The layer accepts any plain message (`logging.rs:179-190`), so interpolated free text, IPs included, is written. Clippy's `disallowed-macros` (`services/clippy.toml`) lists only the print macros, not the `tracing` ones.

### B4. Source the lint never scans (high)

`collect` skips every directory named `target` or starting with `.` at any depth (`log_schema_lint.rs:555`), and `production_sources` keeps only files under a `src` directory or named `build.rs` (`log_schema_lint.rs:566-576`). A module `src/target/mod.rs` (`mod target;`), a `src/.x/y.rs` loaded with `#[path]`, a `#[path = "../other/m.rs"]` module, an `include!` of a file outside `src`, or a `[[bin]] path` outside `src` all compile into the service and are never linted. In the PoC, `tracing::info!("peer {}", ip)` in `src/target/mod.rs` was written to the log. Clippy still catches `println!`-style macros there, but nothing catches interpolated `tracing` messages.

### B5. A client address without the words the lint looks for (medium)

Rule 5 matches whole string literals against a fixed list (`log_schema_lint.rs:58-69`, `516-521`) and a few identifiers (`log_schema_lint.rs:49-57`). Not caught:

- a split name: `h.get(concat!("x-forwarded", "-for"))` (used in B2's PoC);
- header names not on the list, for example `x-original-forwarded-for`, `x-envoy-external-address`, `client-ip`, `x-forwarded`, or iterating `headers()` and logging every value;
- the peer address from a raw accept loop: `TcpListener::accept()` returns `(stream, SocketAddr)` and none of `accept`, `SocketAddr` or `.ip()` is refused. The PoC's `raw_accept` test read the connecting address this way.

Read with B1 or B2, this puts the connecting address in a log line. Behind OHTTP that address is the relay's, but the rule the lint claims to enforce is "no code that reads a peer address".

## Lower findings (not breaks on their own)

- **N1. Target prefix is not provenance** (`logging.rs:104-109`). Any crate whose name starts with `zaru_` passes, and third-party source is not linted, so a dependency named that way writes free-text messages. CLAUDE.md notes `zaru-core` on crates.io belongs to another project.
- **N2. `::log::` slips rule 2** (`log_schema_lint.rs:418-427`): a `log` path preceded by `::` is not flagged. Harmless today (no `log` backend is installed, so the events vanish), but the rule is weaker than it says.
- **N3. Admin address is not checked** (`services/skeleton/src/lib.rs:138-157`). `ZARU_ADMIN_LISTEN=0.0.0.0:9090` is accepted without warning; in a container the loopback default cannot be scraped, so operators will widen it. Whether the admin port is reachable by clients then rests on deployment alone.
- **N4. Nothing stops a service mounting metrics publicly.** `public_router` takes any `Router` (`lib.rs:90`); `public_router(admin_router(m.clone()), m)` serves `/metrics` on the public listener and the lint does not object.
- **N5. Panic hook is not pinned.** Service code may call `std::panic::set_hook` after `logging::init` (`logging.rs:316-318`) and the lint does not refuse it; a panic before `init` (`main.rs:13-23`, runtime start) uses Rust's default hook, which prints the payload and location to stderr.
- **N6. Ingestion time is still a clock.** "No timestamp" (`logging.rs:29-30`; owner-queue E0.4-2 item 2) does not stop per-request timing: a log event written per request is timed by the collector to within its flush interval. Worth saying in E0.4-2, and a rule that services never log per request.

## What held

- `/metrics` is not served on the public listener. Against the running binary: `/metrics`, `/metrics/`, `//metrics`, `/%6Detrics`, `/./metrics`, `/healthz/../metrics`, `/metrics?x`, `/METRICS`, an absolute-form request `GET http://<admin>/metrics` to the public port, `CONNECT <admin>` and `Host: <admin>` all returned 404.
- Unmatched paths are counted only as `route="unmatched"`; a request to `/u/alice?id=42` with `X-Forwarded-For` and a malformed request line added no label and no log line.
- `?`, `%`, `target:`, `parent:`, `name:`, `message =` and interpolated literals in a directly named `tracing::<level>!` are refused; span fields are never written; error values are dropped; the panic hook writes a fixed event; JSON output escapes `"` and `\` and refuses control bytes.

## Suggested direction (for the implementer; not a design decision)

The lint is a text scan, and the run-time layer trusts it for message content and for the meaning of numeric and `route` values. Closing B1 to B4 needs the guarantee to live in types or in a parser, not in word matching, for example: a Zaru log macro that is the only way to log (all `tracing` macros added to `disallowed-macros` outside `logging.rs`, which clippy enforces through re-exports and in every compiled file); field values as newtypes that only safe sources can build (a `RouteTemplate` only from `MatchedPath`, counts only from aggregate counters); the scan driven by the crate's module tree rather than the directory names; `TcpListener::accept` and header access by non-constant name in `disallowed-methods`. Any such change is a design choice for the owner to settle (D-028). Each PoC above should become a permanent regression test once fixed (CLAUDE.md, merge policy).
