// SPDX-License-Identifier: AGPL-3.0-only

//! Run-time enforcement of the log schema (E0.4; threat model S-9): what the
//! schema layer writes, and what it drops.

use std::io::Write;
use std::sync::{Arc, Mutex};

use tracing::level_filters::LevelFilter;
use zaru_service::logging::{LOG_SCHEMA, MAX_STR_LEN, SchemaLayer, SharedWriter, subscriber};
use zaru_service::metrics::Metrics;

/// The target of test events: a test crate's own target does not start
/// with `zaru`, so its events would be dropped.
const T: &str = "zaru_test";

#[derive(Clone, Default)]
struct Buf(Arc<Mutex<Vec<u8>>>);

impl Write for Buf {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Run `f` under a schema layer; return the lines written and the metrics.
fn capture(level: LevelFilter, f: impl FnOnce()) -> (Vec<String>, Arc<Metrics>) {
    let buf = Buf::default();
    let writer: SharedWriter = Arc::new(Mutex::new(buf.clone()));
    let metrics = Arc::new(Metrics::default());
    let layer = SchemaLayer::new(writer, metrics.clone(), level);
    tracing::subscriber::with_default(subscriber(layer), f);
    let text = String::from_utf8(buf.0.lock().unwrap().clone()).unwrap();
    (text.lines().map(str::to_owned).collect(), metrics)
}

/// The keys of the `fields` object of one written line. The writer emits a
/// fixed shape, so a small scan is enough.
fn field_keys(line: &str) -> Vec<String> {
    let fields = line
        .split_once("\"fields\":{")
        .expect("fields object")
        .1
        .strip_suffix("}}")
        .expect("line ends the objects");
    let mut keys = Vec::new();
    let mut rest = fields;
    while let Some(start) = rest.find('"') {
        let after = &rest[start + 1..];
        let end = after.find('"').unwrap();
        keys.push(after[..end].to_owned());
        rest = &after[end + 1..];
        // Skip the value: a string, a number or a boolean.
        rest = rest.strip_prefix(':').unwrap();
        if let Some(s) = rest.strip_prefix('"') {
            let mut i = 0;
            let bytes = s.as_bytes();
            while bytes[i] != b'"' {
                i += if bytes[i] == b'\\' { 2 } else { 1 };
            }
            rest = &s[i + 1..];
        } else {
            rest = rest.find(',').map_or("", |i| &rest[i..]);
        }
        rest = rest.strip_prefix(',').unwrap_or(rest);
    }
    keys
}

#[test]
fn allowed_fields_are_written_in_the_fixed_shape() {
    let (lines, metrics) = capture(LevelFilter::INFO, || {
        tracing::info!(target: T, component = "public", port = 8080_u64, ok = true, "listening");
    });
    assert_eq!(
        lines,
        vec![
            "{\"level\":\"info\",\"target\":\"zaru_test\",\"fields\":{\"message\":\"listening\",\"component\":\"public\",\"port\":8080,\"ok\":true}}"
        ]
    );
    assert_eq!(metrics.log_fields_dropped_total(), 0);
}

#[test]
fn fields_outside_the_schema_are_dropped_and_counted() {
    let ip = std::net::Ipv4Addr::new(192, 0, 2, 7);
    let user_id = "user-1234";
    let err = std::io::Error::other("connect 192.0.2.7 failed");
    let (lines, metrics) = capture(LevelFilter::INFO, || {
        tracing::warn!(target: T, client_ip = %ip,
            user_id = user_id,
            nullifier = "n-abc",
            route = ?"/v1/items/abc",
            error = &err as &dyn std::error::Error,
            latency_ms = 12.5_f64,
            status = -1_i64,
            count = 3_u64,
            "request"
        );
    });
    assert_eq!(lines.len(), 1);
    let keys = field_keys(&lines[0]);
    assert_eq!(keys, vec!["message", "count"]);
    for leaked in ["192.0.2.7", "user-1234", "n-abc", "/v1/items/abc", "12.5"] {
        assert!(!lines[0].contains(leaked), "leaked {leaked}: {}", lines[0]);
    }
    assert_eq!(metrics.log_fields_dropped_total(), 7);
}

#[test]
fn values_of_the_wrong_kind_are_dropped() {
    let (lines, metrics) = capture(LevelFilter::INFO, || {
        tracing::info!(target: T, status = "200", component = 5_u64, ok = "yes", "x");
    });
    assert_eq!(field_keys(&lines[0]), vec!["message"]);
    assert_eq!(metrics.log_fields_dropped_total(), 3);
}

#[test]
fn long_or_non_printable_strings_are_dropped() {
    let long = "a".repeat(MAX_STR_LEN + 1);
    let ok = "b".repeat(MAX_STR_LEN);
    let (lines, metrics) = capture(LevelFilter::INFO, || {
        tracing::info!(target: T, component = long.as_str(), error_kind = "line\nbreak", route = ok.as_str());
    });
    assert_eq!(field_keys(&lines[0]), vec!["route"]);
    assert_eq!(metrics.log_fields_dropped_total(), 2);
}

#[test]
fn events_from_outside_zaru_code_are_dropped() {
    let (lines, metrics) = capture(LevelFilter::TRACE, || {
        tracing::info!(target: "hyper::proto", count = 1_u64, "peer 192.0.2.7 closed");
        tracing::info!(target: "zarufake", count = 1_u64, "not a zaru crate");
        tracing::info!(target: "zaru_identity::enroll", count = 1_u64, "kept");
        tracing::info!(target: "zaru", count = 1_u64, "kept");
    });
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines.iter().all(|l| l.contains("\"kept\"")));
    assert_eq!(metrics.log_events_dropped_total(), 2);
}

#[test]
fn span_fields_are_never_written() {
    let (lines, _) = capture(LevelFilter::INFO, || {
        let span = tracing::info_span!(target: T, "request", user = "user-1234");
        let _guard = span.enter();
        tracing::info!(target: T, "inside");
    });
    assert_eq!(lines.len(), 1);
    assert!(!lines[0].contains("user"));
}

#[test]
fn level_filter_applies() {
    let (lines, _) = capture(LevelFilter::WARN, || {
        tracing::info!(target: T, "hidden");
        tracing::error!(target: T, "shown");
    });
    assert_eq!(lines.len(), 1);
    assert!(lines[0].starts_with("{\"level\":\"error\""));
}

#[test]
fn strings_are_json_escaped() {
    let (lines, _) = capture(LevelFilter::INFO, || {
        tracing::info!(target: T, component = "a\"b\\c", "q");
    });
    assert!(lines[0].contains("\"component\":\"a\\\"b\\\\c\""));
}

#[test]
fn no_line_carries_a_timestamp() {
    let (lines, _) = capture(LevelFilter::INFO, || tracing::info!(target: T, "t"));
    assert!(lines[0].starts_with("{\"level\":"));
    assert!(!lines[0].contains("time"));
    assert!(!lines[0].contains("ts\""));
}

#[test]
fn schema_names_no_identifying_field() {
    // A guard against widening the schema by mistake: none of these may
    // ever be a log field.
    for banned in [
        "ip",
        "ip_addr",
        "addr",
        "peer",
        "client",
        "user",
        "user_id",
        "id",
        "pseudonym",
        "nullifier",
        "path",
        "uri",
        "url",
        "query",
        "user_agent",
        "time",
        "timestamp",
        "latency",
        "duration",
        "elapsed",
        "error",
        "err",
        "key",
        "token",
        "session",
    ] {
        assert!(
            LOG_SCHEMA.iter().all(|(name, _)| *name != banned),
            "{banned} must not be in the log schema"
        );
    }
}
