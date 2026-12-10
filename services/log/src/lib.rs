// SPDX-License-Identifier: AGPL-3.0-only

//! Zaru's log crate (E0.4; threat model S-9).
//!
//! The server must never learn identities or IP addresses, so it never logs
//! identifiers, pseudonyms, nullifiers, IPs or per-user timing (CLAUDE.md,
//! "Non-negotiables"). This crate is the only way a Zaru service writes a
//! log line, and the guarantee lives in its types, not in a scan of the
//! source:
//!
//! - **Only this crate depends on `tracing`.** No other crate in the
//!   services workspace has `tracing`, `log` or any other logging crate in
//!   its dependency graph (checked over `cargo tree` by
//!   `tests/structure.rs`), so no other crate can reach a logging macro,
//!   under any name or through any re-export. This crate re-exports nothing
//!   from `tracing`.
//! - **Events are typed.** An [`Event`] holds a message, a component, an
//!   error kind and a route, each an entry of a [`Catalog`]: a closed set of
//!   strings fixed at compile time (the entries are an associated `const`,
//!   and a `const` cannot hold a value computed at run time). Its other
//!   fields are a [`StatusClass`] (five values), a [`CountBucket`] (six
//!   values) and a [`Port`] that only a bound listener can produce. There is
//!   no field that takes a `&str`, a `String`, a number or anything
//!   `Display`, so request data, an identifier or an address cannot be put
//!   into an event.
//! - **Only events this crate emits are written.** [`Event::emit`] hands the
//!   event to the layer through a private thread-local; the layer writes
//!   only that event and never reads a `tracing` field. An event from any
//!   other source (a library, or a crate named like ours) is dropped and
//!   counted in a [`DropCounter`].
//! - **No timestamp is written:** a per-event time would be per-request
//!   timing. The log collector's ingestion time is the only clock (owner
//!   question E0.4-2).
//! - **Panics write a fixed event,** with no payload and no location; this
//!   crate owns the panic hook (clippy refuses `set_hook` elsewhere).
//!
//! What a line looks like:
//!
//! ```text
//! {"level":"info","message":"listening","component":"public","port":8080}
//! ```
//!
//! Known limit: a service chooses which entry of a catalog to log, so code
//! that picks entries from secret data (`if id & 1 == 1 { A } else { B }`)
//! leaks a few bits per field: at most 5, since a catalog holds at most
//! [`MAX_ENTRIES`] entries (a hand-written catalog with more is never
//! written). Spread over many events that is still a channel; it needs
//! deliberate misuse, and the review and red team of each service look for
//! it.

use std::cell::Cell;
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use tracing::Subscriber;
use tracing_subscriber::Registry;
use tracing_subscriber::layer::{Context, Layer, SubscriberExt};

/// The `tracing` target of the events this crate emits.
const TARGET: &str = "zaru";

/// Written in place of a catalog entry that fails [`entry_is_plain`] (only
/// a hand-written `Catalog` impl can have one; [`catalog!`] refuses them).
const INVALID_ENTRY: &str = "invalid catalog entry";

/// Longest catalog entry, in bytes.
pub const MAX_ENTRY_LEN: usize = 64;

/// Most entries in one catalog. A hand-written `Catalog` whose `index`
/// comes from data could otherwise encode an identifier in which entry is
/// chosen; with 32 entries one field carries at most 5 bits.
pub const MAX_ENTRIES: usize = 32;

