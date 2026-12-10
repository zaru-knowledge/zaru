// SPDX-License-Identifier: AGPL-3.0-only

//! The skeleton binary end to end (E0.4; the runtime guarantee): it writes
//! nothing on stdout or stderr, and every line it sends to the sink passes
//! the schema.
//!
//! This file starts the binary, which clippy refuses elsewhere: it is an
//! audited spot (log/tests/structure.rs).
#![cfg(unix)]
#![allow(clippy::disallowed_methods)]

use std::io::Read;
use std::os::unix::net::UnixListener;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use zaru_log::Schema;
use zaru_service::Config;

fn socket_path(tag: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("zsk{tag}{}.sock", std::process::id()))
}

#[test]
fn the_skeleton_writes_only_schema_lines_to_the_sink_and_nothing_else() {
    let path = socket_path("a");
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_zaru-skeleton"))
        .env("ZARU_LOG_SOCKET", &path)
        .env("ZARU_LISTEN", "127.0.0.1:0")
        .env("ZARU_ADMIN_LISTEN", "127.0.0.1:0")
        .env_remove("ZARU_LOG")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let (mut conn, _) = listener.accept().unwrap();
    conn.set_read_timeout(Some(Duration::from_millis(200)))
        .unwrap();
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let deadline = Instant::now() + Duration::from_secs(20);
    while buf.iter().filter(|b| **b == b'\n').count() < 2 && Instant::now() < deadline {
        if let Ok(n) = conn.read(&mut chunk) {
            buf.extend_from_slice(&chunk[..n]);
        }
    }
    child.kill().unwrap();
    let out = child.wait_with_output().unwrap();
    let _ = std::fs::remove_file(&path);

    let text = String::from_utf8(buf).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines,
        [
            r#"{"level":"info","message":"listening","component":"public"}"#,
            r#"{"level":"info","message":"listening","component":"admin"}"#,
        ]
    );
    let schema = zaru_service::schema(&Config::default(), Schema::new());
    for line in &lines {
        assert_eq!(schema.validate(line), Ok(()), "{line}");
    }
    assert!(out.stdout.is_empty(), "stdout: {:?}", out.stdout);
    assert!(out.stderr.is_empty(), "stderr: {:?}", out.stderr);
}

#[test]
fn without_a_sink_the_skeleton_does_not_start_and_prints_nothing() {
    let out = Command::new(env!("CARGO_BIN_EXE_zaru-skeleton"))
        .env_remove("ZARU_LOG_SOCKET")
        .env_remove("ZARU_LOG")
        .env("ZARU_LISTEN", "127.0.0.1:0")
        .env("ZARU_ADMIN_LISTEN", "127.0.0.1:0")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty() && out.stderr.is_empty());
    // A sink path nobody listens on: the same.
    let out = Command::new(env!("CARGO_BIN_EXE_zaru-skeleton"))
        .env("ZARU_LOG_SOCKET", socket_path("none"))
        .env_remove("ZARU_LOG")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty() && out.stderr.is_empty());
}

#[test]
fn after_hardening_a_crash_leaves_no_core() {
    // Red team 4, S1. What `run` does second, in this test's own process.
    zaru_log::harden_process().unwrap();
    let dir = std::env::temp_dir().join(format!("zcore{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // A child inherits the limit and cannot raise it: it tries, reports
    // the limit, then aborts, in an empty folder.
    let child = Command::new("sh")
        .arg("-c")
        .arg("ulimit -c unlimited 2>/dev/null; ulimit -c; kill -ABRT $$")
        .current_dir(&dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let pid = child.id();
    let out = child.wait_with_output().unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "0");
    {
        use std::os::unix::process::ExitStatusExt;
        assert_eq!(out.status.signal(), Some(6), "the child aborts");
    }
    let left: Vec<_> = std::fs::read_dir(&dir).unwrap().collect();
    assert!(left.is_empty(), "a core file was written: {left:?}");
    // macOS writes cores to /cores/core.<pid>.
    assert!(!std::path::Path::new(&format!("/cores/core.{pid}")).exists());
    let _ = std::fs::remove_dir_all(&dir);

    // Linux: the process is not dumpable, so its /proc entries belong to
    // root (unless the test itself runs as root, where that proves
    // nothing).
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::MetadataExt;
        let uid = Command::new("id").arg("-u").output().unwrap();
        if String::from_utf8_lossy(&uid.stdout).trim() != "0" {
            let owner = std::fs::metadata("/proc/self/status").unwrap().uid();
            assert_eq!(
                owner, 0,
                "/proc/self is not root's: the process is dumpable"
            );
        }
        let limits = std::fs::read_to_string("/proc/self/limits").unwrap();
        let core = limits
            .lines()
            .find(|l| l.starts_with("Max core file size"))
            .unwrap();
        let fields: Vec<&str> = core.split_whitespace().collect();
        assert_eq!(&fields[4..6], ["0", "0"], "{core}");
    }
}
