# Review 4 (second review of fix 2): service skeleton (PR #8, task E0.4)

Reviewer: worker-zaru-e04-review4 (a temp), 2026-12-10. Tip `3bd047e`; fix range `4f4ac21..3bd047e` (the code change is `3bd047e`; the rest is merges). Measured against `3-review.md`, `3-redteam.md`, `4-fix-report.md` and ADR-0081. Scope per ADR-0081: deliberate evasion inside Zaru's own code is out of scope unless it defeats the runtime guarantee or the schema. Thread names, core dumps and exit codes are left to red team 4 and not re-proved here.

## Verdict: FAIL (one blocker, narrow)

- **B1.** `silence_std_streams` does not run before every other code in a binary. Anything `main` evaluates before entering `run`, including `run`'s own arguments, runs with the original stdout and stderr. A panic there prints its payload. Every build check passes on such a `main`. Reproduced below.

Everything else holds: every finding of review 3 and red team 3 maps to (a), (b) or (c) with a working test; `Schema::validate` is a strict whole-line grammar; and three of the four flagged mechanics choices are sound as they stand. The fourth (the 1 s timeout) is sound, with one should-fix about counting.

## What I ran

From `services/` at `3bd047e` (an exported copy of the tree), cargo 1.95.0:

- `cargo fmt --all --check`: clean.
- `cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings`: clean.
- `cargo test --offline --locked --workspace --all-features`: all pass, 43 tests (log unit 1, events 9, panic 1, sink 1, structure 17; skeleton http 6, net 5, run 2; doc 1). Matches the fix report. The socket tests needed the agent sandbox lifted, as the report says.
- The B1 proof of concept below.

## Blocking

### B1. Code that `main` runs before `run` is not silenced, and the check does not see it

`services/skeleton/src/lib.rs:355-358`: the silencing is `run`'s first statement, so it runs only once `run` is entered. Rust evaluates `run`'s arguments first, and `main` may run any statements before the call. The binary check, `calls_run` (`services/log/tests/structure.rs:946-951`), only asks whether the token sequence `zaru_service :: run (` appears anywhere in the binary's source file. It does not ask that the call be `main`'s first act, or that its arguments do nothing.

Proof of concept: `services/skeleton/src/main.rs` replaced with

```rust
fn routes() -> Router {
    let id = std::env::var("POC_STORED").unwrap_or_default();
    assert!(id.is_empty(), "bad stored record {id}");
    Router::new()
}

fn main() -> ExitCode {
    zaru_service::run(routes(), Schema::new())
}
```

Results:

- `cargo clippy -p zaru-service-skeleton --all-targets -- -D warnings`: clean (`assert!` and `panic!` are not refused, rightly).
- `every_binary_starts_through_run_and_run_silences_first`: passes.
- `POC_STORED=user-7f3a9c target/debug/zaru-skeleton` prints to stderr: `thread 'main' (…) panicked at skeleton/src/main.rs:12:5: bad stored record user-7f3a9c`, exit 101. The `zaru_log` panic hook is not installed yet either, so std's default hook writes the payload and location.

Why this is a blocker and in scope: this is the accident class, not deliberate evasion. Building the router in a helper (`run(routes(&state), schema())`) is how a real service will write `main`, and an `expect` or `assert!` on loaded state there is ordinary code. ADR-0081, decision 1, says the silencing is "the first act of every service's `main` … before the async runtime or any other code runs", and the fix report says the structure test enforces this for accidents. Neither holds. No request data exists before `run`, but a service that loads stored records or keys while building its routes can print them.

The runtime PoC harness does not catch this because `poc-run/lib.rs.txt`'s `start()` silences first by construction; it models `run`, not what a `main` does before calling it.

