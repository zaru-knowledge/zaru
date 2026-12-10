# Review 1: service skeleton (PR #8, task E0.4)

Second independent review by worker-zaru-e04-review (temp), 2026-12-10, on `e0.4-service-skeleton` at tip `0156854` (diff `b9f8e79..0156854`, 15 files). Read against `CLAUDE.md`, `docs/architecture.md`, `docs/threat-model.md` (S-9) and owner-queue entries E0.4-1 and E0.4-2 on the branch. Plan row E0.4: "Service skeleton (Rust, axum): health, metrics, tracing, privacy-safe logging (no IPs or identifiers; a lint enforces the log schema)"; deliverable "Template every service starts from".

## Verdict: FAIL (narrow)

The skeleton is sound and well tested. Health, admin-only metrics, the run-time schema layer and the pins are correct. Two gaps in the log-schema lint block the merge (B1 and B2). Neither needs an adversary: a developer writing ordinary code gets an identifier or an address into the logs and the lint passes it. The deliverable says "a lint enforces the log schema", and every service copies this template, so these are deliverable gaps, not hardening. Both fixes are small and stay inside the specified design.

## What I ran

| Check | Result |
|---|---|
| `cargo fmt --all --check` (cargo 1.95.0, the CI toolchain) | clean |
| `cargo test --locked --workspace --all-features` | 26 tests pass (http 5, log_schema 10, log_schema_lint 11) |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | clean |
| PR #8 check runs at `0156854` (GitHub API) | all 10 green, including `rust (services)` (cargo deny, fmt, clippy, test) and `cargo audit (services)` |
| crates.io API: each pin, its date, licence, yanked state | matches E0.4-1 (table below) |
| `Cargo.lock` | 52 packages, as E0.4-1 says |
| Throwaway probes (deleted, not committed) | 405 and unmatched paths are each counted once, under the template or `unmatched`. The lint passed 7 of 7 bypass probes (below) |

## Blocking findings

### B1. Writing to stdout or stderr directly passes both the lint and clippy

`services/clippy.toml:2-11` and lint rule 1 (`services/skeleton/tests/log_schema_lint.rs:14-15`, `:46-48`) refuse only the macros `println!`, `print!`, `eprintln!`, `eprint!` and `dbg!`. This passes both:

```rust
use std::io::Write;
let _ = writeln!(std::io::stdout(), "{ip}");
```

So does `std::io::stderr()`. The process's stdout is the log stream (`logging.rs:311`), so this writes a free-form line, with an IP address in it, into the logs and skips the schema. `clippy.toml:2-3` says "printing straight to stdout or stderr bypasses the log schema, so these macros are refused", and `services/README.md:21` says the lint refuses "`println!`-style output". The obvious next way to print is not covered.

**Fix:** outside `skeleton/src/logging.rs`, have the lint refuse the words `stdout` and `stderr` (as with rule 6), and add `std::io::stdout` and `std::io::stderr` to clippy's `disallowed-methods`. Add a lint test for each.

### B2. `route` takes any expression, so a request path can be logged

`DYNAMIC_STR_FIELDS = ["route"]` (`services/skeleton/src/logging.rs:82-84`) lets the lint accept any expression for `route` (`log_schema_lint.rs:379-394`). At run time the layer checks only that the string is printable ASCII of at most 128 bytes (`logging.rs:100-102`, `:146-150`). This passes the lint and is written to the log:

```rust
tracing::info!(route = req.uri().path(), "x");   // "/v1/records/<client address>"
```

The schema comment (`logging.rs:73-74`) and the README (`services/README.md:23`) say no field may hold a request path and `route` is "never the request path", but neither layer checks it. `req.uri().path()` is the natural thing to write, and paths in this design carry client-derived addresses (E6.1). Nothing in the skeleton logs `route` today, so nothing depends on the exception.

**Fix (either):** (a) take `route` out of `DYNAMIC_STR_FIELDS`, so it becomes literal-only, until a service needs it; or (b) have the lint accept for `route` only a value that comes from `MatchedPath` (for example a `.as_str()` on a binding the same function took from `MatchedPath`), and refuse `uri`, `path()` and `path_and_query` anywhere in a `route =` value. (a) is the smaller change. Add a lint test with `route = req.uri().path()`.

## Should fix (not blocking)

1. **No read or idle timeouts on the listeners.** `axum::serve` (`services/skeleton/src/lib.rs:176-179`) builds hyper with no timer (axum 0.8.9 `serve/mod.rs:391`), so the HTTP/1 header-read timeout is off and there is no request timeout or connection cap. One client can hold sockets open without limit (slow-loris). The OHTTP gateway (E14.2) will sit in front, but a template every service copies should not leave this to each service. The choice of timeout values is a design choice: add it, or record it as a follow-up for E14.2 or E15.3 and ask the owner if a value has to be chosen.
2. **One listener failing leaves the other running.** `tokio::join!` (`lib.rs:180`) waits for both servers. If one returns an error, the process keeps serving the other until a signal comes, and the error is not logged until then. Use `tokio::try_join!` or `select!` so the process exits and the orchestrator restarts it.
3. **`#[cfg_attr(..., instrument)]` gets past rule 4.** The attribute check (`log_schema_lint.rs:464-476`) treats it as not an attribute because of the `(` before `instrument`. The run-time layer never writes span fields (`logging.rs:28`), so nothing leaks today. Still, either refuse `instrument` inside `cfg_attr` or note the limit in the rule list.
4. **The u64 fields take any expression.** `count = u64::from(u32::from(ipv4))` passes the lint and is written: it is an IPv4 address as a number. No textual lint can stop this. State it in the lint's header as a known limit, so reviewers of each service check what feeds the u64 fields.
5. **The target check trusts the name.** `target_allowed` (`logging.rs:104-109`) writes any event whose target starts with `zaru_` or `zaru::`. A dependency named `zaru_*` that we do not own, or any crate that sets `target: "zaru"`, gets its message written, interpolation included: the run-time layer accepts any plain message (`logging.rs:182-186`), and only the lint enforces literals, on our own code. Low risk while cargo-deny controls the dependency set. Worth a line in the module doc.

