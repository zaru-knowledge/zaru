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
