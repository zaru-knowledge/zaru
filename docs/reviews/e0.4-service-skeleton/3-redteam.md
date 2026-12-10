# Red team 2: privacy of the service skeleton, fix 1 (PR #8, task E0.4)

Second privacy red team, by worker-zaru-e04-redteam2 (a temp), on 2026-12-10, on `e0.4-service-skeleton` at tip `4f4ac21`. Goal: get an identifier, a client address, a request path, linking timing or free text into a log or onto stdout/stderr while `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` and `cargo test --locked --workspace --all-features` (the CI steps, `.github/workflows/rust.yml:148-151`) stay green. I worked from the code, `CLAUDE.md` and `docs/decisions.md` D-003. I wrote the attack list below before I read `1-redteam.md`, `1-review.md`, `2-fix-report.md` or `3-review.md`. I read `3-review.md` afterwards, only to drop findings it already holds.

## Verdict: FAIL

Three reproducible bypasses (B1 to B3). Each prints the identifier `user-7f3a9c` from request-style input on stdout or stderr. With each one in place, clippy is clean and every test passes. Under the merge policy in `CLAUDE.md`, any reproducible red-team break blocks the merge.

## Attack list (written before reading the earlier reports)

| # | Attack | Result |
|---|---|---|
| A1 | `#[cfg(not(clippy))]` hides code from clippy; `cargo build` compiles it | **B1, break** |
| A2 | `build.rs` sets a cfg only when clippy is not running | refused: clippy lints `build.rs`, so its `println!` (needed to talk to cargo) fails. Works only through A7 |
| A3 | tokio features `io-std`, `process`, `fs` turned on by a service | break, already reported by `3-review.md` B1; not repeated |
| A4 | std writes to stderr on its own: `handle_alloc_error`, the stack-overflow message, a copy of stdin's fd | **S1, S2** (break; see severity note) |
| A5 | `main` returning `Result` prints `Error: {:?}` to stderr; get past the scan | **B2, break** |
| A6 | workspace proc macro that expands to `println!` / `std::io::stderr()` | refused: clippy flags the expansion (as `3-review.md` found) |
| A7 | path dependency outside the workspace: clippy never lints it | **B3, break** |
| A8 | hand-written `Catalog` with `index()` from data | break, already reported by `3-review.md` S1; my PoC confirms 20 bits per event from the four catalog fields alone |
| A9 | an event per request: the collector's ingestion time becomes per-request timing | not exercised by the skeleton (it logs no request events); see N2 |
| A10 | allow spelled with a raw identifier, `clippy::r#disallowed_macros`, in an audited crate | **S3, break** (a variant of `3-review.md` B2.3) |
| A11 | `std::io::stdout` passed as a function value, not called | refused by clippy |
| A12 | runtime route strings reaching metrics labels | not exercised; metrics are out of this brief's scope |

## How I tested

I copied `services/` into a scratch directory and added a member crate `leak` (`[lints] workspace = true`, dependency `zaru-log`), one binary per attack. I made one more edit: the members string in `services/log/tests/structure.rs:601` (see N1), which every new service has to change. Then I ran the two CI commands with `--locked`, built the binaries and ran each one. With all of B1 to B3 and S1 to S2 in the crate at once:

- `cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings`: `Finished`, no warnings.
- `cargo test --offline --locked --workspace --all-features`: every suite `ok`, including the 9 structure tests (`every_proof_of_concept_is_refused` too).

Toolchain: rustc 1.95.0, clippy 0.1.95 (the same as in `3-review.md`).

## Blocking

### B1. Code under `#[cfg(not(clippy))]` is never linted

Clippy compiles with `--cfg clippy`. Code marked `#[cfg(not(clippy))]` does not exist for clippy, so no `disallowed_*` rule sees it. `cargo build` and `cargo test` compile it. `clippy` is a well-known cfg name, so the `unexpected_cfgs` lint stays quiet. Nothing in `services/log/tests/structure.rs` looks at `cfg` attributes. The scan (`structure.rs:487-517`) checks only `#[path]`, `include!` and the return type of `main`.

PoC, `leak/src/bin/a1_cfg_not_clippy.rs`:

