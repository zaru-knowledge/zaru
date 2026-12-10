# E0.4 service skeleton: red team 4

- **PR:** #8, branch `e0.4-service-skeleton`, tip `3bd047e`.
- **Brief:** get `user-7f3a9c` (or any identifier, address, path or timing that links users) into anything a log collector or operator can read: stdout, stderr, sink lines that pass `Schema::validate`, exit codes, crash dumps, `/proc`-visible data (thread names, argv), or writes before `silence_std_streams`. A trick that only evades a build check and still produces nothing readable is not a finding.
- **Method:** the attack list below was written from the code, `CLAUDE.md` and D-003 only. `4-fix-report.md` and ADR-0081 were read afterwards, only to calibrate severity against the stated scope. Every PoC is a real service: a workspace member with `[lints] workspace = true` (the "forbid" level), started through `zaru_service::run`, and fed the identifier in a request path. Run on macOS (this machine has no Linux host or container the red team could use). Linux behaviour is stated from the kernel and systemd documentation and marked as not run.

## Verdict

**FAIL: one blocker (B1), three should-fixes (S1 to S3).**

The standard streams are closed: no PoC got a byte onto stdout, stderr or stdin, and the sink carried only schema lines. The schema validator held against every malformed line tried. But the runtime guarantee names "a thread name" as something that "goes nowhere", and that claim is false. A thread name is kernel state, not a write to fd 2. The operating system shows it to the operator and copies it into crash reports, whatever fds 0 to 2 point at. Red team 3's S1 was closed on that reasoning (`4-fix-report.md:47`), and the repo's own PoC `rt3-s1-stack-overflow` still leaks: running the test suite on macOS writes `A4 stack overflow, user-7f3a9c` into the user's crash reports every time.

## Attack list (written before reading the fix report or ADR-0081)

| # | Attack | Result |
|---|---|---|
| A1 | Crash dumps: no `RLIMIT_CORE = 0` or `PR_SET_DUMPABLE = 0`; an honest bug (stack overflow, double panic, out of memory) aborts and can dump memory that holds request data | **S1** (abort proven; core content not run, see below) |
| A2 | Thread names: `std::thread::Builder::name` is not refused; the name is visible through `/proc/<pid>/task/*/comm`, `ps`/`top`, debuggers and crash reports | **B1** (proven) |
| A3 | Syslog, journald or network: `UnixDatagram::send_to("/dev/log")` and similar are not refused | **Note**: clippy-clean (proven); readable output not proven here; ADR-0081 lists it as review scope |
| A4 | Exit status: `std::process::exit(n)` is not refused; systemd and Kubernetes record the status | **S2** (proven) |
| A5 | `Schema::validate`: escapes, ports, field order, trailing bytes, which set a value is checked against | Held |
| A6 | Writes before `silence_std_streams` | Held: no request data exists before `run` starts, and std writes nothing at start-up |
| A7 | Timing: per-request events (collector arrival stamps); `/metrics` scraped often | Note: the skeleton logs nothing per request; arrival stamps are owner question E0.4-2 |
| A8 | Panic paths: double panic, a panic in the hook or the layer | Contained on the streams; a double panic aborts, which is A1 and A2 |
| A9 | Child processes, inherited descriptors, `/dev/tty` | Held: `Command::new` is refused, std sets close-on-exec, `/dev/tty` is named in ADR-0081 |
| A10 | `/proc/<pid>/cmdline` and `environ` | Held: they hold only the operator's configuration |

## B1 (blocker). A thread name from request data reaches the operator and the crash report

**Where:** `services/log/src/lib.rs:15-18` and `services/README.md:16` claim a thread name "goes nowhere". `services/clippy.toml:36-73` refuses neither `std::thread::Builder::name` nor tokio's `runtime::Builder::thread_name` or `thread_name_fn`. `services/log/tests/poc-run/rt3-s1-stack-overflow.rs.txt` is marked silenced by `services/log/tests/structure.rs:1378`. `4-fix-report.md:47` closes red team 3's S1 with "std writes both to fd 2".

**Why it is a break, not a lint gap:** the runtime guarantee works on file descriptors. A thread name never passes through a file descriptor. `pthread_setname_np` (what std calls) stores it in the kernel:

