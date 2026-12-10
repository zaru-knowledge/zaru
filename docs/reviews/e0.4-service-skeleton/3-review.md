# Review 2: service skeleton, fix 1 (PR #8, task E0.4)

Second independent review, by worker-zaru-e04-review2 (a temp), on 2026-12-10. It covers `e0.4-service-skeleton` at tip `4f4ac21`: the fix range `0156854..4f4ac21` (commits `d390d7c` and `4f4ac21`) and the whole new crate `services/log`. I read it against `1-review.md`, `1-redteam.md` and `2-fix-report.md`, `CLAUDE.md`, and `docs/decisions.md` D-003, D-028 and D-038 (D-038 puts third-party dependencies inside the threat model). The brief asked three questions. Is every finding closed by class? Does each of the 22 proof-of-concept (PoC) fixtures fail for the stated reason? Can the `cargo tree`, clippy-forbid and full-file scan tests be skipped or weakened?

## Verdict: FAIL (narrow)

The redesign is the right one, and most of it holds. Logging now goes through one crate. Events are typed. Clippy runs at `forbid`. Every PoC fails for the reason it states, and it starts to build as soon as its one rule is removed. Two findings still block the merge:

- **B1.** Review 1's B1 class, a second handle on the log stream, is closed for `std` but not for tokio. An ordinary async service gets `tokio::io::stdout()` and passes everything.
- **B2.** The tests that guard against weakening match text. A rule commented out of `clippy.toml`, or a `[lints]` line that exists only as a comment, passes every test. So does an `allow` built by a macro. The fix report says the tests catch this.

Both fixes are small and stay inside the design that fix 1 chose.

## What I ran

| Check | Result |
|---|---|
| `cargo test --locked --workspace --all-features` (cargo 1.95.0, clippy 0.1.95) | 31 pass: log unit 1, events 8, panic 1, structure 9, http 6, net 5, doc 1 |
| PR #8 check runs at `4f4ac21` (GitHub API) | all 11 green, including `rust (services)` and `sbom and reproducibility (services)` |
| Each of the 22 PoCs, built alone in a copy of the harness workspace, full stderr read | each fails with exactly the expected error and no other (`rt1-original-module` has 3 errors, all for `tracing`); the control builds |
| Mutation: each clippy-based PoC with only its own rule deleted from `clippy.toml` | all 9 then build; `lint-allow-override` builds once `forbid` becomes `deny`. Each one fails because of its rule, not because of the harness |
| 13 probes of my own (throwaway, not committed), in the PoC harness and in a copy of `services/` with a new member crate | 7 get through: B1 (4), B2 (2 chains), S1 (2), S2 (1). The rest are refused (listed under "What held") |

## Blocking findings

### B1. tokio's stdout, stderr, child process and file APIs are not refused

`services/clippy.toml:30-71` refuses only the `std` paths onto the log stream (`std::io::stdout`, `stderr`, `Command::new`, `File`/`OpenOptions`/`fs::write`). tokio offers the same handles behind its features `io-std`, `process` and `fs`. A service turns them on in its own `Cargo.toml` (`tokio = { workspace = true, features = ["io-std", "io-util"] }`); the compiler error for a missing feature tells the developer to do exactly that. No new crate enters the graph. tokio's code is not linted, and inside it calls `std::io::stdout()`. I added a member crate `svc` to a copy of `services/` with:

```rust
let _ = tokio::io::stdout().write_all(ip.as_bytes()).await;
let _ = tokio::io::stderr().write_all(ip.as_bytes()).await;
let _ = tokio::process::Command::new("echo").arg(ip).status().await;
let _ = tokio::fs::write("/dev/stdout", ip).await;
```

`cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` was clean. The 9 structure tests passed once I added `svc` to the members string the PoC harness expects (see S3). This is review 1's B1 again: "the obvious next way to print is not covered". It needs no adversary, only an async service that wants to print. The fix report says the class is closed ("Handles on the log stream are refused by clippy at `forbid`").

**Fix (class level):** add `tokio::io::stdout`, `tokio::io::stderr`, `tokio::io::Stdout`, `tokio::io::Stderr`, `tokio::process::Command::new`, `tokio::fs::File::create`, `tokio::fs::File::create_new`, `tokio::fs::OpenOptions::open` and `tokio::fs::write` / `copy` to `clippy.toml`, with a PoC for each. A path in `clippy.toml` that does not resolve only warns, so an entry for a feature that is turned off is harmless. Better still, close the source: have `structure.rs` refuse any member that sets features on a workspace dependency beyond the root's list, or refuse the tokio features `io-std`, `process` and `fs` outright. Under D-038 every dependency's API that reaches the log stream is in scope, so the rule should not depend on someone having listed it.

