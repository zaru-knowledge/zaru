# Fix report 2: service skeleton (PR #8, task E0.4)

Fix 2 by worker-zaru-e04-fix2 (a temp), 2026-12-10, on `e0.4-service-skeleton`. Base: tip `4f4ac21`, with review 3 (`3-review.md`, commit `27010b2`), red team 3 (`3-redteam.md`, commit `573d98c`) and `origin/main` merged in first.

## Approach: guarantee at run time, build checks for accidents

Three rounds of lint patches each leaked again, so, as god directed under D-028 (implementation mechanics; the requirement, no identifiers or free text in logs, is unchanged), the guarantee moves to run time. The scope is written in [ADR-0081](../../adr/0081-service-log-guarantee-and-check-scope.md).

- **(a) Runtime guarantee.** `zaru_service::run`'s first statement is `zaru_log::silence_std_streams()`. Before the runtime or any other code runs, it points file descriptors 0, 1 and 2 at `/dev/null` with `libc::dup2`. This is the one audited `unsafe` block, in `services/log/src/lib.rs`. `zaru-log` writes log lines only to the Unix stream socket named by `ZARU_LOG_SOCKET`. Without that socket the service exits with code 2, unless `ZARU_LOG=off`. Every line must pass `zaru_log::Schema::validate`. That is a strict grammar: fixed keys in a fixed order, every string an entry of a catalog the service declared, and ports only the configured ones. The layer runs it before each write, and the collector runs it on what arrives. Each service passes its schema to `run(routes, schema)`.
- **(b) Class checks.** These are cheap, and they read parsed data, not text (`services/log/tests/structure.rs`). The parsers are written for the test, so no new crate enters the graph.
- **(c) ADR scope.** Deliberate evasion inside Zaru's own code is for the protected review, and the runtime guarantee contains its output. No rule is added for one trick.

**Proof for (a).** The test `the_runtime_guarantee_silences_every_proof_of_concept` builds every review and red-team PoC that printed an identifier (`services/log/tests/poc-run/`, 14 binaries) with plain `cargo build`, with no lints, in a copy of the workspace. Each binary first does what `run` does: it silences the streams, then starts logging to the sink. The test runs each binary twice:

- **Control** (`POC_CONTROL=1`, silencing skipped). The marker (`user-7f3a9c`, or `8338076` for the allocation size) must appear on stdout, stderr, the stdin socket or the sink. It does for all 14, so each PoC really leaks.
- **Guarantee on.** stdout, stderr and the stdin socket must be empty. No line that passes the schema may contain the marker, and the PoC's one legitimate line must arrive. All 14 pass.

`skeleton/tests/run.rs` runs the real `zaru-skeleton` binary. Its only output is two schema lines on the sink, and nothing on stdout or stderr. Without a sink it exits with code 2 and prints nothing.

## Findings and where each is closed

"Test" names a test in `services/`. "Runtime PoC" names a file in `services/log/tests/poc-run/`, which the test above runs. "Clippy PoC" names a file in `services/log/tests/poc/`.

### Review 3

