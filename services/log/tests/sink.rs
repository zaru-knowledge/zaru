// SPDX-License-Identifier: AGPL-3.0-only

//! The log sink and the configured ports (E0.4; threat model S-9). Its own
//! test binary: `init` sets process-wide state once.

#![cfg(unix)]

use std::io::Read;
use std::os::unix::net::UnixListener;
use std::sync::Arc;

use zaru_log::{DropCounter, Event, MaxLevel, Port, Schema};

zaru_log::catalog! {
    enum Msg: MessageText {
        Listening => "listening",
    }
}

#[tokio::test]
async fn lines_reach_the_sink_and_only_configured_ports_are_logged() {
    let configured = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let other = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = configured.local_addr().unwrap().port();
    let other_port = other.local_addr().unwrap().port();

    // Before `init`, no listener gives a port.
    assert_eq!(Port::of_listener(&configured), None);

    let path = std::env::temp_dir().join(format!("zls{}.sock", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path).unwrap();
    let sink = zaru_log::connect_sink(&path).unwrap();
    let (mut conn, _) = listener.accept().unwrap();

    let schema = Schema::new().messages::<Msg>().port(port);
    zaru_log::init(
        MaxLevel::Info,
        sink,
        schema.clone(),
        Arc::new(DropCounter::default()),
    )
    .unwrap();
    // Once only: the configured ports cannot be changed afterwards.
    assert!(
        zaru_log::init(
            MaxLevel::Info,
            zaru_log::no_sink(),
            Schema::new().port(other_port),
            Arc::new(DropCounter::default())
        )
        .is_err()
    );

    let p = Port::of_listener(&configured).expect("a configured port");
    // Review 3, S1: a listener bound from data is not a configured one.
    assert_eq!(Port::of_listener(&other), None);
    Event::info(Msg::Listening).port(p).emit();
    Event::info(Msg::Listening).emit();

    drop(listener);
    let _ = std::fs::remove_file(&path);
    // Read the two lines (the sink stays open: it is the process's).
    conn.set_read_timeout(Some(std::time::Duration::from_millis(500)))
        .unwrap();
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    while let Ok(n) = conn.read(&mut chunk) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.iter().filter(|b| **b == b'\n').count() >= 2 {
            break;
        }
    }
    let text = String::from_utf8(buf).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines,
        [
            format!(r#"{{"level":"info","message":"listening","port":{port}}}"#).as_str(),
            r#"{"level":"info","message":"listening"}"#,
        ]
    );
    for line in lines {
        assert_eq!(schema.validate(line), Ok(()));
    }
}