## Notes (no action needed for E0.4)

- **SBOM and reproducibility cover only `core/`.** `.github/workflows/supply-chain.yml:26-36` has no `services/**` path and its one job builds `core`. That is E0.2's workflow, not this PR. Once services ship it should cover them too: a follow-up for E0.2 or E15.
- **Licence headers.** Every `.rs` file and `deny.toml` start with `SPDX-License-Identifier: AGPL-3.0-only`. The three other TOML files have no header, the same as `core/`. The workspace sets `license = "AGPL-3.0-only"` (`services/Cargo.toml:9`) and `services/LICENSE` is the AGPL-3.0 text. This follows D-022 and owner answer E0.1-4, and the SPDX policy check passes.
- **The privacy choices** (admin-only metrics, no timestamps, no latency, library events dropped) are put to the owner as E0.4-2, as D-028 requires. Each matches what the code does. Approving them is the owner's decision, not mine.

## Pins, deny.toml exceptions and E0.4-1

Checked against the crates.io API:

| Crate | Pin | Released | Newest in its line | Licence |
|---|---|---|---|---|
| axum | =0.8.9 | 2026-04-14 | yes | MIT |
| tokio | =1.54.1 | 2026-10-21 | yes | MIT |
| tracing | =0.1.44 | 2025-12-18 | yes | MIT |
| tracing-subscriber | =0.3.23 | 2026-03-13 | yes | MIT |
| tower (dev only) | =0.5.3 | 2026-01-12 | yes | MIT |
| pin-project-lite (transitive) | 0.2.19 | 2026-12-02 (under 14 days) | yes | Apache-2.0 OR MIT |
| matchit (transitive) | 0.8.4 | 2024-07-11 | no (0.8.6 exists) | MIT AND BSD-3-Clause |

- Every direct pin is exact, has default features off, is the newest of its line and is at least 14 days old (ADR-0079, E1.1-9). E0.4-1 item 1 is accurate.
- **pin-project-lite:** versions 0.2.7 to 0.2.18 are all yanked on crates.io, as E0.4-1 item 3 says, so no version meets the 14-day rule. The age exception is real and unavoidable. `deny.toml` does not need to state it (cargo-deny has no age check), so it lives in the owner queue only. That is the right place.
- **matchit:** axum 0.8.9 requires `matchit = "=0.8.4"`, so the older version is forced and is not a choice made here. The exception in `services/deny.toml:24-29` names the crate and allows only `BSD-3-Clause`, so no other BSD crate can pass. It is marked pending E0.4-1 item 2. Correct.
- `deny.toml` otherwise matches the policy: yanked crates denied, no advisory ignores, licences allowed only from Apache-2.0, MIT and Unicode-3.0, duplicate versions and wildcards denied, crates.io the only source. `confidence-threshold = 0.93` is unchanged from cargo-deny's default.
- `unsafe_code = "forbid"` is set for the whole workspace (`services/Cargo.toml:23-24`).

## Correctness, checked and fine

- Metrics labels come from closed sets: the `MatchedPath` template or `unmatched`, and a status class. A probe with `//healthz/../x%2f?q=1` and `POST /healthz` counted `unmatched/4xx` and `/healthz/4xx` once each, and no path text reached the metrics. Label values are escaped (`metrics.rs:105-116`).
- `/metrics` is not on the public router (test `metrics_are_not_on_the_public_listener`). Both listeners default to loopback (`lib.rs:142-143`).
- No `ConnectInfo` is used (`lib.rs:176-178`), so handlers cannot read the peer address.
- The panic hook replaces the default hook, so the panic payload and location go nowhere (`logging.rs:316-318`).
- `ZARU_LOG` with an unknown value makes the service refuse to start (`logging.rs:293-301`). Before the subscriber exists, `main.rs:18-23` exits with a status code only. Correct.
- `tracing` is built without its `log` feature, and `tracing-subscriber` without `fmt` or `env-filter`, so no second output path exists.

## Template usability

`services/README.md:25-32` is enough to start a service: add a member, use the workspace inheritance, depend on the skeleton by path, copy `main.rs`, pass routes to `public_router`. The lint scans every `src/` in the workspace and fails closed if it cannot see the skeleton's own sources (`log_schema_lint.rs:591-601`), so a new crate is covered without extra steps. Two small suggestions:

- Step 3 copies `main.rs`. A `zaru_service::run(routes)` helper would keep shutdown, config and logging setup in one reviewed place, instead of a copy in every service. Optional, and an implementation choice inside the design.
- Step 4 could also name `cargo deny --locked check`, which CI runs.

## Threat note

An attacker who controls request input, a path segment or a header, wants it to land in the logs or metrics next to a time, to link users (S-9). The run-time layer and the metrics stop every route the skeleton itself has. B1 and B2 are the two ways a future service, written in good faith, would hand them that link without the lint noticing. Once both are fixed, what is left (should-fix 3 to 5) needs deliberate misuse, which the per-service review and red team are there to catch.