### B2. The guards against weakening match text, so commented or macro-built configuration passes

The brief asks whether the guards can be weakened. They can, in three ways. Each passed `cargo clippy -D warnings` and all 9 structure tests in my copy of `services/`:

1. **A rule commented out of `clippy.toml`.** `the_lint_config_holds_every_rule_and_nothing_overrides_it` (`services/log/tests/structure.rs:298-302`) checks that the file *contains* `path = "<rule>"`. A TOML comment `#    { path = "std::eprintln", ... }` contains it. With `std::eprintln` and `std::fs::write` commented out, `eprintln!("{ip}")` and `std::fs::write("/dev/stderr", ip)` in a service passed. Only the 9 rules that have a PoC are guarded a second time.
2. **Rules the guard does not list.** `REQUIRED_RULES` (`structure.rs:68-97`) holds 28 of the 38 entries in `clippy.toml`. These 10 can be deleted with every test still green: `std::fs::File::create_new`, `std::io::StdoutLock`, `std::io::StderrLock`, tokio `UdpSocket::{try_recv_from, poll_recv_from, peek_from, poll_peek_from, peer_addr}`, and std `UdpSocket::{peek_from, peer_addr}`.
3. **A service that opts out of the workspace lints.** `every_crate_but_the_audited_two_forbids_the_rules` (`structure.rs:261-264`) squashes the member's `Cargo.toml` and checks that it contains `[lints]workspace=true`. A comment `# [lints] workspace = true` satisfies it. The crate then has the lints at their default level, `warn`. `allows_are_only_at_the_audited_spots` (`structure.rs:366`, `:376`) counts the literal text `clippy::disallowed_`, so an allow built by a macro is not counted:

   ```rust
   macro_rules! quiet { ($lint:ident, $item:item) => { #[allow(clippy::$lint)] $item }; }
   quiet!(disallowed_methods, pub fn leak(ip: &str) {
       use std::io::Write;
       let _ = writeln!(std::io::stdout(), "{ip}");
   });
   ```

   That is review 1's B1 PoC, word for word, and it passed clippy and all 9 structure tests. With a real `[lints] workspace = true` the same code is refused (E0453).

Chains 1 and 3 take deliberate edits, and `clippy.toml` is a protected path. These tests exist so that a reviewer does not have to spot such an edit. The fix report says they do the job: "It also fails if `clippy.toml` loses a rule … or if a member does not use `[lints] workspace = true`" (`2-fix-report.md:11`). The brief makes "cannot be weakened" an acceptance point, so I count this as blocking.

