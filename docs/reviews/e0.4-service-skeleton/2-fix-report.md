# Fix report 1: service skeleton (PR #8, task E0.4)

Fix 1 by worker-zaru-e04-fix1 (temp), 2026-12-10, on `e0.4-service-skeleton`. Base: tip `0156854`, with review 1 (`1-review.md`, commit `65ea880`), red team 1 (`1-redteam.md`, commit `6baeb57`) and `origin/main` merged in first.

## Approach: close each class, not each proof

Both reviews found the same root cause: the log schema rested on a text scan of the source (word matching), and the run-time layer trusted that scan for the meaning of messages, numbers and `route`. Every proof of concept (PoC) was a new spelling the scan did not know. Fix 1 removes the scan as the line of defence and puts the guarantee in structure the compiler and cargo enforce, as god directed under D-028 (implementation mechanics; the requirement, no identifiers or free text in logs, is already in S-9 and `CLAUDE.md`):

1. **One crate logs.** New crate `services/log` (`zaru-log`) is the only crate that depends on `tracing` or `tracing-subscriber`. The skeleton no longer does. `log/tests/structure.rs` runs `cargo tree` over every workspace member with the paths through `zaru-log` pruned and fails if `tracing*`, `log`, `slog*`, `log4*`, `env_logger` or another logging crate is left, so no crate can reach a logging macro under any name, rename or re-export. A control run without the prune proves the check sees `tracing`.
2. **Typed events.** `zaru_log::Event` has no field for a `&str`, a `String`, a number or anything `Display`. Message, component, error kind and route are entries of a `Catalog`, whose strings are an associated `const` (a `const` cannot hold a value computed at run time; `catalog!` also checks each entry at compile time: 1 to 64 bytes of printable ASCII). Status is a `StatusClass` (5 values), counts a `CountBucket` (6 values), and a `Port` only comes from a bound listener. Routes are declared as a `RouteTemplate` catalog and the router is built from the same table (`template()`). The layer writes only the event `Event::emit` hands it through a private thread-local and never reads `tracing` fields; anything else is dropped and counted.
3. **Clippy, at `forbid`.** `services/clippy.toml` refuses the print macros and `dbg!`; `std::io::stdout`, `stderr` and their handle types; `Command::new` (a child inherits stdout); file opens and writes (`/dev/stdout`); `set_hook` and `take_hook`; and every way to accept a connection or read a peer address (tokio and std `accept`, `incoming`, `peer_addr`, `recv_from` and kin, axum's `Listener::accept`, `IncomingStream::remote_addr`, `into_make_service_with_connect_info`, `ConnectInfo`). The workspace sets the three lints to `forbid`, so an `#[allow]` in a service is a compile error (E0453), and so is `#[allow(clippy::style)]`. The two audited crates set them to `deny`, and `structure.rs` lists their audited spots exactly (file and count of mentions) and fails on any other. It also fails if `clippy.toml` loses a rule, if a second clippy config or any `.cargo` config appears, or if a member does not use `[lints] workspace = true`. Clippy matches on what a path resolves to, so renames, re-exports and macros from another crate are caught (checked in a throwaway workspace before relying on it).
4. **Every file scanned.** The scan in `structure.rs` reads every `.rs` file under `services/` except the build output at `services/target` exactly; it skips no directory by name (`target`, dot-folders). It refuses `#[path]` (also inside `cfg_attr`), `include!` (also `std::include!` and renamed in a `use`), and a `main` that returns anything but `()` or `ExitCode` (a `Result` error is printed to stderr). It tokenises the source, so `//` inside a string does not hide code. Every target's source must lie in its crate's `src/`, `tests/`, `benches/` or `examples/` (from `cargo metadata`). The text scan is now a second layer: clippy lints all compiled code wherever it comes from.
5. **Should-fixes,** below.

## Findings and fixes

"Test" names a test in `services/`; "PoC" names a fixture in `services/log/tests/poc/`, which `every_proof_of_concept_is_refused` builds, one at a time, as a crate in a copy of the workspace (same `Cargo.toml` lints, `Cargo.lock` and `clippy.toml`) and runs `cargo clippy -- -D warnings`. Each must fail with the named error; `control-typed-logging` must build, so a failure is the rule's, not the harness's. All 22 behave as expected.

### Review 1

| Finding | Fix | Proof the class is closed |
|---|---|---|
| **B1** `writeln!(std::io::stdout(), ..)` passes | Handles on the log stream are refused by clippy at `forbid`: `stdout`, `stderr`, `Stdout`, `Stderr` and their locks, child processes, file opens. The one handle is `zaru_log::log_stream` (audited). | PoCs `rv1-b1-writeln-stdout` (word for word), `rv1-b1-renamed-stderr` (renamed import), `rv1-b1-println`, `rv1-b1-dev-stdout`, `rv1-b1-child-process`, `lint-allow-override` (an `#[allow]` is E0453). Tests `allows_are_only_at_the_audited_spots`, `the_lint_config_holds_every_rule_and_nothing_overrides_it`. |
| **B2** `route` takes any expression | `route` is a `RouteTemplate` catalog entry: compile-time strings, the same table the router is built from. No string field exists. | PoC `rt1-b2-header-as-route` (`.route(header_value)`: trait not implemented for `&str`). Tests `a_typed_event_is_written_in_the_fixed_shape`, `route_templates_build_the_router`. |
| **SF1** no read or idle timeouts | `skeleton/src/net.rs`: `PrivateListener` (axum `Listener`) wraps every connection in `IdleTimeoutIo`, which fails with `TimedOut` after 30 s with no bytes read or written, or 60 s after a request's first byte if no response byte has gone out (more bytes do not extend it, so trickling does not help), and caps open connections at 1024 (tokio `Semaphore`). Values: owner question E0.4-3. hyper's own header timeout cannot be set through `axum::serve` without new direct dependencies (see "Dependencies"). | Tests `a_silent_connection_is_closed_after_the_idle_timeout`, `a_slow_request_head_is_closed_after_the_idle_timeout` (slow-loris), `a_trickled_request_is_closed_after_the_request_timeout`, `connections_over_the_cap_wait_for_a_free_place`, `a_whole_request_is_answered`. |
| **SF2** one failed listener leaves the other running | `serve` uses `tokio::try_join!`: the first error stops both, `run` logs `server failed` and exits with failure, so the orchestrator restarts it. | By construction (`skeleton/src/lib.rs`, `serve`); axum's server does not return an error on its own (it retries accepts), so no test injects one. |
| **SF3** `#[cfg_attr(.., instrument)]` gets past rule 4 | No crate but `zaru-log` can name `tracing`, so `instrument` cannot be reached in any form. | PoC `rv1-sf3-instrument` (unlinked crate `tracing`). Test `only_the_log_crate_reaches_a_logging_crate`. |
| **SF4** u64 fields take any expression (an IPv4 as a count) | No numeric field remains: `CountBucket::of(n)` (6 buckets), `StatusClass::of(code)` (5 classes), `Port` only from a bound listener. | PoCs `rt1-b1-count-as-identifier`, `rt1-b1-status-as-timing`. Test `numbers_are_bucketed_never_written`. |
| **SF5** the target check trusts the name | The layer no longer looks at targets: it writes only the event `Event::emit` placed in its private thread-local, and drops everything else, whatever its target. | Test `events_that_do_not_come_from_emit_are_dropped` (targets `zaru`, `zaru_service::x`, a library's, all dropped and counted). |
| **Note** SBOM covers only `core/` | `.github/workflows/supply-chain.yml` runs its job for `core` and `services` (matrix) and triggers on `services/**`. The reproducibility stub now also remaps the target folder: the first CI run showed `libzaru_service.rlib` differing between the two builds (binary identical), because an rlib records the path of its path dependency's rlib (`zaru-log`); reproduced and fixed locally (two target folders, same hash). | CI run of this push (`sbom and reproducibility (services)`). |
| **Template usability** `run(routes)` helper; name `cargo deny` | `zaru_service::run(router)` holds the whole `main` (panic hook first, level, logging, config, runtime, serve); `main.rs` is one call. README step 4 names `cargo deny --locked check`. | `skeleton/src/main.rs`. |

### Red team 1

| Finding | Fix | Proof |
|---|---|---|
| **B1** identifiers and timing as numeric fields (and `ok` as one bit) | As review SF4. `ok` is removed (nothing used it). | PoCs `rt1-original-module` (the whole PoC module, word for word), `rt1-b1-count-as-identifier`, `rt1-b1-status-as-timing`. |
| **B2** anything as `route` | As review B2. | PoCs `rt1-original-module`, `rt1-b2-header-as-route`. |
| **B3** free text through a re-exported, renamed macro | No crate but `zaru-log` reaches a logging macro (structural, over `cargo tree`); `zaru-log` re-exports nothing from `tracing`; messages are catalog entries, so even a renamed re-export of `zaru_log` cannot carry text. | PoCs `rt1-original-module` (`mod re { pub use tracing::info; }`), `rt1-b3-free-text-message` (renamed re-export of `Event` with `format!`), `rt1-b3-runtime-catalog` (a catalog with run-time entries: "cannot call non-const"). Tests `only_the_log_crate_reaches_a_logging_crate`, `the_log_crate_re_exports_nothing_from_tracing`. |
| **B4** source the lint never scans | Clippy and the type rules apply to every compiled file wherever it lives; the scan skips no directory by name; `#[path]`, `include!` and targets outside the crate's folders are refused. | PoC `rt1-b4-target-dir` (`src/target/mod.rs`, word for word: unlinked crate `tracing`). Tests `the_scan_refuses_what_it_should` (`#[path = "../other/m.rs"]`, dot-folder paths, `cfg_attr` paths, `include!` of a file outside `src`, `//` hidden in a string), `every_source_file_passes_the_scan`, `every_target_is_inside_its_crate`. |
| **B5** a client address without the words the lint looks for | Peer addresses: every accept and peer-address API is refused by clippy; the one accept call (`net.rs`, audited) drops the address and gives axum `NoPeer`. Header names: no longer matter for logs, because a header value cannot be put into an event (B2). | PoCs `rt1-b5-raw-accept` (word for word), `rt1-b5-accept-through-axum`, `rt1-b5-connect-info`, `rt1-b2-header-as-route` (`concat!("x-forwarded", "-for")`). |
| **N1** target prefix is not provenance | As review SF5. | Test `events_that_do_not_come_from_emit_are_dropped`. |
| **N2** `::log::` slips rule 2 | No crate but `zaru-log` has `log` (or any logging crate) in its graph. | PoC `rt1-n2-log-crate`. Test `only_the_log_crate_reaches_a_logging_crate`. |
| **N3** admin address not checked | Kept configurable (a container must widen it), and the service now logs a warning (`admin listener is not on loopback`) when it is not loopback. Who can reach the admin port stays a deployment control (network policy, E15). | `skeleton/src/lib.rs`, `serve`. Recorded, not closed: no code can know the deployment's network. |
| **N4** a service can mount metrics publicly | `admin_router` returns its own type, `AdminRouter`, which `public_router` does not take; `Metrics::render` is private to the skeleton, so no other route can serve the metrics text. | PoCs `rt1-n4-public-metrics` (expected `Router`, found `AdminRouter`), `rt1-n4-render-elsewhere` (`render` is private). |
| **N5** panic hook not pinned; a panic before `init` prints | `set_hook` and `take_hook` are refused outside `zaru-log` (audited spot). `run` installs the hook as its first statement, before the level is read and before the runtime is built; before `init` the hook's event goes nowhere, so nothing is printed. `main` is a plain `fn` (no `#[tokio::main]`, whose runtime start ran before `main`'s body). | PoC `rt1-n5-panic-hook`. Test `the_panic_hook_writes_a_fixed_event`. |
| **N6** ingestion time is still a clock | Recorded, not closed by code: added to owner question E0.4-2 as a note, with the rule that follows (services never log per request). The skeleton writes no line per request. | `docs/owner-queue.md`, E0.4-2. |

## After the first push: automated security review of `d390d7c`

An automated review of the pushed commit raised three points; all three are fixed in the next commit.

| Point | Fix | Proof |
|---|---|---|
| Trickling one byte inside each idle period keeps a request open (slow-loris variant) | The request timeout above: armed by a request's first byte, cleared by the response's first byte, not moved by more bytes. | Test `a_trickled_request_is_closed_after_the_request_timeout`. |
| Forwarding headers: the old lint refused their names; the new rules stop them reaching logs but a service could still read one and store it | `public_router` removes every header that may carry a client address (`Forwarded`, `X-Forwarded-*`, `X-Original-Forwarded-*`, `X-Real-IP`, `True-Client-IP`, `CF-Connecting-IP`, `Fastly-Client-IP`, `X-Client-IP`, `Client-IP`, `X-Cluster-Client-IP`, `X-Envoy-External-Address`, `X-AppEngine-User-IP`, `Via`) before any of the service's handlers or middleware run. | Test `headers_with_a_client_address_never_reach_the_service`. |
| A hand-written `Catalog` with a data-driven `index` and very many entries could encode an identifier in which entry is chosen | A catalog holds at most 32 entries (`MAX_ENTRIES`): `catalog!` refuses more at compile time, and the layer never writes an entry of a larger hand-written catalog. One field carries at most 5 bits; the residual channel over many events is in "Known limits". | Unit test `entries_are_checked` (32 pass, 33 refused). |

## What else changed

- The old lint (`skeleton/tests/log_schema_lint.rs`, 788 lines of word matching) and the field-checking layer (`skeleton/src/logging.rs`, `tests/log_schema.rs`) are removed; `zaru-log` and `log/tests/{events,panic,structure}.rs` replace them.
- The log line shape is flatter: `{"level":"info","message":"listening","component":"public","port":8080}` (no `target`, no `fields` object; status and count are written as their labels). Implementation mechanics inside the specified design; recorded here.
- `ZARU_LOG` accepts `error`, `warn`, `info`, `debug` and `off`; `trace` (no events use it) now makes the service refuse to start, as any unknown value already did.
- The metric `zaru_log_fields_dropped_total` is gone: there are no free fields to drop. `zaru_log_events_dropped_total` stays.
- File writes are refused in services until one is needed: a service that must write files gets an audited module and a reviewed change to `clippy.toml`.

## Dependencies (for owner approval, E0.4-1 and E0.4-3)

- **No new third-party crate.** `Cargo.lock` gains only the workspace's own `zaru-log`; the skeleton's edges to `tracing` and `tracing-subscriber` move to it.
- **Two features of an existing crate:** tokio `time` (the idle timeout) and `sync` (the connection cap). Recorded in E0.4-1 item 1.
- **Not added:** `hyper` and `hyper-util` as direct dependencies (both already in the lock file through axum) would allow hyper's own header-read timeout. Offered as option B of E0.4-3; not taken without approval.

## Known limits (left for each service's review and red team)

- A service chooses which catalog entry to log, so code that picks entries from secret data (`if id & 1 == 1 { A } else { B }`) leaks up to 5 bits per field per event, and more over many events. That needs deliberate misuse; the module doc of `zaru-log` says so.
- The rules cover the log stream (stdout, stderr) and peer addresses. Sending data elsewhere over the network (a service's own outbound calls) is outside the log schema and is each service's review.
- The idle timeout also bounds handler time (30 s with no bytes moving), and the request timeout bounds a whole request until its response starts (60 s).

## What I ran

| Check | Result |
|---|---|
| `cargo fmt --all --check` (toolchain 1.95.0) | clean |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | clean |
| `cargo test --locked --workspace --all-features` | 31 tests pass: log unit 1, events 8, panic 1, structure 9 (the 22 PoCs run inside one), skeleton http 6, net 5, and 1 doc test |
| clippy behaviour, in a throwaway workspace first | `forbid` refuses `#[allow(clippy::disallowed_methods)]` and `#[allow(clippy::style)]` (E0453); `#[allow(warnings)]` does not lower it; disallowed paths fire through renamed imports, trait methods and macros from another crate; an unresolvable path in `clippy.toml` gives a warning (none appears now) |
| `cargo deny` | not installed locally; runs in CI |
| CI on `d390d7c` | 10 of 11 green; `sbom and reproducibility (services)` failed on the rlib path, fixed as above |
| CI on the next commit | see the PR's checks |

## Threat note

An attacker who controls request input wants it in a log line next to a time, to link users (S-9). Before this fix the defence was a list of spellings; every PoC was a new spelling. Now a service has no way to name a logging macro (cargo graph), no event field that holds request data (types), and no handle on the log stream or the peer address (clippy at `forbid`, which source cannot lower). What is left needs deliberate misuse inside an audited crate, or the bit-leak and network limits above, which the per-service review and red team are there to catch.