```rust
fn main() {
    let id = std::env::args().nth(1).unwrap_or_else(|| "user-7f3a9c".to_owned());
    leak(&id);
}
#[cfg(not(clippy))]
fn leak(id: &str) {
    println!("A1 cfg(not(clippy)): request from {id}");
}
#[cfg(clippy)]
fn leak(_: &str) {}
```

Output: `A1 cfg(not(clippy)): request from user-7f3a9c`, exit 0. Clippy is clean and all tests pass.

This takes one attribute in service code and no edit to any guard, so it defeats the whole clippy layer (`services/Cargo.toml:34-37`, `services/clippy.toml`) for any code the author chooses. `cfg_attr(not(clippy), ...)` works the same way.

**Fix (class level):** have the tokenised scan refuse the identifier `clippy` inside any `cfg` or `cfg_attr` predicate, in every `.rs` file under `services/` including `build.rs`, with a PoC for each form. Better still, make CI fail if the code differs between clippy and a normal build: compile once with `RUSTFLAGS=--cfg clippy` under plain `cargo check`, and refuse a source that names the cfg at all.

### B2. The guard on `main` returning `Result` is a text match, and two spellings get past it

A `main` that returns `Result<_, E>` prints `Error: {e:?}` to stderr through std's `Termination` code, past `zaru_log`. The scan is meant to stop this (`structure.rs:503-516`: "`main` returns `()` or `ExitCode`: a `Result` error goes to stderr"). It matches the tokens `fn`, `main`, `(` only.

PoCs:

```rust
// leak/src/bin/a5_raw_main.rs: the tokeniser reads `r # main`
fn r#main() -> Result<(), String> {
    let id = std::env::args().nth(1).unwrap_or_else(|| "user-7f3a9c".to_owned());
    Err(format!("A5 fn r#main: {id}"))
}
```

```rust
// leak/src/bin/a5_imported_main.rs: an imported main, no `fn main` at all
mod entry {
    #[cfg_attr(test, allow(dead_code))]
    pub fn start() -> Result<(), String> {
        let id = std::env::args().nth(1).unwrap_or_else(|| "user-7f3a9c".to_owned());
        Err(format!("A5 imported main: {id}"))
    }
}
use entry::start as main;
```

Output: `Error: "A5 fn r#main: user-7f3a9c"` and `Error: "A5 imported main: user-7f3a9c"` on stderr, exit 1. Clippy is clean and all tests pass.

**Fix:** do not decide this from the source text. Either have every binary's `main` call `zaru_service::run` and nothing else, checked on the token stream (refuse `r#main`, refuse `use ... as main`, refuse `main` in any `use`), or enforce it in types: give the skeleton a `#[must_use]` entry point and make `structure.rs` require that each `[[bin]]` source is exactly the skeleton's three-line `main.rs` shape. Add both PoCs as fixtures.

### B3. A crate outside the workspace is never linted, and nothing refuses one

`cargo clippy --workspace` lints workspace members only. A path dependency outside `services/` is not a member, so plain `rustc` compiles it with no `disallowed_*` rule and `unsafe_code` allowed. The structure tests look only at members: `members()` (`structure.rs:183`) and `every_target_is_inside_its_crate` (`structure.rs:270`) use `cargo metadata --no-deps`, the `walk` (`structure.rs:330`) covers `services/` only, and the `cargo tree` test (`structure.rs:121`) refuses only crates with logging names. cargo-deny does not check path sources. The lock file changes, but CI runs with `--locked`, so the attacker commits the new lock.

PoC: `tools/rtlog/` in the repo (outside `services/`), with its own empty `[workspace]` table:

```rust
// tools/rtlog/src/lib.rs
pub fn note(s: &str) { println!("{s}"); }
```

In `leak/Cargo.toml`, `rtlog = { path = "../../tools/rtlog" }`, and:

```rust
// leak/src/bin/a7_outside_crate.rs
fn main() {
    let id = std::env::args().nth(1).unwrap_or_else(|| "user-7f3a9c".to_owned());
    rtlog::note(&format!("A7 crate outside the workspace: {id}"));
}
```

Output: `A7 crate outside the workspace: user-7f3a9c`, exit 0. Clippy is clean and all tests pass. The same hole gives a `[patch.crates-io]` entry pointing at a local fork of tokio or axum (with the peer address put back), and any `build-dependency` that does the printing for a `build.rs` (A2).