**Fix:**
- Strip TOML comments before matching, and compare the full set of `path = ` entries in `clippy.toml` with `REQUIRED_RULES`, both ways, so that every rule is listed and guarded.
- Read each member's `[lints]` table structurally: no comments, the table header on its own line, `workspace = true` under it.
- Count allows on the tokenised source (the scan's tokeniser already exists). Refuse any `allow`, `expect` or `warn` whose lint path names `disallowed_`, contains a `$` metavariable, or names a clippy group, outside the audited spots.

## Should fix (not blocking)

**S1. The bit-leak limit is understated: `Port` carries 16 bits, and one event about 40.** `Port::of_listener` (`services/log/src/lib.rs:356-367`) says that "a client's port (or any other number) cannot be logged as a port". But `TcpListener::bind(("127.0.0.1", secret))` followed by `Port::of_listener` logs any `u16`. Probe P7 passed clippy. A hand-written `Catalog` whose `index` comes from data (probe P8) can carry 5 bits in each of message, component, error kind and route. Add status and count, and one event carries about 40 bits: a whole IPv4 address in one line. The known-limit text (`lib.rs:43-49`, and `2-fix-report.md` "Known limits") says "a few bits per field: at most 5". Both need deliberate misuse, so this is not blocking. The fix:
- Make the limit text accurate.
- Seal `Catalog` so that only `catalog!` implements it. For example, a hidden supertrait whose only impl comes from the macro, plus a check in `structure.rs` that refuses a hand-written `impl ... Catalog`.
- Take `Port` from the configured listen address rather than from any listener.

**S2. The tokio UDP peer-address list is incomplete.** `tokio::net::UdpSocket::peek_sender`, `try_peek_sender`, `poll_peek_sender` and `try_peek_from` return the sender's address and are not in `clippy.toml:30-63`. Probe P6 passed. The `net` feature, which gives them, is already on. The fix report says "every way to … read a peer address" is refused. Add them, and guard them under B2.

**S3. Adding any service breaks the PoC test.** `every_proof_of_concept_is_refused` replaces the exact text `members = ["log", "skeleton"]` (`structure.rs:600-613`). With a third member it fails with "workspace members moved". That is fail-closed, but the first real service has to edit this protected test before CI goes green, and the template README does not say so. Rewrite the `members` line by parsing it, or build the harness `Cargo.toml` from `[workspace.dependencies]` and `[workspace.lints]` alone.

**S4. The re-export check reads one line at a time.** `the_log_crate_re_exports_nothing_from_tracing` (`structure.rs:166-180`) needs `pub`, ` use ` and `tracing` on one line. `pub use\n    tracing::info;` passes. It is limited to the audited crate, so it is low risk, but use the tokeniser here too.

## Notes (no action needed for E0.4)

- **Other host log channels.** `std::os::unix::net::UnixDatagram::send_to(.., "/dev/log")` (syslog) passed clippy (probe P11). The fix report's known limit covers "sending data elsewhere over the network". Name local log sockets (`/dev/log`, the journald socket) there as well, so each service's review looks for them.
- **The header strip is a list of names** (`services/skeleton/src/lib.rs:163-185`). That is fine as defence in depth: the types already keep a header value out of any log event, and storing one is each service's review. A service that wraps the returned router in its own outer `.layer` runs before the strip. One line in the README would say so.
- **The proc-macro route is closed.** A workspace proc macro that expands to `std::io::stdout()` is refused by clippy (probe P9), as the fix report says.
- **An uppercase lint name does not get past the allow scan:** `#[allow(clippy::DISALLOWED_METHODS)]` is an unknown lint, and the rule still fires (probe P10).

## Findings of round 1, by class

| Finding | Closed? | Evidence |
|---|---|---|
| Review B1 (stdout/stderr) | **std yes, tokio no** | std: 6 PoCs plus mutation. tokio: B1 above |
| Review B2 / red team B2 (`route`) | yes | `RouteTemplate` is a catalog type; PoC `rt1-b2-header-as-route` fails with E0277 only |
| Review SF1 (timeouts) | yes, values pending E0.4-3 | `net.rs` idle, request and cap; 5 tests; owner question E0.4-3 present |
| Review SF2 (`try_join!`) | yes | `skeleton/src/lib.rs:309` |
| Review SF3 / red team B3 / N2 (other logging paths) | yes | `cargo tree` check sees `tracing` in its control run; PoCs fail with "unlinked crate" |
| Review SF4 / red team B1 (numeric fields) | yes for counts and status; **port no** | `CountBucket`, `StatusClass`; `Port`: S1 |
| Review SF5 / red team N1 (target trust) | yes | layer writes only the `PENDING` event (`log/src/lib.rs:561-581`); test drops other targets |
| Red team B4 (unscanned source) | yes | clippy lints every compiled file; scan refuses `#[path]`, `include!`; targets inside crate |
| Red team B5 (peer address) | TCP yes; **UDP partly** | 3 PoCs plus mutation; S2 |
| Red team N3 (admin address) | recorded | warning event; deployment control |
| Red team N4 (public metrics) | yes | `AdminRouter` type, private `render`; 2 PoCs |
| Red team N5 (panic hook) | yes | `set_hook` refused; `run` installs the hook first; PoC plus mutation |
| Red team N6 (ingestion clock) | recorded | owner-queue E0.4-2 note |
| Note: SBOM for `services/` | yes | `supply-chain.yml` matrix; check green at tip |

## Can the three guards be skipped?

- **Skipped: no.** CI runs `cargo test --locked --workspace --all-features` (`.github/workflows/rust.yml:151`) with no filter and no `#[ignore]`. The PoC harness clears `RUSTFLAGS`. A missing clippy, or a harness that cannot build, fails closed: the expected strings are not found, and the control must build.
- **Weakened: yes,** by the text matches in B2 and the gaps in S2 and S4.

## Threat note

An attacker who controls request input wants it in a log line next to a time, to link users (S-9). Fix 1 moved the defence from spellings to structure, and for `std` and `tracing` that holds. B1 shows the structure still rests on a list of paths, and one dependency already in the graph offers a second set of paths. B2 shows that the tests meant to stop the list from shrinking can be satisfied by a comment. Closing both makes the rule "no handle on the log stream outside `zaru-log`" hold whatever the source says. What remains (S1, and the notes) needs deliberate misuse, which each service's review and red team are there to catch.