/// Whether `s` may be a catalog entry: 1 to [`MAX_ENTRY_LEN`] bytes of
/// printable ASCII. A `const fn`, so the [`catalog!`] macro checks every
/// entry when the crate compiles.
pub const fn entry_is_plain(s: &str) -> bool {
    let b = s.as_bytes();
    if b.is_empty() || b.len() > MAX_ENTRY_LEN {
        return false;
    }
    let mut i = 0;
    while i < b.len() {
        if b[i] < 0x20 || b[i] > 0x7e {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether there are 1 to [`MAX_ENTRIES`] entries and every one passes
/// [`entry_is_plain`].
pub const fn entries_are_plain(entries: &[&str]) -> bool {
    if entries.is_empty() || entries.len() > MAX_ENTRIES {
        return false;
    }
    let mut i = 0;
    while i < entries.len() {
        if !entry_is_plain(entries[i]) {
            return false;
        }
        i += 1;
    }
    true
}

/// A closed set of strings fixed at compile time. Declare one with
/// [`catalog!`]. `ENTRIES` is an associated `const`, so it cannot hold a
/// value computed at run time (request data, an address, an identifier).
pub trait Catalog: Copy + 'static {
    /// The strings, one per value, in order.
    const ENTRIES: &'static [&'static str];
    /// The position of this value's string in [`Catalog::ENTRIES`].
    fn index(self) -> usize;
}

/// A catalog of log messages.
pub trait MessageText: Catalog {}

/// A catalog of component names (a listener, a subsystem).
pub trait ComponentName: Catalog {}

/// A catalog of error kinds. Log the kind, never the error's text: error
/// text often carries addresses or input.
pub trait ErrorKindName: Catalog {}

/// A service's route table: the route templates its router declares
/// (`/v1/records/{addr}`), never a request path. Build the router from the
/// same table, with [`RouteTemplate::template`], so the two cannot differ.
pub trait RouteTemplate: Catalog {
    /// The route template, for the router.
    fn template(self) -> &'static str {
        entry(self).unwrap_or("/")
    }
}

fn entry<T: Catalog>(value: T) -> Option<&'static str> {
    if T::ENTRIES.len() > MAX_ENTRIES {
        return None;
    }
    T::ENTRIES
        .get(value.index())
        .copied()
        .filter(|s| entry_is_plain(s))
}

/// Declare a catalog: an enum whose values each stand for a string fixed at
/// compile time. The kind after the colon is one of `MessageText`,
/// `ComponentName`, `ErrorKindName` or `RouteTemplate`.
///
/// ```
/// zaru_log::catalog! {
///     /// Messages of the records service.
///     pub enum RecordsMessage: MessageText {
///         Stored => "record stored",
///         Refused => "record refused",
///     }
/// }
/// zaru_log::Event::info(RecordsMessage::Stored).emit();
/// ```
///
/// Every entry is checked when the crate compiles: 1 to 64 bytes of
/// printable ASCII, and at most 32 entries.
#[macro_export]
macro_rules! catalog {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident : $kind:ident {
            $( $(#[$vmeta:meta])* $variant:ident => $text:literal ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        $vis enum $name {
            $( $(#[$vmeta])* $variant ),+
        }

        impl $crate::Catalog for $name {
            const ENTRIES: &'static [&'static str] = &[ $( $text ),+ ];
            fn index(self) -> usize {
                self as usize
            }
        }

        impl $crate::$kind for $name {}

        const _: () = assert!(
            $crate::entries_are_plain(<$name as $crate::Catalog>::ENTRIES),
            "a catalog has 1 to 32 entries of 1 to 64 bytes of printable ASCII"
        );
    };
}

/// The level of an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Something failed.
    Error,
    /// Something is wrong but the service goes on.
    Warn,
    /// Normal operation.
    Info,
    /// Detail for operators.
    Debug,
}

impl Level {
    fn name(self) -> &'static str {
        match self {
            Level::Error => "error",
            Level::Warn => "warn",
            Level::Info => "info",
            Level::Debug => "debug",
        }
    }
}

/// The most detailed level written (`ZARU_LOG`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaxLevel {
    /// Nothing is written.
    Off,
    /// Errors only.
    Error,
    /// Warnings and errors.
    Warn,
    /// The default.
    Info,
    /// Everything.
    Debug,
}

/// `ZARU_LOG` holds a value that is not a level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelError;