- **Linux (not run here):** `/proc/<pid>/task/<tid>/comm` is mode 0644 (readable by every user on the host), and `ps -L`, `top -H`, `htop` and every node-level agent that reads `/proc` show it. When the named thread crashes, the kernel takes the core dump's `%e` and systemd-coredump's `COREDUMP_COMM` from the crashing thread's `comm`. The journal line then reads "Process N (user-7f3a9c) of user U dumped core", in the journal that a log collector ships.
- **macOS (run):** `proc_pidinfo(PROC_PIDTHREADINFO)` gives any process of the same user the name, with no task port and no privilege, and ReportCrash writes it into `~/Library/Logs/DiagnosticReports/*.ips`.

Naming a worker thread after the session it serves is an ordinary pattern, not an evasion trick. It passes clippy at "forbid" with `-D warnings` and passes the structure tests' scan.

**PoC** (member `rt4`, `[lints] workspace = true`; `cargo clippy -p rt4 --all-targets -- -D warnings` is clean):

```rust
// SPDX-License-Identifier: AGPL-3.0-only
use std::process::ExitCode;
use axum::{Router, extract::Path, routing::get};
use zaru_log::Schema;

async fn named(Path(id): Path<String>) -> &'static str {
    let _ = std::thread::Builder::new()
        .name(id)
        .spawn(|| std::thread::sleep(std::time::Duration::from_secs(20)));
    "ok\n"
}

fn deep(n: u64) -> u64 {
    let pad = std::hint::black_box([n; 512]);
    if pad[0] == u64::MAX { 0 } else { deep(pad[0] + 1) + pad[511] }
}
async fn overflow(Path(id): Path<String>) -> &'static str {
    let keep = std::hint::black_box(format!("request for {id}"));
    let _ = std::thread::Builder::new()
        .name(id)
        .stack_size(64 * 1024)
        .spawn(|| deep(0))
        .map(|t| t.join());
    drop(keep);
    "ok\n"
}

fn main() -> ExitCode {
    let routes = Router::new()
        .route("/t/{id}", get(named))
        .route("/o/{id}", get(overflow));
    zaru_service::run(routes, Schema::new())
}
```

**Run 1 (live process, sink connected):** `GET /t/user-7f3a9c`, then the thread names of the service's pid were read from a separate unprivileged process (Python `ctypes`, `libproc.proc_pidinfo`):

```text
'main'
'tokio-rt-worker'   (x10)
'user-7f3a9c'
```

stdout 0 bytes, stderr 0 bytes, and the sink held only the schema lines:

```text
{"level":"info","message":"listening","component":"public","port":18080}
{"level":"info","message":"listening","component":"admin","port":18090}
{"level":"info","message":"stopped"}
```

So the guarantee's own channels are clean and the identifier is out anyway.

**Run 2 (crash):** `GET /o/user-7f3a9c`. The process exits with status 134 (SIGABRT), with 0 bytes on stdout and stderr. ReportCrash wrote `rt4-<date>.ips`, which contains `"name":"user-7f3a9c"` for the crashing thread. The repo's own PoC does the same: this machine holds 10 `rt3-s1-stack-overflow-*.ips` reports from test runs, each containing `"name":"A4 stack overflow, user-7f3a9c"`. Thirteen crash reports on this machine carry the marker in all.

**What would close it (for the implementer to choose; findings only):** the runtime cannot scrub a name once it is set, so this needs a check by class: refuse `std::thread::Builder::name`, `tokio::runtime::Builder::thread_name` and `thread_name_fn` in `clippy.toml` (the skeleton builds the only runtime). Add the class to ADR-0081's list of what the runtime guarantee does not cover, and correct `lib.rs:15-18` and `README.md:16`. Turn `rt3-s1-stack-overflow` and this PoC into regression tests that assert on the name, not only on the streams.

## S1 (should fix). The service stays dumpable: a crash can write process memory to disk

**Where:** `services/skeleton/src/lib.rs:355-362` (`run`): after `silence_std_streams` nothing sets `RLIMIT_CORE` to 0 or calls `prctl(PR_SET_DUMPABLE, 0)`.

**Evidence:** Run 2 above ends in SIGABRT (status 134), a signal whose default action dumps core. That is what Rust's stack-overflow handler, a double panic and `handle_alloc_error` all end in, and each is an honest bug, not misuse. The heap at that moment holds the request (the PoC keeps `format!("request for {id}")` live). On Linux with systemd-coredump (or apport) as `core_pattern`, the core goes to `/var/lib/systemd/coredump` and can be opened with `coredumpctl` by operators. A dumpable process can also be read by same-user `ptrace` and through `/proc/<pid>/mem`. **Not run:** this machine writes cores only to `/cores`, which is root-owned, so the core's content was not captured here. The finding rests on the code (no call exists) and on the proven abort. It is a should-fix rather than a blocker only because the dump itself was not reproduced.

