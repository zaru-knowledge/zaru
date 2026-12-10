// SPDX-License-Identifier: AGPL-3.0-only

//! The private listener: idle connections are closed and the connection
//! count is capped (E0.4; review 1, should-fix 1).

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::{Duration, Instant};

use axum::Router;
use axum::routing::get;
use zaru_service::net::{Limits, PrivateListener};

async fn start(limits: Limits) -> SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = Router::new().route("/", get(|| async { "ok" }));
    tokio::spawn(async move {
        axum::serve(
            PrivateListener::new(listener, limits),
            app.into_make_service(),
        )
        .await
        .unwrap();
    });
    addr
}

/// Read until the server closes the connection or 5 seconds pass; return
/// what was read and how long it took.
fn read_to_close(stream: &mut TcpStream) -> (Vec<u8>, Duration) {
    // Fails if the server has already reset the connection; then the read
    // below ends at once.
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let started = Instant::now();
    let mut out = Vec::new();
    let mut buf = [0u8; 1024];
    loop {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => out.extend_from_slice(&buf[..n]),
        }
    }
    (out, started.elapsed())
}

const SHORT: Limits = Limits {
    idle_timeout: Duration::from_millis(300),
    request_timeout: Duration::from_millis(900),
    max_connections: 64,
};

#[tokio::test(flavor = "multi_thread")]
async fn a_silent_connection_is_closed_after_the_idle_timeout() {
    let addr = start(SHORT).await;
    let (_, took) = tokio::task::spawn_blocking(move || {
        let mut s = TcpStream::connect(addr).unwrap();
        read_to_close(&mut s)
    })
    .await
    .unwrap();
    assert!(took < Duration::from_secs(3), "closed after {took:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_slow_request_head_is_closed_after_the_idle_timeout() {
    let addr = start(SHORT).await;
    let (got, took) = tokio::task::spawn_blocking(move || {
        let mut s = TcpStream::connect(addr).unwrap();
        // Part of a request head, then nothing (slow-loris).
        s.write_all(b"GET / HTTP/1.1\r\nHost: x\r\n").unwrap();
        read_to_close(&mut s)
    })
    .await
    .unwrap();
    assert!(took < Duration::from_secs(3), "closed after {took:?}");
    assert!(!String::from_utf8_lossy(&got).contains("200 OK"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_whole_request_is_answered() {
    let addr = start(SHORT).await;
    let (got, _) = tokio::task::spawn_blocking(move || {
        let mut s = TcpStream::connect(addr).unwrap();
        s.write_all(b"GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
            .unwrap();
        read_to_close(&mut s)
    })
    .await
    .unwrap();
    let text = String::from_utf8_lossy(&got);
    assert!(text.starts_with("HTTP/1.1 200 OK"), "{text}");
}

#[tokio::test(flavor = "multi_thread")]
async fn connections_over_the_cap_wait_for_a_free_place() {
    let addr = start(Limits {
        idle_timeout: Duration::from_millis(600),
        request_timeout: Duration::from_secs(5),
        max_connections: 1,
    })
    .await;
    let took = tokio::task::spawn_blocking(move || {
        // The first connection takes the only place and sends nothing.
        let _first = TcpStream::connect(addr).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        let started = Instant::now();
        let mut second = TcpStream::connect(addr).unwrap();
        second
            .write_all(b"GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
            .unwrap();
        let (got, _) = read_to_close(&mut second);
        assert!(String::from_utf8_lossy(&got).starts_with("HTTP/1.1 200 OK"));
        started.elapsed()
    })
    .await
    .unwrap();
    // Answered only once the first connection timed out.
    assert!(
        took >= Duration::from_millis(400),
        "answered after {took:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_trickled_request_is_closed_after_the_request_timeout() {
    // Security review of fix 1: one byte inside each idle period must not
    // keep a request open.
    let addr = start(SHORT).await;
    let (got, took) = tokio::task::spawn_blocking(move || {
        let mut s = TcpStream::connect(addr).unwrap();
        let started = Instant::now();
        for b in b"GET / HTTP/1.1\r\nHost: x\r\nX-Pad: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" {
            if s.write_all(&[*b]).is_err() || started.elapsed() > Duration::from_secs(4) {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let (got, _) = read_to_close(&mut s);
        (got, started.elapsed())
    })
    .await
    .unwrap();
    assert!(took < Duration::from_secs(4), "closed after {took:?}");
    assert!(!String::from_utf8_lossy(&got).contains("200 OK"));
}