impl MaxLevel {
    /// Parse `error`, `warn`, `info`, `debug` or `off`.
    pub fn parse(s: &str) -> Result<Self, LevelError> {
        match s {
            "off" => Ok(MaxLevel::Off),
            "error" => Ok(MaxLevel::Error),
            "warn" => Ok(MaxLevel::Warn),
            "info" => Ok(MaxLevel::Info),
            "debug" => Ok(MaxLevel::Debug),
            _ => Err(LevelError),
        }
    }

    /// The level from `ZARU_LOG`; `info` when unset. An unknown value is an
    /// error: a service must not start with a log level it did not ask for.
    pub fn from_env() -> Result<Self, LevelError> {
        match std::env::var("ZARU_LOG") {
            Err(std::env::VarError::NotPresent) => Ok(MaxLevel::Info),
            Err(std::env::VarError::NotUnicode(_)) => Err(LevelError),
            Ok(v) => Self::parse(&v),
        }
    }

    fn allows(self, level: Level) -> bool {
        let max = match self {
            MaxLevel::Off => return false,
            MaxLevel::Error => Level::Error,
            MaxLevel::Warn => Level::Warn,
            MaxLevel::Info => Level::Info,
            MaxLevel::Debug => Level::Debug,
        };
        level <= max
    }
}

/// The class of an HTTP status code: five values, never the code itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StatusClass {
    /// 1xx.
    Informational,
    /// 2xx.
    Success,
    /// 3xx.
    Redirection,
    /// 4xx.
    ClientError,
    /// 5xx, and anything out of range.
    ServerError,
}

impl StatusClass {
    /// The class of `code`.
    pub fn of(code: u16) -> Self {
        match code {
            100..=199 => StatusClass::Informational,
            200..=299 => StatusClass::Success,
            300..=399 => StatusClass::Redirection,
            400..=499 => StatusClass::ClientError,
            _ => StatusClass::ServerError,
        }
    }

    /// The label: `1xx` to `5xx`.
    pub fn label(self) -> &'static str {
        match self {
            StatusClass::Informational => "1xx",
            StatusClass::Success => "2xx",
            StatusClass::Redirection => "3xx",
            StatusClass::ClientError => "4xx",
            StatusClass::ServerError => "5xx",
        }
    }
}

/// A count, in one of six buckets: never the number itself, so an
/// identifier or a time cannot be passed off as a count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountBucket {
    /// 0.
    Zero,
    /// 1.
    One,
    /// 2 to 9.
    Few,
    /// 10 to 99.
    Tens,
    /// 100 to 999.
    Hundreds,
    /// 1000 or more.
    Many,
}

impl CountBucket {
    /// The bucket of `n`.
    pub fn of(n: u64) -> Self {
        match n {
            0 => CountBucket::Zero,
            1 => CountBucket::One,
            2..=9 => CountBucket::Few,
            10..=99 => CountBucket::Tens,
            100..=999 => CountBucket::Hundreds,
            _ => CountBucket::Many,
        }
    }

    fn label(self) -> &'static str {
        match self {
            CountBucket::Zero => "0",
            CountBucket::One => "1",
            CountBucket::Few => "2-9",
            CountBucket::Tens => "10-99",
            CountBucket::Hundreds => "100-999",
            CountBucket::Many => "1000+",
        }
    }
}

/// The port a listener of this process is bound to. Only a bound listener
/// produces one, so a client's port (or any other number) cannot be logged
/// as a port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Port(u16);

impl Port {
    /// The local port of `listener`.
    pub fn of_listener(listener: &tokio::net::TcpListener) -> std::io::Result<Self> {
        Ok(Port(listener.local_addr()?.port()))
    }
}

/// One log event. Build it with a level constructor and the field methods,
/// then [`Event::emit`] it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    level: Level,
    message: &'static str,
    component: Option<&'static str>,
    error_kind: Option<&'static str>,
    route: Option<&'static str>,
    status: Option<StatusClass>,
    port: Option<Port>,
    count: Option<CountBucket>,
}

