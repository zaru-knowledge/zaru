// SPDX-License-Identifier: AGPL-3.0-only

//! Privacy-safe logging (E0.4; threat model S-9).
//!
//! The server must never learn identities or IP addresses, so it never logs
//! identifiers, pseudonyms, nullifiers, IPs or per-user timing (CLAUDE.md,
//! "Non-negotiables"). This module is the only way a service writes logs.
//! It enforces the log schema at run time, and the `log_schema_lint` test
//! enforces it on the source of every crate in the services workspace.
//!
//! What the layer writes, one JSON object per line:
//!
//! ```text
//! {"level":"info","target":"zaru_service::serve","fields":{"message":"listening","port":8080}}
//! ```
//!
//! The rules, each enforced here at run time:
//!
//! - Only events whose target starts with `zaru` are written. Events from
//!   libraries (whose messages this crate does not control) are dropped
//!   and counted in `zaru_log_events_dropped_total`.
//! - Only fields named in [`LOG_SCHEMA`], with the value kind it gives, are
//!   written. Any other field, or a value of the wrong kind, is dropped and
//!   counted in `zaru_log_fields_dropped_total`. Values recorded with `?`
//!   (`Debug`) or `%` (`Display`) are dropped, except the message.
//! - Strings are short and plain: at most [`MAX_STR_LEN`] bytes of printable
//!   ASCII, else the field is dropped.
//! - Span fields are never written; only the event's own fields are.
//! - No timestamp is written: a per-event time would be per-request timing.
//!   The log collector's ingestion time is the only clock.
//! - Panics write a fixed event with no payload and no location (the
//!   payload may carry data).
//!
//! The lint adds what run time cannot see: messages and string fields must
//! be string literals (no interpolation), no `println!`-style output, no
//! `#[instrument]` that records arguments, and no code that reads a peer
//! address or a forwarding header.

use std::fmt::{self, Write as _};
use std::io::Write;
use std::sync::{Arc, Mutex};

use tracing::field::{Field, Visit};
use tracing::level_filters::LevelFilter;
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::Registry;
use tracing_subscriber::layer::{Context, Layer, SubscriberExt};

use crate::metrics::Metrics;

/// The kind of value a schema field may carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    /// A short plain string. The lint requires a string literal, except for
    /// the fields in [`DYNAMIC_STR_FIELDS`].
    Str,
    /// An unsigned integer: a count, a status code, a port.
    U64,
    /// A boolean.
    Bool,
}

/// The log schema: every field a Zaru service may log, and its kind.
///
/// Adding a field is a schema change and goes through review of this file
/// (a protected path). Never add a field that can hold an identifier, a
/// pseudonym, a nullifier, an IP address, a user agent, a request path with
/// its parameters, or a per-request time.
pub const LOG_SCHEMA: &[(&str, FieldKind)] = &[
    ("message", FieldKind::Str),
    ("component", FieldKind::Str),
    ("error_kind", FieldKind::Str),
    // A route template as the router declares it (`/v1/records/{addr}`),
    // never the request path.
    ("route", FieldKind::Str),
    ("status", FieldKind::U64),
    ("port", FieldKind::U64),
    ("count", FieldKind::U64),
    ("ok", FieldKind::Bool),
];

/// String fields whose value may be an expression rather than a literal.
/// `route` takes the matched route template (from axum's `MatchedPath`).
pub const DYNAMIC_STR_FIELDS: &[&str] = &["route"];

/// The target prefix of events that are written.
pub const TARGET_PREFIX: &str = "zaru";

/// Longest string value written, in bytes.
pub const MAX_STR_LEN: usize = 128;

/// Look a field up in [`LOG_SCHEMA`].
pub fn schema_kind(name: &str) -> Option<FieldKind> {
    LOG_SCHEMA
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, kind)| *kind)
}

fn plain(s: &str) -> bool {
    s.len() <= MAX_STR_LEN && s.bytes().all(|b| (0x20..0x7f).contains(&b))
}

fn target_allowed(target: &str) -> bool {
    target == TARGET_PREFIX
        || target
            .strip_prefix(TARGET_PREFIX)
            .is_some_and(|rest| rest.starts_with('_') || rest.starts_with("::"))
}

/// Where the layer writes. Shared so tests can read what was written.
pub type SharedWriter = Arc<Mutex<dyn Write + Send>>;

/// The privacy-safe log layer.
pub struct SchemaLayer {
    writer: SharedWriter,
    metrics: Arc<Metrics>,
    max_level: LevelFilter,
}

impl SchemaLayer {
    /// A layer that writes events at `max_level` and above to `writer`.
    pub fn new(writer: SharedWriter, metrics: Arc<Metrics>, max_level: LevelFilter) -> Self {
        Self {
            writer,
            metrics,
            max_level,
        }
    }
}

enum Value {
    Str(String),
    U64(u64),
    Bool(bool),
}