Fix direction (implementer's choice; mechanics under ADR-0081):

1. Make `run` take what it needs as code, not as built values: for example `run(routes: impl FnOnce() -> Router, service: impl FnOnce() -> Schema)`, called after silencing and after the panic hook is installed. And
2. Tighten the class check to the shape it claims: each binary's `main` body is exactly one call `zaru_service::run(..)` whose arguments are paths or closures, with nothing before it. And
3. Add the PoC above as a runtime PoC (control leaks; with the fix, nothing on the streams).

## Should fix

**S1. Failed sink writes are not counted.** `services/log/src/lib.rs:872` drops the result of `write_all`; the fix report says so ("Lost lines are not counted"). With a 1 s timeout (`lib.rs:938`) and no reconnect, a collector that stalls or restarts makes the service lose every later line, silently, until it restarts, and the metric that would show it (`DropCounter`) stays flat. Count a failed write in `drops` (one line). Reconnecting can wait for the collector task (E15.x), but say in `connect_sink`'s doc that the stream is never reopened.

## Notes (no action for E0.4)

- **N1. Partial writes.** `write_all` can time out after part of a line. The rest of that line is lost, and the next line is appended to the fragment. The collector refuses the joined line (it fails the grammar), so nothing leaks, but two lines are lost. The collector task should state that it splits on `\n` and drops a line that fails `validate`; ADR-0081 already says it runs `validate`.
- **N2. Contention while the collector stalls.** The writer is one `Mutex`. While the collector stalls, each event holds the lock for up to 1 s per `write` call, and logging threads queue behind it, tokio workers included. The skeleton logs only at start and on errors, and the README rule is "never log once per request", so this is acceptable now. A service with frequent error events would want a bounded queue.
- **N3. Code before `main`.** A link-section constructor (`.init_array`) in a dependency would run before `main`. None in the lock file (`ctor`, `inventory` and `linkme` are absent). In Zaru's own code it would be deliberate, so (c).
- **N4. `libc` as a direct dependency.** Recorded in owner-queue E0.4-1, which already blocks the merge until the owner answers. Nothing more is needed from the code.

## The questions in the brief

### Every finding maps to (a), (b) or (c) with a working test

Confirmed for every item in `3-review.md` (B1, B2.1 to B2.3, S1 to S4, four notes) and `3-redteam.md` (B1 to B3, S1 to S3, N1 to N3, and attacks A1 to A12). I checked the tests named in `4-fix-report.md` exist and pass; the runtime test builds all 14 PoCs, and each leaks in the control run and is silent with the guarantee on. A9 and N2 (per-request timing from arrival stamps) are an owner question (E0.4-2), as the fix report says; A12 (metrics labels) was not exercised by red team 3 and is not claimed. The mapping itself is complete. B1 above is a new gap in (a) and (b), not an unmapped old finding.

### `silence_std_streams` runs before any other code

- **Inside `run`: yes.** It is the first statement, checked by token (`structure.rs:980-990`). It opens `/dev/null` read-write and `dup2`s it onto 0, 1 and 2 (`lib.rs:961-995`). A failure at any step returns exit 2 with nothing printed; a partial failure also exits 2. On non-Unix it refuses to start.
- **Panics during startup inside `run`: covered.** A panic between the silencing and `install_panic_hook` uses std's default hook, which writes to fd 2, now `/dev/null`. After the hook is installed, a panic logs a fixed event, or nothing before `init`. A panic inside the hook, or an abort, also goes to fd 2.
- **The async runtime's threads: covered.** File descriptors belong to the process, not the thread, and the tokio runtime is built after the silencing (`skeleton/src/lib.rs:389`), so every worker and blocking thread sees `/dev/null` on 0 to 2. No thread exists earlier unless code before `main` starts one (N3).
- **Before `run`: no.** See B1.

### `Schema::validate` is a strict whole-line grammar

Yes (`lib.rs:507-645`). It reads bytes with a cursor, from a fixed literal `{"level":` to `}`, then requires the end of input. The keys come in a fixed order, each optional key at most once; a repeated or reordered key fails at the closing `}`. Strings are printable ASCII with only `\"` and `\\` escaped, and must pass `entry_is_plain`. Each value must be in its own field's set (a component value in the message field fails). Status and count must be one of the fixed labels. A port must be 1 to 5 digits, no leading zero, at most 65535, and configured; port 0 is never configured. Whitespace, other escapes, non-ASCII and trailing bytes are all refused. I found no input that passes and carries text outside the declared catalogs. What a line can still encode is the choice of entries (ADR-0081, about 26 bits per event), which is review scope.

### The flagged mechanics choices

- **Socket sink (`ZARU_LOG_SOCKET`): sound.** It needs no second `unsafe`. std opens the socket close-on-exec, so a child process does not inherit it. Read half shut. Other code in the process can still connect to the same path, but the collector's `validate` contains that (the `rv3-n1-syslog-and-sink` PoC). Who may bind the path is a deployment question (E15.x).
- **No sink = no start: sound.** It fails closed with exit 2 and prints nothing (`skeleton/tests/run.rs`). `ZARU_LOG=off` is an explicit operator choice with `no_sink`. The check is made only at start (S1).
- **fd 0 silenced: sound.** It closes red team 3's S2 (`rt3-s2-stdin-fd` is silent with a socket as stdin). A service has no reason to read stdin; reads now get end of file.
- **1 s write timeout: sound in principle.** It stops a stalled collector from blocking threads for ever. See S1, N1 and N2 for what it costs.

## Threat note

An attacker who controls request input, or data a service loads, wants it on stdout or stderr, where a container runtime would store it beside a timestamp. After fix 2 that is closed for everything that runs inside `run`. B1 leaves a window in front of it: whatever `main` does before entering `run`, including building the router, can still print, and a panic there prints its message. The fix is to make `run` the only thing `main` does and to move route and schema construction behind the silencing.