/// The messages and error kinds this crate logs itself.
mod own {
    crate::catalog! {
        pub enum LogMessage: MessageText {
            ThreadPanicked => "a thread panicked",
        }
    }
    crate::catalog! {
        pub enum LogErrorKind: ErrorKindName {
            Panic => "panic",
        }
    }
}

impl Event {
    /// An event at `level`.
    pub fn new(level: Level, message: impl MessageText) -> Self {
        Self {
            level,
            message: entry(message).unwrap_or(INVALID_ENTRY),
            component: None,
            error_kind: None,
            route: None,
            status: None,
            port: None,
            count: None,
        }
    }

    /// An error event.
    pub fn error(message: impl MessageText) -> Self {
        Self::new(Level::Error, message)
    }

    /// A warning event.
    pub fn warn(message: impl MessageText) -> Self {
        Self::new(Level::Warn, message)
    }

    /// An info event.
    pub fn info(message: impl MessageText) -> Self {
        Self::new(Level::Info, message)
    }

    /// A debug event.
    pub fn debug(message: impl MessageText) -> Self {
        Self::new(Level::Debug, message)
    }

    /// Add the component.
    pub fn component(mut self, component: impl ComponentName) -> Self {
        self.component = entry(component);
        self
    }

    /// Add the error kind.
    pub fn error_kind(mut self, kind: impl ErrorKindName) -> Self {
        self.error_kind = entry(kind);
        self
    }

    /// Add the route template.
    pub fn route(mut self, route: impl RouteTemplate) -> Self {
        self.route = entry(route);
        self
    }

    /// Add the status class.
    pub fn status(mut self, status: StatusClass) -> Self {
        self.status = Some(status);
        self
    }

    /// Add a listener's port.
    pub fn port(mut self, port: Port) -> Self {
        self.port = Some(port);
        self
    }

    /// Add a count bucket.
    pub fn count(mut self, count: CountBucket) -> Self {
        self.count = Some(count);
        self
    }

    /// Write the event, if the installed layer's level allows it.
    pub fn emit(self) {
        // The layer takes the event from here; it never reads tracing
        // fields. `try_with`: a thread being torn down has no thread-local
        // left, and logging must never panic.
        if PENDING.try_with(|p| p.set(Some(self))).is_err() {
            return;
        }
        match self.level {
            Level::Error => tracing::event!(target: TARGET, tracing::Level::ERROR, "zaru_log"),
            Level::Warn => tracing::event!(target: TARGET, tracing::Level::WARN, "zaru_log"),
            Level::Info => tracing::event!(target: TARGET, tracing::Level::INFO, "zaru_log"),
            Level::Debug => tracing::event!(target: TARGET, tracing::Level::DEBUG, "zaru_log"),
        }
        let _ = PENDING.try_with(|p| p.set(None));
    }

    fn render(&self) -> String {
        let mut line = String::with_capacity(128);
        line.push_str("{\"level\":\"");
        line.push_str(self.level.name());
        line.push('"');
        push_str_field(&mut line, "message", Some(self.message));
        push_str_field(&mut line, "component", self.component);
        push_str_field(&mut line, "error_kind", self.error_kind);
        push_str_field(&mut line, "route", self.route);
        push_str_field(&mut line, "status", self.status.map(StatusClass::label));
        push_str_field(&mut line, "count", self.count.map(CountBucket::label));
        if let Some(Port(p)) = self.port {
            line.push_str(",\"port\":");
            line.push_str(&p.to_string());
        }
        line.push_str("}\n");
        line
    }
}

thread_local! {
    /// The event being emitted on this thread, from `Event::emit` to the
    /// layer. Private: nothing outside this crate can put an event here.
    static PENDING: Cell<Option<Event>> = const { Cell::new(None) };
}

