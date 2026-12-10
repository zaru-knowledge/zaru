# ADR-0081: Service logs: a runtime guarantee, and build checks for accidents only

- **Status:** Proposed. A record of implementation mechanics: Accepted when its pull request (PR #8) merges ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-10
- **Source:** task E0.4, fix 2 ([reviews/e0.4-service-skeleton/4-fix-report.md](../reviews/e0.4-service-skeleton/4-fix-report.md)), after review 3 and red team 3. Direction from the orchestrator under D-028 (implementation mechanics); the requirement is unchanged: no identifiers, free text or per-user timing in logs (threat model S-9; D-003; the owner-approved privacy defaults on HAG-80).

## Context

The services must never log identifiers, pseudonyms, nullifiers, IP addresses or per-user timing (`CLAUDE.md`, Non-negotiables). Fix 1 enforced this with typed log events plus build checks: clippy rules at `forbid` and structure tests. Each of three review rounds then found a new way past the build checks: tokio's stdout, a commented-out rule, a macro-built `allow`, `cfg(not(clippy))`, `fn r#main`, a crate outside the workspace, std's own abort messages. Every fix added a rule for one trick, and the next round found another. A list of forbidden spellings cannot be complete, because Rust offers more ways to reach a file descriptor than any list names.

## Decision

The guarantee moves from the build to run time, and the build checks get a narrower, stated job. Decided by the orchestrator as implementation mechanics (D-028).

1. **Runtime guarantee (primary).** The first act of every service's `main`, through `zaru_service::run` and before the async runtime or any other code runs, is `zaru_log::silence_std_streams`: file descriptors 0, 1 and 2 are pointed at `/dev/null` with `dup2`. Whatever any code, a dependency, std itself or a child process writes to stdin, stdout or stderr afterwards goes nowhere. `zaru-log` is the only writer of logs, to one dedicated sink: the Unix stream socket named by `ZARU_LOG_SOCKET`. Every line has a strict shape built only from catalog values, and `zaru_log::Schema::validate` refuses any line that does not match exactly. `zaru-log` checks each line before writing it, and the log collector runs the same check, so free text cannot reach the log store even if code writes to the sink directly.
2. **Scope of the build checks.** The clippy rules and `services/log/tests/structure.rs` exist to catch **accidental** leaks early and cheaply, by class: a `println!` left in, a dependency feature that brings stdout, a path dependency, a rule dropped from `clippy.toml`. **Deliberate** evasion inside Zaru's own code (cfg tricks, raw identifiers, macro-built allows, hand-written `unsafe`, encoding data in which catalog entry is chosen) is caught by the protected-path review and red team that every change to `services/` gets, and its output is contained by the runtime guarantee. The checks do not grow one rule per trick.
3. **Class checks that stay.** They are read from parsed data, not text: the tokio feature allow-list, path dependencies, `[patch]` and build-dependencies from `cargo metadata` JSON; the full clippy rule set and every member's `[lints]` from TOML. The token scan refuses `cfg(clippy)` and `cfg(not(clippy))`. `Catalog` is sealed, and `Port` comes only from the configured listeners.

## Consequences

- A service needs a log collector listening on `ZARU_LOG_SOCKET`. Without one it exits with code 2 and prints nothing, unless `ZARU_LOG=off`. The deployment (E15.x) provides the collector and runs `Schema::validate` on every line it receives. Until it exists, the in-process check is the only one.
- `zaru-log` has one audited `unsafe` block (the `dup2` call) and a direct dependency on `libc 0.2.191`. That version was already in the graph through tokio and was approved with ADR-0079; it is listed for the owner in owner-queue entry E0.4-1.
- What the runtime guarantee does not cover, and what is therefore left to review: data sent elsewhere over the network or to another local socket (syslog's `/dev/log`, the journald socket); a write to the controlling terminal (`/dev/tty`, absent in a container); data encoded in which catalog entries a service logs (about 26 bits per event at most; `zaru-log` docs); and a `main` that does not call `zaru_service::run`. The structure test refuses that last one when it is accidental: every binary must call `run`, and `run` must silence the streams first.
- Per-request timing from the collector's arrival stamps (red team 3, N2) is not a build or runtime check. It is recorded under owner question E0.4-2, and the rule for services is "never log once per request".
- Every review and red team of a service reads this record, so that its findings are measured against the guarantee as it now stands. This record does not change the merge policy in `CLAUDE.md`.
