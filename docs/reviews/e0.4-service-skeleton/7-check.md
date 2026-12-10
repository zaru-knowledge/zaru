# E0.4 check 7: fix 3 (PR #19, squash of #8)

- **Pull request:** #19, branch `e0.4-service-skeleton-2`, tip `5ad3c14` (one commit on `main` at `9763b99`). Replaces #8 (`e0.4-service-skeleton`, tip `f3224c8`, closed, branch kept).
- **Read against:** [5-review.md](5-review.md) (B1, S1, N1), [5-redteam.md](5-redteam.md) (B1, S1, S2, S3), as mapped in [6-fix-report.md](6-fix-report.md); ADR-0081.
- **Code range checked:** `3bd047e..7033328` (fix 3), in the tree of `5ad3c14`.
- **Date:** 2026-12-10.
- **Verdict: PASS.** Every mapped finding is closed as the fix report says. Every proof of concept (PoC) behaves as stated. My fresh attempt (N1 below) gets the marker out only with a deliberate decoy `main`. ADR-0081 puts that kind of evasion outside the build checks, in the scope of review and red team, and says so in its own text.

## (0) The squash

`e0.4-service-skeleton-2` is one commit, `feat(services): E0.4 service skeleton (squash of #8)`, whose tree is git's merge of `f3224c8` into `origin/main` (`git merge-tree --write-tree origin/main f3224c8`, no conflict). It was squashed because the merge `548b4ff` on #8 kept failing M11 (6-fix-report.md, "CI on the pushed tip").

Proof of "no content change": every path that `git diff f3224c8 5ad3c14` changes has the same blob in `5ad3c14` as in `origin/main`, except `docs/owner-queue.md`. That file is the only one that both `main` and #8 changed since their merge base `b22404e`. In it, the added and removed lines of `git diff f3224c8 5ad3c14` are identical, line for line, to those of `git diff b22404e origin/main` (141 lines). Only the context and hunk offsets differ. The squash therefore adds to #8 only what `main` already has.

## (1) Findings of fix 3

| Finding | Checked | Result |
|---|---|---|
| Review 4 B1: code before `run` | `skeleton/src/lib.rs:376-392`: `run` silences, hardens, installs the panic hook, then calls `start` inside `catch_unwind`. `start` calls `service()` at line 411 and `routes()` at line 433, after all three. `skeleton/src/main.rs` is `zaru_service::run(Router::new, Schema::new)`. `structure.rs:959-1058` (`main_shape_problem`) refuses the review's shapes; its self-test passes (3 good, 12 bad). `structure.rs:1108-1127` pins `run`'s first two statements. | Closed. See N1 for the limit of the shape test. |
| Red team 4 S1: dumpable, core files | `log/src/lib.rs:1078-1118`: `setrlimit(RLIMIT_CORE, 0/0)` and, on Linux, `prctl(PR_SET_DUMPABLE, 0)`. Failure returns exit code 2. It is `run`'s second statement, right after `silence_std_streams`. `run.rs::after_hardening_a_crash_leaves_no_core` passes (macOS here; Linux in CI). | Closed. |
| Red team 4 B1: thread names | `clippy.toml` refuses `std::thread::Builder::name` and tokio `thread_name` / `thread_name_fn`. `lib.rs:450-455` is the one audited spot, with the constant `"zaru-worker"`. The three `rt4-b1-*` PoCs are refused at build time. | Closed. |
| Red team 4 S2: exit status | `clippy.toml` refuses `std::process::exit` and `std::process::abort`. `run` and `start` return only `ExitCode::SUCCESS`, `ExitCode::FAILURE` and `ExitCode::from(2)`, and a main-thread panic becomes `FAILURE` through `catch_unwind` (`lib.rs:390-391`). The `rt4-s2-*` PoCs are refused. | Closed, within `run`. See N1. |
| Red team 4 S3: overclaim | ADR-0081 decision 1, decision 4 and Consequences; the header of `log/src/lib.rs`; the "Nothing on stdout or stderr" bullet in `services/README.md`. Each lists what is covered (fds 0 to 2 after `run` starts, core dumps, `/proc` on Linux) and what is not (thread names and the exit status, which have build checks for accidents; other sockets; `/dev/tty`; catalog choice; argv and env; code before `main`; a non-`run` `main` "which the structure test refuses when it is accidental"). | Closed: the text matches the code. |
| Review 4 S1, N1: sink failures | `log/src/lib.rs:876-899` (`write_line`): a failed or partial write is reported, the layer adds 1 to the drop counter, and the next line starts with a newline. `events.rs::failed_and_partial_sink_writes_are_counted_and_the_stream_resyncs` and `a_resync_newline_that_fails_is_owed_again` pass. | Closed. |