fn push_str_field(out: &mut String, name: &str, value: Option<&str>) {
    let Some(value) = value else { return };
    out.push_str(",\"");
    out.push_str(name);
    out.push_str("\":\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            // Catalog entries are printable ASCII; anything else is dropped.
            c if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            _ => {}
        }
    }
    out.push('"');
}

/// Counts events the layer dropped because they did not come from
/// [`Event::emit`] (a library's events, for example).
#[derive(Debug, Default)]
pub struct DropCounter(AtomicU64);

impl DropCounter {
    /// Events dropped so far.
    pub fn total(&self) -> u64 {
        self.0.load(Ordering::Relaxed)
    }

    fn add(&self) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

/// Where the layer writes. Shared so tests can read what was written.
pub type SharedWriter = Arc<Mutex<dyn Write + Send>>;

/// The log layer: writes events from [`Event::emit`] and drops the rest.
pub struct SchemaLayer {
    writer: SharedWriter,
    drops: Arc<DropCounter>,
    max: MaxLevel,
}

impl SchemaLayer {
    /// A layer that writes events at `max` and above to `writer`.
    pub fn new(writer: SharedWriter, drops: Arc<DropCounter>, max: MaxLevel) -> Self {
        Self { writer, drops, max }
    }
}

impl<S: Subscriber> Layer<S> for SchemaLayer {
    fn on_event(&self, event: &tracing::Event<'_>, _ctx: Context<'_, S>) {
        let pending = PENDING.try_with(Cell::take).ok().flatten();
        let ours = match pending {
            Some(ev) if event.metadata().target() == TARGET => ev,
            _ => {
                self.drops.add();
                return;
            }
        };
        if !self.max.allows(ours.level) {
            return;
        }
        let line = ours.render();
        if let Ok(mut w) = self.writer.lock() {
            // A failed write loses one log line; there is nowhere safe to
            // report it, so it is dropped.
            let _ = w.write_all(line.as_bytes());
            let _ = w.flush();
        }
    }
}

/// Run `f` with `layer` as this thread's subscriber (for tests).
pub fn with_layer<R>(layer: SchemaLayer, f: impl FnOnce() -> R) -> R {
    tracing::subscriber::with_default(Registry::default().with(layer), f)
}

/// A global log subscriber is already set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InitError;

/// Install the panic hook, then the log layer, writing to stdout, as the
/// global subscriber. Call [`install_panic_hook`] first thing in `main`, so
/// that a panic before this call writes nothing either.
pub fn init(max: MaxLevel, drops: Arc<DropCounter>) -> Result<(), InitError> {
    install_panic_hook();
    tracing::subscriber::set_global_default(Registry::default().with(SchemaLayer::new(
        log_stream(),
        drops,
        max,
    )))
    .map_err(|_| InitError)
}

// Audited spot (log/tests/structure.rs): the one handle on stdout, the log
// stream, in the services workspace.
#[allow(clippy::disallowed_methods, clippy::disallowed_types)]
fn log_stream() -> SharedWriter {
    Arc::new(Mutex::new(std::io::stdout()))
}

/// Replace the panic hook with one that logs a fixed event: no payload and
/// no location, which may carry data. Before [`init`], the event goes
/// nowhere, so nothing is printed.
// Audited spot (log/tests/structure.rs): the one panic hook.
#[allow(clippy::disallowed_methods)]
pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(|_info| {
        Event::error(own::LogMessage::ThreadPanicked)
            .error_kind(own::LogErrorKind::Panic)
            .emit();
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_are_checked() {
        assert!(entry_is_plain("listening"));
        assert!(!entry_is_plain(""));
        assert!(!entry_is_plain("a\nb"));
        assert!(!entry_is_plain("caf\u{e9}"));
        assert!(!entry_is_plain(&"x".repeat(MAX_ENTRY_LEN + 1)));
        assert!(!entries_are_plain(&[]));
        assert!(entries_are_plain(&["a"; MAX_ENTRIES]));
        assert!(!entries_are_plain(&["a"; MAX_ENTRIES + 1]));
    }
}