struct SchemaVisitor {
    fields: Vec<(&'static str, Value)>,
    dropped: u64,
}

impl SchemaVisitor {
    fn accept(&mut self, field: &Field, kind: FieldKind, value: Value) {
        let name = field.name();
        let ok = schema_kind(name) == Some(kind)
            && match &value {
                Value::Str(s) => plain(s),
                _ => true,
            };
        if ok {
            self.fields.push((name, value));
        } else {
            self.dropped += 1;
        }
    }
}

impl Visit for SchemaVisitor {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.accept(field, FieldKind::Str, Value::Str(value.to_owned()));
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        self.accept(field, FieldKind::U64, Value::U64(value));
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        match u64::try_from(value) {
            Ok(v) => self.accept(field, FieldKind::U64, Value::U64(v)),
            Err(_) => self.dropped += 1,
        }
    }

    fn record_bool(&mut self, field: &Field, value: bool) {
        self.accept(field, FieldKind::Bool, Value::Bool(value));
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        // The message arrives as format arguments; the lint requires a plain
        // literal. Every other Debug or Display value is dropped.
        if field.name() == "message" {
            let mut s = String::new();
            if write!(s, "{value:?}").is_ok() {
                self.accept(field, FieldKind::Str, Value::Str(s));
                return;
            }
        }
        self.dropped += 1;
    }

    fn record_f64(&mut self, _field: &Field, _value: f64) {
        self.dropped += 1;
    }

    fn record_i128(&mut self, _field: &Field, _value: i128) {
        self.dropped += 1;
    }

    fn record_u128(&mut self, _field: &Field, _value: u128) {
        self.dropped += 1;
    }

    fn record_bytes(&mut self, _field: &Field, _value: &[u8]) {
        self.dropped += 1;
    }

    fn record_error(&mut self, _field: &Field, _value: &(dyn std::error::Error + 'static)) {
        // Error text often carries addresses or input; log `error_kind`.
        self.dropped += 1;
    }
}

fn push_json_str(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            // `plain` already refused control characters; escape anyway.
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn level_name(level: &Level) -> &'static str {
    match *level {
        Level::ERROR => "error",
        Level::WARN => "warn",
        Level::INFO => "info",
        Level::DEBUG => "debug",
        Level::TRACE => "trace",
    }
}

impl<S: Subscriber> Layer<S> for SchemaLayer {
    fn on_event(&self, event: &Event<'_>, _ctx: Context<'_, S>) {
        let meta = event.metadata();
        if *meta.level() > self.max_level {
            return;
        }
        if !target_allowed(meta.target()) {
            self.metrics.log_event_dropped();
            return;
        }
        let mut visitor = SchemaVisitor {
            fields: Vec::new(),
            dropped: 0,
        };
        event.record(&mut visitor);
        if visitor.dropped > 0 {
            self.metrics.log_fields_dropped(visitor.dropped);
        }

        let mut line = String::with_capacity(128);
        line.push_str("{\"level\":\"");
        line.push_str(level_name(meta.level()));
        line.push_str("\",\"target\":");
        push_json_str(&mut line, meta.target());
        line.push_str(",\"fields\":{");
        for (i, (name, value)) in visitor.fields.iter().enumerate() {
            if i > 0 {
                line.push(',');
            }
            push_json_str(&mut line, name);
            line.push(':');
            match value {
                Value::Str(s) => push_json_str(&mut line, s),
                Value::U64(v) => {
                    let _ = write!(line, "{v}");
                }
                Value::Bool(v) => line.push_str(if *v { "true" } else { "false" }),
            }
        }
        line.push_str("}}\n");

        if let Ok(mut w) = self.writer.lock() {
            // A failed write loses one log line; there is nowhere safe to
            // report it, so it is dropped.
            let _ = w.write_all(line.as_bytes());
            let _ = w.flush();
        }
    }
}

/// The log level from `ZARU_LOG` (`error`, `warn`, `info`, `debug`, `trace`
/// or `off`); `info` when unset. An unknown value is an error: a service
/// must not start with a log level it did not ask for.
pub fn level_from_env() -> Result<LevelFilter, String> {
    match std::env::var("ZARU_LOG") {
        Err(std::env::VarError::NotPresent) => Ok(LevelFilter::INFO),
        Err(std::env::VarError::NotUnicode(_)) => Err("ZARU_LOG is not valid UTF-8".to_owned()),
        Ok(v) => v
            .parse::<LevelFilter>()
            .map_err(|_| "ZARU_LOG must be one of error, warn, info, debug, trace, off".to_owned()),
    }
}

/// A subscriber with only the schema layer.
pub fn subscriber(layer: SchemaLayer) -> impl Subscriber + Send + Sync {
    Registry::default().with(layer)
}

/// Install the schema layer, writing to stdout, as the global subscriber,
/// and a panic hook that logs a fixed event without the panic's payload.
pub fn init(metrics: Arc<Metrics>, max_level: LevelFilter) -> Result<(), String> {
    let writer: SharedWriter = Arc::new(Mutex::new(std::io::stdout()));
    tracing::subscriber::set_global_default(subscriber(SchemaLayer::new(
        writer, metrics, max_level,
    )))
    .map_err(|_| "a global log subscriber is already set".to_owned())?;
    std::panic::set_hook(Box::new(|_info| {
        tracing::error!(error_kind = "panic", "a thread panicked");
    }));
    Ok(())
}
