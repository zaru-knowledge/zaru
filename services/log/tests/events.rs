// SPDX-License-Identifier: AGPL-3.0-only

//! What the log layer writes, and what it drops (E0.4; threat model S-9).

use std::io::Write;
use std::sync::{Arc, Mutex};

use zaru_log::{
    CountBucket, DropCounter, Event, MaxLevel, Port, RouteTemplate, SchemaLayer, SharedWriter,
    StatusClass, with_layer,
};

zaru_log::catalog! {
    enum Msg: MessageText {
        Listening => "listening",
        Stored => "record \"stored\"",
    }
}

zaru_log::catalog! {
    enum Comp: ComponentName {
        Public => "public",
    }
}

zaru_log::catalog! {
    enum Kind: ErrorKindName {
        Io => "io",
    }
}

zaru_log::catalog! {
    enum Route: RouteTemplate {
        Record => "/v1/records/{addr}",
    }
}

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

/// Run `f` under the layer; return the lines written and the drop count.
fn capture(max: MaxLevel, f: impl FnOnce()) -> (Vec<String>, u64) {
    let buf = Buf::default();
    let writer: SharedWriter = Arc::new(Mutex::new(buf.clone()));
    let drops = Arc::new(DropCounter::default());
    with_layer(SchemaLayer::new(writer, drops.clone(), max), f);
    let text = String::from_utf8(buf.0.lock().unwrap().clone()).unwrap();
    (text.lines().map(str::to_owned).collect(), drops.total())
}

#[test]
fn a_typed_event_is_written_in_the_fixed_shape() {
    let (lines, drops) = capture(MaxLevel::Info, || {
        Event::info(Msg::Listening)
            .component(Comp::Public)
            .route(Route::Record)
            .status(StatusClass::of(404))
            .count(CountBucket::of(4_242_424_242))
            .emit();
        Event::error(Msg::Stored).error_kind(Kind::Io).emit();
    });
    assert_eq!(
        lines,
        [
            r#"{"level":"info","message":"listening","component":"public","route":"/v1/records/{addr}","status":"4xx","count":"1000+"}"#,
            r#"{"level":"error","message":"record \"stored\"","error_kind":"io"}"#,
        ]
    );
    assert_eq!(drops, 0);
}

#[tokio::test]
async fn a_port_comes_from_a_bound_listener() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let (lines, _) = capture(MaxLevel::Info, || {
        Event::info(Msg::Listening)
            .port(Port::of_listener(&listener).unwrap())
            .emit();
    });
    assert_eq!(
        lines,
        [format!(
            r#"{{"level":"info","message":"listening","port":{port}}}"#
        )]
    );
}

#[test]
fn numbers_are_bucketed_never_written() {
    // Red team 1, B1: an identifier or a time as a count or a status.
    for (n, label) in [
        (0, "0"),
        (1, "1"),
        (7, "2-9"),
        (42, "10-99"),
        (999, "100-999"),
        (u64::MAX, "1000+"),
    ] {
        let (lines, _) = capture(MaxLevel::Info, || {
            Event::info(Msg::Listening).count(CountBucket::of(n)).emit();
        });
        assert!(lines[0].contains(&format!(r#""count":"{label}""#)));
    }
    assert_eq!(StatusClass::of(0).label(), "5xx");
    assert_eq!(StatusClass::of(65535).label(), "5xx");
    assert_eq!(StatusClass::of(204).label(), "2xx");
}

#[test]
fn the_level_filter_applies() {
    let (lines, drops) = capture(MaxLevel::Warn, || {
        Event::info(Msg::Listening).emit();
        Event::debug(Msg::Listening).emit();
        Event::warn(Msg::Listening).emit();
    });
    assert_eq!(lines.len(), 1);
    assert!(lines[0].starts_with(r#"{"level":"warn""#));
    assert_eq!(drops, 0);
    let (lines, _) = capture(MaxLevel::Off, || Event::error(Msg::Listening).emit());
    assert!(lines.is_empty());
}

#[test]
fn levels_parse_strictly() {
    assert_eq!(MaxLevel::parse("debug"), Ok(MaxLevel::Debug));
    assert_eq!(MaxLevel::parse("off"), Ok(MaxLevel::Off));
    for bad in ["trace", "INFO", "", "info ", "verbose"] {
        assert!(MaxLevel::parse(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn route_templates_build_the_router() {
    assert_eq!(Route::Record.template(), "/v1/records/{addr}");
}

/// A hand-written catalog whose entry is not plain: the entry is replaced,
/// never written.
#[derive(Clone, Copy)]
struct Bad;

impl zaru_log::Catalog for Bad {
    const ENTRIES: &'static [&'static str] = &["line\nbreak"];
    fn index(self) -> usize {
        0
    }
}

impl zaru_log::MessageText for Bad {}
impl zaru_log::ComponentName for Bad {}

#[test]
fn an_entry_that_is_not_plain_is_never_written() {
    let (lines, _) = capture(MaxLevel::Info, || {
        Event::info(Bad).component(Bad).emit();
    });
    assert_eq!(
        lines,
        [r#"{"level":"info","message":"invalid catalog entry"}"#]
    );
}

#[test]
fn events_that_do_not_come_from_emit_are_dropped() {
    // Red team 1, N1: a library, or any crate whose target looks like ours,
    // logs through tracing directly. The layer writes only what
    // `Event::emit` hands it.
    let (lines, drops) = capture(MaxLevel::Debug, || {
        tracing::info!(target: "zaru", "peer {}", "192.0.2.1");
        tracing::info!(target: "zaru_service::x", route = "203.0.113.7", "request");
        tracing::warn!("peer 198.51.100.9");
        tracing::error!(target: "hyper", "connection error");
    });
    assert!(lines.is_empty(), "{lines:?}");
    assert_eq!(drops, 4);
}