| Finding | Closed by | Test |
|---|---|---|
| **B1** tokio `io-std`, `process`, `fs` | (b) tokio's resolved features must be exactly `TOKIO_FEATURES`, read from `cargo metadata`. `io-std`, `io-util`, `process` and `fs` are not on the list. (a) contains anything that gets past. | `the_dependency_graph_holds_only_members_and_crates_io`; `the_graph_check_refuses_each_class` (a member that turns on `io-std`, `process` and `fs` is refused, each by name); runtime PoC `rv3-b1-tokio-io` |
| **B2.1** a rule commented out of `clippy.toml` | (b) `clippy.toml` is parsed as TOML, so a comment is not a rule. Its rules are compared with `EXPECTED_RULES` both ways, and any key that is not a rule list is refused (for example `allow-print-in-tests`). | `the_lint_config_holds_exactly_the_expected_rules` (a mutation that comments out `std::eprintln` fails; so does an added config key); `the_parsers_read_what_they_should` |
| **B2.2** 10 rules nobody guarded | (b) `EXPECTED_RULES` is the full list: 42 rules, including the 4 added for S2. | same |
| **B2.3** `# [lints] workspace = true` as a comment; a macro-built `allow` | (b) Each member's `[lints]` is parsed and must equal `{ workspace = true }` exactly. The audited crates must have their exact tables, and `[workspace.lints]` must be exact. The macro-built allow is deliberate: (c), and (a) contains it. | `every_crate_but_the_audited_two_forbids_the_rules`; `the_parsers_read_what_they_should` (a commented key is absent); runtime PoC `rv3-b2-macro-allow` (review 3's PoC word for word) |
| **S1** `Port` from any listener; hand-written `Catalog` | (b) `Catalog` is sealed with a hidden supertrait `__private::Sealed` that only `catalog!` implements. The scan refuses any other mention of `__private` and any hand-written `impl .. Catalog for`. `Port::of_listener` now returns `Option`, and gives `Some` only for a port in the configured set. `init` fixes that set once, from the schema, and `run` takes it from `ZARU_LISTEN` and `ZARU_ADMIN_LISTEN`. (a) The schema refuses a port that is not configured. The known-limit text now gives about 26 bits per event (`log/src/lib.rs`). | clippy PoC `rv3-s1-hand-written-catalog` (``Sealed` is not satisfied``); `the_scan_refuses_what_it_should`; `lines_reach_the_sink_and_only_configured_ports_are_logged` (a listener bound from data gives `None`; `init` cannot run twice); `the_schema_refuses_free_text_and_anything_out_of_shape` |
| **S2** tokio UDP `peek_sender`, `try_peek_sender`, `poll_peek_sender`, `try_peek_from` | (b) Added to `clippy.toml` and to `EXPECTED_RULES`. | `the_lint_config_holds_exactly_the_expected_rules` |
| **S3** a new member breaks the PoC harness | (b) `harness()` copies `services/` (manifest, lock file, `clippy.toml` and every member crate). It reads the members from the parsed manifest and appends the extra ones. An unknown `[workspace]` key fails loudly. | `the_harness_copies_any_members` (two extra members); used by the clippy PoC, graph and runtime tests |
| **S4** the re-export check reads one line | (b) It now runs on the token stream: `pub` and an optional `(crate)`, then `use` or `extern`, then `tracing`, before the `;`. | `the_log_crate_re_exports_nothing_from_tracing` (`pub use\n tracing::info;` is refused) |
| **Note** syslog `/dev/log`, journald socket | (c) Named in ADR-0081 as a channel the runtime guarantee does not cover; each service's review looks for it. | none: review scope |
| **Note** header strip is a list | (c) Defence in depth; unchanged. | existing `http.rs` tests |
| **Note** proc macro; uppercase lint name | No change needed; both are already refused (review 3). | existing clippy PoCs |

### Red team 3

| Finding | Closed by | Test |
|---|---|---|
| **B1** `#[cfg(not(clippy))]` | (b) The token scan refuses `clippy` inside any `cfg(..)`, `cfg!(..)` or `cfg_attr` predicate (not a lint path such as `allow(clippy::x)`). (a) contains anything that gets past. | `the_scan_refuses_what_it_should` (six forms); `every_source_file_passes_the_scan`; runtime PoC `rt3-b1-cfg-not-clippy` |
| **B2** `fn r#main`, `use entry::start as main` returning `Result` | (a) std's `Error: ..` goes to `/dev/null`. (b) Every binary target, from `cargo metadata`, must call `zaru_service::run` (a token check), and `run`'s first statement must be the silencing call. A `main` of its own that skips `run` is refused when it is accidental. The raw-identifier spelling is (c). | runtime PoCs `rt3-b2-raw-main`, `rt3-b2-imported-main`; `every_binary_starts_through_run_and_run_silences_first` |
| **B3** path dependency outside `services/`; `[patch]`; build-dependency | (b) From `cargo metadata` JSON, every package must be a workspace member under `services/` or come from crates.io. Members may have no path dependency outside `services/`, no build-dependency and no build script. The root manifest (parsed) may have no `[patch]` or `[replace]`. (a) contains the output. | `the_dependency_graph_holds_only_members_and_crates_io`; `the_graph_check_refuses_each_class` (an outside path crate, a `[patch.crates-io]` to a local fork, a build-dependency and a `build.rs`, each refused, plus a control that passes); runtime PoC `rt3-b3-outside-crate` |
| **S1** `handle_alloc_error` size; a stack overflow in a thread named from data | (a) std writes both to fd 2, which is now `/dev/null`. No clippy rule is added. | runtime PoCs `rt3-s1-alloc-error`, `rt3-s1-stack-overflow` |
| **S2** a copy of stdin's fd as a writer | (a) fd 0 is silenced too (opened read-write on `/dev/null`), so the copy writes nowhere. The test gives the child a socket as stdin, which is the red team's case. | runtime PoC `rt3-s2-stdin-fd` |
| **S3** `#[allow(clippy::r#disallowed_macros)]` in an audited crate | (c) A raw-identifier spelling is deliberate, and (a) contains its output. The audited crates are protected paths. | runtime PoC `rv3-b2-macro-allow` (the raw-identifier allow is its second function) |
| **N1** the harness edits the members string | (b) As review 3, S3. | `the_harness_copies_any_members` |
| **N2** collector arrival stamps time a per-request log line | Owner-queue note under E0.4-2, as god directed. No code change. `services/README.md` states the rule "never log once per request". | none: owner question |
| **N3** clippy lints `build.rs`, so no service can have one | (b) A build script, or a build-dependency, in a member is now refused outright. When a service needs one, it needs an owner decision. | `the_graph_check_refuses_each_class` |
| **A3** (= review 3, B1) and **A8** (= review 3, S1) | As above. | as above |

### Earlier PoCs, run again at run time

The runtime PoCs also cover the earlier rounds' printing PoCs:

- `rv1-b1-println`: `println!`, `eprintln!`, `print!`, `eprint!` and `dbg!`.
- `rv1-b1-handles`: `stdout().lock()`, a renamed `stderr`, and `fs::write` to `/dev/stdout` and `/dev/stderr`.
- `rv1-b1-child-process`: a shell that echoes to both streams.
- `rt1-n5-panic-hook`: a panic hook of the service's own that prints the payload.
- `rv3-n1-syslog-and-sink`: free text written to the sink directly, as a bare line and dressed as a log line. The schema refuses all three lines it writes.

The 23 clippy PoCs (22 earlier, plus `rv3-s1-hand-written-catalog`) still fail for their stated reason, and the control still builds.

## Other changes

- `zaru-log`:
  - `init(max, sink, schema, drops)` replaces `init(max, drops)`. The stdout handle `log_stream` is gone, so the audited spots in `lib.rs` are now the panic hook and the `/dev/null` open.
  - `unsafe_code` is at `deny` in `zaru-log` only. It is allowed at one spot, and `allows_are_only_at_the_audited_spots` counts it (`UNSAFE_SPOTS`).
  - `sink_from_env`, `connect_sink`, `no_sink`, `Schema`, `SchemaError` and `SilenceError` are new.
  - The layer drops, and counts, any line the schema refuses. So an event from a catalog the service did not list is dropped (`an_event_from_an_undeclared_catalog_is_dropped`).
- The skeleton: `run(routes, schema)`, `schema(&Config, Schema)`, and `Config: Default`. `serve` logs a listener's port only when it is a configured, non-zero port.
- Dependency: `libc =0.2.191`, default features off, as a direct dependency of `zaru-log`. It was already in the lock file through tokio and was approved with ADR-0079. The lock file gains one dependency line and no crate. Recorded in owner-queue E0.4-1. No other crate is added.
- `services/README.md` and `clippy.toml`'s header describe the runtime guarantee and the scope.

## Choices made as mechanics (for review)

- **The sink is a Unix stream socket path** (`ZARU_LOG_SOCKET`), not an inherited fd. Connecting to a path needs no `unsafe`, while taking an fd number would need a second `unsafe` (`OwnedFd::from_raw_fd`). Tests can also stand up the socket with `std` alone.
- **No sink means no start** (exit code 2), unless `ZARU_LOG=off`. This fails closed: a service never runs with its logs going somewhere unintended.
- **fd 0 is silenced as well as 1 and 2.** This closes red team 3's S2, and a service has no reason to read stdin.
- **Sink writes time out after 1 s** (`set_write_timeout`). A stalled collector loses lines instead of blocking request threads. Lost lines are not counted.

## What I ran

All with cargo 1.95.0 and clippy 0.1.95, from `services/`:

- `cargo fmt --all --check`: clean.
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`: clean.
- `cargo test --locked --workspace --all-features`: all suites pass, 43 tests in all:
  - log unit 1, events 9, panic 1, sink 1, structure 17;
  - skeleton http 6, net 5, run 2;
  - doc 1.

Local runs that bind Unix sockets needed the agent sandbox lifted for that command (the sandbox refuses `bind` on a socket). CI runners have no such limit. The CI result for the pushed tip is in the PR's checks.

## Threat note

An attacker who controls request input wants it in a log line next to a time, to link users (S-9). The build checks could always be talked past by code written to do it. After this fix that no longer matters for the standard streams: they lead nowhere from the first instruction of `main`. The only route to the log store is the sink, and the collector stores a line only if it has the fixed shape and holds only the service's compile-time catalog values. What is left is in ADR-0081 and is review scope:

- other sockets and the network;
- choosing catalog entries from secret data, about 26 bits per event at most;
- a `main` that deliberately skips `run`;
- per-request timing from arrival stamps (owner question E0.4-2).