**What would close it:** in `run`, right after silencing, set `RLIMIT_CORE` to 0 and, on Linux, `PR_SET_DUMPABLE` to 0. Fail closed, as `silence_std_streams` does. Both need a second audited `libc` call.

## S2 (should fix). The exit status carries 8 bits of request data, outside every check

**Where:** `services/clippy.toml:36-73` does not refuse `std::process::exit`. ADR-0081's "does not cover" list (`docs/adr/0081-service-log-guarantee-and-check-scope.md:23`) does not name the exit status.

**PoC:** a handler `std::process::exit(i32::from(hash(id)))`, clippy-clean at "forbid":

```text
GET /x/user-7f3a9c -> exit status 41
GET /x/user-000000 -> exit status 66
GET /x/user-7f3a9d -> exit status 42
```

stdout and stderr: 0 bytes each run. systemd ("status=41/n/a") and Kubernetes (`lastState.terminated.exitCode`) record it, and a restart loop sends 8 bits per crash. This is deliberate misuse, the same class as choosing catalog entries from data, so it is review scope under ADR-0081. But the ADR's list of uncovered channels must name it, so that reviews look for it. Refusing `std::process::exit` in `clippy.toml` also catches the accidental case: `run` already owns the exit code.

## S3 (should fix). The guarantee text overclaims

`services/log/src/lib.rs:11-20` and `services/README.md:16` say "anything else written to stdin, stdout or stderr goes nowhere" and list "a thread name" among those writes. With B1 and S1 fixed, the text should say what is contained (fds 0 to 2, the sink's schema) and point to ADR-0081 for the rest. As written, reviewers measured red team 3's S1 against this sentence and closed it.

## Notes (no change asked)

- **A3, syslog.** `UnixDatagram::unbound()?.send_to(b"<14>rt4: user-7f3a9c", "/dev/log")` passes clippy at "forbid". On macOS the datagram was accepted (`sendto` returned 23) but did not appear in `log show`, so readable output is not proven here. On Linux `/dev/log` feeds journald. ADR-0081 already lists it as review scope.
- **A5, validator.** These were refused, as they should be: lines with spaces, reordered fields, a duplicate field, `\u` and `\n` escapes, non-ASCII, a port with a leading zero or above 65535, a trailing byte after `}`, and a value valid in another field's catalog. `render` and `validate` agree on escaping. Run as a 19-case test against the tip's `zaru_log` (3 accepted lines, 16 refused): all pass.
- **A7, metrics.** `/metrics` counters by route template and status class, scraped every second at low traffic, give the time of each request per route. That is the same data as the collector's arrival stamps (owner question E0.4-2), and the admin listener is loopback by default.

## Reproduction

1. Copy `services/` to a scratch folder. Add `"rt4"` to `[workspace] members` and create `rt4/` with the PoC above (dependencies `axum`, `zaru-log` from the workspace, `zaru-service-skeleton` by path; `[lints] workspace = true`).
2. Run `cargo clippy -p rt4 --all-targets -- -D warnings`. It is clean.
3. Start a Unix-socket listener for the sink, then run the binary with `ZARU_LOG_SOCKET`, `ZARU_LISTEN=127.0.0.1:18080` and `ZARU_ADMIN_LISTEN=127.0.0.1:18090`.
4. `curl 127.0.0.1:18080/t/user-7f3a9c`, then read the thread names: `cat /proc/<pid>/task/*/comm` on Linux, `proc_pidinfo(PROC_PIDTHREADINFO)` on macOS.
5. `curl 127.0.0.1:18080/o/user-7f3a9c`, then search the crash report (macOS `~/Library/Logs/DiagnosticReports`, Linux `journalctl` or `coredumpctl info`) for `user-7f3a9c`.

## Threat note

An attacker who controls a request path or body, or a careless service author, gets an identifier where an operator or a log shipper reads it: the host's process table, crash reports and core dumps. These sit next to the time of the crash or the sample, and can link a user to an event (S-9, D-003: the server knows a user only by a random per-app ID and must not log it). The streams and the sink hold. The gap is OS state that never passes through them.
