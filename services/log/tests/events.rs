// SPDX-License-Identifier: AGPL-3.0-only

//! What the log layer writes, and what it drops (E0.4; threat model S-9).

use std::io::Write;
use std::sync::{Arc, Mutex};

use zaru_log::{
    CountBucket, DropCounter, Event, MaxLevel, RouteTemplate, Schema, SchemaLayer, SharedWriter,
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

zaru_log::catalog! {
    enum Other: MessageText {
        NotDeclared => "not in the schema",
    }
}

/// The schema of this test "service": every catalog above but `Other`.
fn schema() -> Schema {
    Schema::new()
        .messages::<Msg>()
        .components::<Comp>()
        .error_kinds::<Kind>()
        .routes::<Route>()
        .port(8080)
}

/// Run `f` under the layer; return the lines written and the drop count.
fn capture(max: MaxLevel, f: impl FnOnce()) -> (Vec<String>, u64) {
    let buf = Buf::default();
    let writer: SharedWriter = Arc::new(Mutex::new(buf.clone()));
    let drops = Arc::new(DropCounter::default());
    with_layer(SchemaLayer::new(writer, drops.clone(), max, schema()), f);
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

#[test]
fn every_line_written_passes_the_schema() {
    let (lines, _) = capture(MaxLevel::Debug, || {
        Event::info(Msg::Listening)
            .component(Comp::Public)
            .error_kind(Kind::Io)
            .route(Route::Record)
            .status(StatusClass::of(500))
            .count(CountBucket::of(3))
            .emit();
        Event::debug(Msg::Stored).emit();
    });
    assert_eq!(lines.len(), 2);
    for line in &lines {
        assert_eq!(schema().validate(line), Ok(()), "{line}");
    }
}

#[test]
fn an_event_from_an_undeclared_catalog_is_dropped() {
    let (lines, drops) = capture(MaxLevel::Info, || {
        Event::info(Other::NotDeclared).emit();
    });
    assert!(lines.is_empty(), "{lines:?}");
    assert_eq!(drops, 1);
}

#[test]
fn the_schema_refuses_free_text_and_anything_out_of_shape() {
    let s = schema();
    let good = r#"{"level":"info","message":"listening","component":"public","port":8080}"#;
    assert_eq!(s.validate(good), Ok(()));
    assert_eq!(
        s.validate(r#"{"level":"error","message":"a thread panicked","error_kind":"panic"}"#),
        Ok(())
    );
    assert_eq!(
        s.validate(r#"{"level":"error","message":"record \"stored\"","route":"/v1/records/{addr}","status":"4xx","count":"1000+"}"#),
        Ok(())
    );
    for bad in [
        // Free text, wherever it is put.
        "user-7f3a9c",
        "A1 cfg(not(clippy)): request from user-7f3a9c",
        r#"{"level":"info","message":"user-7f3a9c"}"#,
        r#"{"level":"info","message":"listening","component":"user-7f3a9c"}"#,
        r#"{"level":"info","message":"listening","route":"/v1/records/user-7f3a9c"}"#,
        r#"{"level":"info","message":"listening","user":"user-7f3a9c"}"#,
        r#"{"level":"info","message":"listening"} user-7f3a9c"#,
        r#"{"level":"info","message":"listening"}{"level":"info","message":"user-7f3a9c"}"#,
        // An entry of another field's catalog.
        r#"{"level":"info","message":"public"}"#,
        // A number where a bucket or class goes; a port not configured.
        r#"{"level":"info","message":"listening","count":"8338076"}"#,
        r#"{"level":"info","message":"listening","status":"404"}"#,
        r#"{"level":"info","message":"listening","port":7000}"#,
        r#"{"level":"info","message":"listening","port":08080}"#,
        r#"{"level":"info","message":"listening","port":"8080"}"#,
        // Shape: order, spacing, levels, escapes, duplicates.
        r#"{"message":"listening","level":"info"}"#,
        r#"{"level":"info", "message":"listening"}"#,
        r#"{"level":"trace","message":"listening"}"#,
        r#"{"level":"info","message":"listen\u0069ng"}"#,
        r#"{"level":"info","message":"listening","component":"public","component":"public"}"#,
        r#"{"level":"info","message":"listening"}"#.trim_end_matches('}'),
        "",
    ] {
        assert_eq!(s.validate(bad), Err(zaru_log::SchemaError), "{bad}");
    }
    // A newline is not part of a line.
    assert!(s.validate(&format!("{good}\n")).is_err());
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