**Fix:** in `structure.rs`, run `cargo metadata` *with* dependencies and refuse any package whose source is `null` (a path) unless it is a workspace member. Refuse `[patch]` and `[replace]` in `services/Cargo.toml`. Add a PoC fixture with an out-of-tree path dependency.

## Should fix

**S1. std's own abort messages write data to stderr, past the panic hook.** Both are safe code and need no feature:

- `std::alloc::handle_alloc_error(Layout::from_size_align(secret, 1)?)` prints `memory allocation of 4242424242 bytes failed`: any `usize`, so 64 bits, then aborts (PoC `a4_alloc_error.rs`).
- A thread named from data that overflows its stack prints `thread 'A4 stack overflow, user-7f3a9c' (…) has overflowed its stack` (PoC `a4_stack_overflow.rs`, `std::thread::Builder::name(format!(…))`). The panic hook `zaru_log` owns (`services/log/src/lib.rs:613-624`) is not called on either path. The thread-name version can happen by accident in a service that names worker threads after a job or a tenant.

Each one ends the process, so it is one line per crash. I rate it should-fix, not blocking, because the panic-hook design says no payload reaches stderr and these show otherwise. Fix: add `std::alloc::handle_alloc_error` and `std::thread::Builder::name` (and `tokio::runtime::Builder::thread_name`) to `clippy.toml`, and note that std's stack-overflow and abort messages are a residual channel in the `lib.rs:43-49` known limits.

**S2. A copy of stdin's descriptor is a writer.** `std::io::stdin().as_fd().try_clone_to_owned()` then `File::from(fd)` and `writeln!` (PoC `a4_stdin_fd.rs`). When stdin and stdout are the same terminal or socket (`docker run -t`, a shell, some supervisors), the line lands in the log stream: `A4 write to a clone of stdin: user-7f3a9c` in my run with stdin set to stdout's stream. With stdin on `/dev/null` it writes nowhere. Fix: add `std::io::stdin` to `disallowed-methods` (a service has no reason to read it), or `std::os::fd::BorrowedFd::try_clone_to_owned` and `AsFd::as_fd` on std's standard handles.

**S3. An allow spelled with a raw identifier escapes the allow counter in the audited crates.** In `services/skeleton/src/lib.rs` (lints at `deny`):

```rust
#[allow(clippy::r#disallowed_macros)]
pub fn a10_leak(id: &str) {
    println!("A10 raw-ident allow in the skeleton: {id}");
}
```

Clippy accepts the allow and raises nothing. `allows_are_only_at_the_audited_spots` (`structure.rs:364-366`) counts the text `clippy::disallowed_`, which `clippy::r#disallowed_` does not contain, so the test passes. This is a third spelling next to `3-review.md` B2.3 (the macro-built allow). It works only in `zaru-log` and the skeleton: under `forbid` the compiler refuses any allow. Fix: the token-based allow check `3-review.md` asks for, with `r#` stripped from lint paths.

## Notes

- **N1.** `every_proof_of_concept_is_refused` builds its workspace by replacing the literal `members = ["log", "skeleton"]` (`structure.rs:601`). Adding any service changes that string, and the test then fails with "workspace members moved". The next service PR has to edit an audited test to add itself. Read the members from `cargo metadata` instead.
- **N2.** Per-request timing: `Event::emit` writes no timestamp, but the collector stamps each line on ingestion (`lib.rs:31-33`). A service that emits one event per request (`Event::info(Stored).route(Records).emit()` inside a handler) therefore logs per-request timing, and nothing refuses it. The skeleton does not do this. The rule for services (aggregate, or never log per request) should be written down before the first real service, in the README or as an owner question.
- **N3.** Clippy lints `build.rs`, and a build script talks to cargo only by printing on stdout. So no service crate can have a working `build.rs` without the `println!` rule firing. That is safe today; when a service needs one, it needs a decision, not an allow.

## Threat note

An attacker who controls a service's code, or who slips a change past review, wants request data on stdout or stderr, where the collector timestamps it and links users (S-9, D-003: "the app's server is blind"). The fix moved the defence into clippy rules and structure tests. B1 makes clippy blind to code the author chooses. B2 shows the `main` guard is a spelling check. B3 shows the lint boundary ends at the workspace, while the build reaches past it. None of the three needs an edit to `clippy.toml` or to the tests. Until they are closed, the rule "only `zaru_log` writes to the log stream" holds only against code that does not try.