## (2) What I ran

I ran these from `services/` in a copy of the `5ad3c14` tree, with cargo 1.95.0 on macOS:

- `cargo fmt --all --check`: clean.
- `cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings`: clean.
- `cargo test --offline --locked --workspace --all-features --no-fail-fast`: **46 passed, 0 failed** (1 doc example ignored, as in the fix report). Inside the agent sandbox, `sink.rs` fails because sockets are blocked. With the sandbox lifted, it passes, as the fix report notes.
- Every PoC in `log/tests/poc-run/` (14) ran through `structure.rs::the_runtime_guarantee_silences_every_proof_of_concept`, which builds each one with and without the guarantee and requires that it leaks in the control run and is silent with the guarantee. It passed. That covers `rv4-b1-panic-before-run`: in the control run it prints `bad stored record user-7f3a9c` and exits 101; inside `run` it prints nothing and exits 1. The 28 build-time PoCs in `log/tests/poc/` are refused and its control builds (`every_proof_of_concept_is_refused` passed).

## (3) Fresh attempt

### N1 (note, not blocking). A decoy `main` passes the shape test while the real entry point runs first

`main_shape_problem` (`structure.rs:959-1058`) reads only the bin's source file (`structure.rs:1074`) as tokens, and counts `fn main` definitions anywhere in it. A `fn main` inside a module counts. A `main` brought in by `use ... as main` does not. So this `skeleton/src/main.rs` passes:

```rust
use std::process::ExitCode;

use axum::Router;
use zaru_log::Schema;

mod entry {
    pub fn start() -> std::process::ExitCode {
        let id = std::env::args().nth(1).unwrap_or_default();
        assert!(id.is_empty(), "bad stored record {id}");
        super::decoy::main()
    }
}
use entry::start as main;

mod decoy {
    use super::{ExitCode, Router, Schema};

    pub fn main() -> ExitCode {
        zaru_service::run(Router::new, Schema::new)
    }
}

// Keeps both functions live in the test build too.
const _: fn() -> ExitCode = entry::start;
```

With it in place, `cargo fmt --check`, `cargo clippy ... -D warnings` and the whole test suite (46 tests, all 17 structure tests among them) still pass. Running `zaru-skeleton user-7f3a9c` prints `thread 'main' panicked at skeleton/src/main.rs:14:9: bad stored record user-7f3a9c` on stderr and exits **101**. So the marker reaches stderr, and the exit status is outside 0, 1 and 2. Without the `const _` line, clippy fails on `dead_code` in the bin's test build, and only that stops it.

**Why it does not block:** the PoC takes three constructs, none of which appears by accident: a decoy `fn main` in a module, a renamed import as the entry point, and a `const _` to keep the decoy alive. ADR-0081 decision 2 puts deliberate evasion of the build checks in the scope of review and red team ("the checks do not grow one rule per trick"). Its Consequences list "a `main` that is not the one `run` call, which the structure test refuses when it is accidental" among what the guarantee does not cover. The design is honest about this limit, and the PoC stays inside it. The plain accidental forms are refused: an imported `main` with no `fn main` in the file (0 definitions), and code before `run` in a real `main`.

**Optional hardening, if god or the owner wants the shape test to hold against this too:** compare the whole token stream of each bin file with the template (only `use` items, then exactly `fn main() -> ExitCode { zaru_service::run(<closure or path>, <closure or path>) }`, with no other item and no `mod`). Then a decoy has nowhere to go. That would be a protected-path change to `structure.rs`, with this PoC as its regression test.

The other channels the brief names (the sink, thread names, core files) had no fresh way in that I could find. The sink accepts only lines that pass `validate`, the thread name APIs are refused, and the core limit is 0 before any service code runs.

## (4) CI

The required checks on #19 are listed in the merge record on the PR.
