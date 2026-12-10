// SPDX-License-Identifier: AGPL-3.0-only

//! Zaru's log crate (E0.4; threat model S-9).
//!
//! The server must never learn identities or IP addresses, so it never logs
//! identifiers, pseudonyms, nullifiers, IPs or per-user timing (CLAUDE.md,
//! "Non-negotiables"). This crate is the only way a Zaru service writes a
//! log line, and the guarantee lives in its types, not in a scan of the
//! source:
//!
//! - **What the runtime guarantee covers.** A service's `main` is one
//!   call, `zaru_service::run`, and the service's routes and catalogs are
//!   built inside it, by closures (`log/tests/structure.rs` checks the
//!   shape of every `main`). `run`'s first act is
//!   [`silence_std_streams`]: file descriptors 0, 1 and 2 are pointed at
//!   `/dev/null` before the async runtime or any code of the service runs.
//!   So what is *written to those descriptors*, by `println!`, a panic
//!   message, an allocation-failure or stack-overflow message, a child
//!   process, a `Result` returned from `main` or anything else, goes
//!   nowhere. Its second act is [`harden_process`]: no core dump (the core
//!   size limit is 0, and on Linux the process is not dumpable, which also
//!   hides `/proc/<pid>` details from other users). This crate writes log
//!   lines to one dedicated sink, a Unix stream socket named by
//!   `ZARU_LOG_SOCKET` ([`sink_from_env`]), and nothing else in the
//!   workspace opens it.
//! - **What it does not cover.** State the operating system keeps and shows
//!   without a write to a descriptor: a thread's name (shown by `ps`,
//!   `/proc` and crash reports), the exit status, and the process's
//!   arguments and environment (the operator's configuration). Build checks
//!   refuse the accidental ways to set the first two: clippy refuses naming
//!   a thread (`std::thread::Builder::name`, tokio's `thread_name` and
//!   `thread_name_fn`) and ending the process (`std::process::exit`,
//!   `std::process::abort`), and `run` exits only with fixed codes. Other
//!   channels a service's code could open on purpose (a socket, syslog, a
//!   catalog entry chosen from data) are review scope. macOS crash reports
//!   are a concern of a developer's machine, not of production. ADR-0081
//!   has the full list.
//! - **Every line matches a strict schema built only from catalog values.**
//!   [`Schema::validate`] accepts a line only if it has exactly the shape
//!   below and every value is an entry of a catalog the service declared
//!   (or a configured listener port). The layer validates each line before
//!   writing it, and the log collector runs the same check, so free text
//!   cannot reach the log store even if code writes to the sink directly.
//! - **Only this crate depends on `tracing`.** No other crate in the
//!   services workspace has `tracing`, `log` or any other logging crate in
//!   its dependency graph (checked over `cargo tree` by
//!   `tests/structure.rs`), so no other crate can reach a logging macro,
//!   under any name or through any re-export. This crate re-exports nothing
//!   from `tracing`.
//! - **Events are typed.** An [`Event`] holds a message, a component, an
//!   error kind and a route, each an entry of a [`Catalog`]: a closed set of
//!   strings fixed at compile time (the entries are an associated `const`,
//!   and a `const` cannot hold a value computed at run time). `Catalog` is
//!   sealed: only [`catalog!`] implements it (`tests/structure.rs` refuses a
//!   hand-written impl). Its other fields are a [`StatusClass`] (five
//!   values), a [`CountBucket`] (six values) and a [`Port`] that only a
//!   configured listener can produce. There is no field that takes a
//!   `&str`, a `String`, a number or anything `Display`, so request data,
//!   an identifier or an address cannot be put into an event.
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
//! What a line looks like (the full grammar is at [`Schema::validate`]):
//!
//! ```text
//! {"level":"info","message":"listening","component":"public","port":8080}
//! ```
//!
//! Known limit: a service chooses which entry of a catalog to log, so code
//! that picks entries from secret data (`if id & 1 == 1 { A } else { B }`)
//! leaks bits. A catalog holds at most [`MAX_ENTRIES`] entries, so each of
//! the four catalog fields carries at most 5 bits; with the status class
//! (about 2.3 bits), the count bucket (about 2.6) and the port (one of the
//! configured listeners, 1 bit for two), one event carries at most about
//! 26 bits. Spread over a few events that is an identifier. It needs
//! deliberate misuse in Zaru's own code, and the review and red team of
//! each service look for it (ADR-0081).

use std::cell::Cell;
use std::collections::BTreeSet;
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use tracing::Subscriber;
use tracing_subscriber::Registry;
use tracing_subscriber::layer::{Context, Layer, SubscriberExt};

/// The `tracing` target of the events this crate emits.
const TARGET: &str = "zaru";

/// Written in place of a catalog entry that fails [`entry_is_plain`]
/// ([`catalog!`] refuses them when the crate compiles, so this is never
/// reached). Not in any [`Schema`], so the line is dropped, never written.
const INVALID_ENTRY: &str = "invalid catalog entry";

/// Not part of the API: the seal of [`Catalog`]. Only [`catalog!`] names
/// it; `tests/structure.rs` refuses any other mention in the workspace.
#[doc(hidden)]
pub mod __private {
    /// Implemented by [`catalog!`](crate::catalog) and nothing else.
    pub trait Sealed {}
}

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
/// [`catalog!`], the only way to implement it (the trait is sealed).
/// `ENTRIES` is an associated `const`, so it cannot hold a value computed
/// at run time (request data, an address, an identifier).
pub trait Catalog: __private::Sealed + Copy + 'static {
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

        impl $crate::__private::Sealed for $name {}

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

/// The listener ports from the configuration, fixed by [`init`] (from its
/// [`Schema`]) and never changed after.
static CONFIGURED_PORTS: OnceLock<BTreeSet<u16>> = OnceLock::new();

/// The port of one of this process's configured listeners. Only a listener
/// bound to a port in the configured set (the [`Schema`] given to [`init`])
/// produces one, so a client's port, a port bound from data, or any other
/// number cannot be logged as a port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Port(u16);

impl Port {
    /// The local port of `listener`, if it is one of the configured listener
    /// ports. `None` before [`init`], for an ephemeral port (configured as
    /// 0) and for any port not in the configuration.
    pub fn of_listener(listener: &tokio::net::TcpListener) -> Option<Self> {
        let port = listener.local_addr().ok()?.port();
        CONFIGURED_PORTS
            .get()
            .filter(|set| port != 0 && set.contains(&port))
            .map(|_| Port(port))
    }
}

/// The values a service's log lines may hold: the entries of the catalogs
/// it declared and its configured listener ports. [`Schema::validate`]
/// checks a line against them. The layer checks every line before writing
/// it, and the log collector runs the same check on what reaches the sink,
/// so a line that is not built from these values never reaches the store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schema {
    messages: BTreeSet<&'static str>,
    components: BTreeSet<&'static str>,
    error_kinds: BTreeSet<&'static str>,
    routes: BTreeSet<&'static str>,
    ports: BTreeSet<u16>,
}

/// A line does not match the log schema.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SchemaError;

impl Default for Schema {
    fn default() -> Self {
        Self::new()
    }
}

fn plain_entries<T: Catalog>() -> impl Iterator<Item = &'static str> {
    T::ENTRIES
        .iter()
        .take(MAX_ENTRIES)
        .copied()
        .filter(|e| entry_is_plain(e))
}

impl Schema {
    /// A schema holding this crate's own catalogs (the panic event) and
    /// nothing else.
    pub fn new() -> Self {
        Self {
            messages: BTreeSet::new(),
            components: BTreeSet::new(),
            error_kinds: BTreeSet::new(),
            routes: BTreeSet::new(),
            ports: BTreeSet::new(),
        }
        .messages::<own::LogMessage>()
        .error_kinds::<own::LogErrorKind>()
    }

    /// Add the entries of a message catalog.
    pub fn messages<T: MessageText>(mut self) -> Self {
        self.messages.extend(plain_entries::<T>());
        self
    }

    /// Add the entries of a component catalog.
    pub fn components<T: ComponentName>(mut self) -> Self {
        self.components.extend(plain_entries::<T>());
        self
    }

    /// Add the entries of an error-kind catalog.
    pub fn error_kinds<T: ErrorKindName>(mut self) -> Self {
        self.error_kinds.extend(plain_entries::<T>());
        self
    }

    /// Add the entries of a route table.
    pub fn routes<T: RouteTemplate>(mut self) -> Self {
        self.routes.extend(plain_entries::<T>());
        self
    }

    /// Add a configured listener port. Port 0 (an ephemeral port) is never
    /// added: its number is not known from the configuration.
    pub fn port(mut self, port: u16) -> Self {
        if port != 0 {
            self.ports.insert(port);
        }
        self
    }

    /// Accept `line` (without its newline) only if it matches the schema
    /// exactly:
    ///
    /// ```text
    /// {"level":L,"message":M[,"component":C][,"error_kind":E][,"route":R]
    ///  [,"status":S][,"count":N][,"port":P]}
    /// ```
    ///
    /// on one line, with no spaces, the fields in that order, where `L` is
    /// `"error"`, `"warn"`, `"info"` or `"debug"`; `M`, `C`, `E` and `R` are
    /// JSON strings (only `\"` and `\\` escaped) whose value is an entry
    /// of a message, component, error-kind or route catalog in this schema;
    /// `S` is `"1xx"` to `"5xx"`; `N` is a count bucket label; and `P` is a
    /// configured port in decimal, without leading zeros. Anything else,
    /// free text included, is refused.
    pub fn validate(&self, line: &str) -> Result<(), SchemaError> {
        let mut p = LineParser {
            s: line.as_bytes(),
            i: 0,
        };
        p.literal("{\"level\":")?;
        let level = p.string()?;
        if !["error", "warn", "info", "debug"].contains(&level.as_str()) {
            return Err(SchemaError);
        }
        p.literal(",\"message\":")?;
        if !self.messages.contains(p.string()?.as_str()) {
            return Err(SchemaError);
        }
        for (key, set) in [
            (",\"component\":", &self.components),
            (",\"error_kind\":", &self.error_kinds),
            (",\"route\":", &self.routes),
        ] {
            if p.optional(key) && !set.contains(p.string()?.as_str()) {
                return Err(SchemaError);
            }
        }
        if p.optional(",\"status\":") {
            let v = p.string()?;
            if ![
                StatusClass::Informational,
                StatusClass::Success,
                StatusClass::Redirection,
                StatusClass::ClientError,
                StatusClass::ServerError,
            ]
            .iter()
            .any(|c| c.label() == v)
            {
                return Err(SchemaError);
            }
        }
        if p.optional(",\"count\":") {
            let v = p.string()?;
            if ![
                CountBucket::Zero,
                CountBucket::One,
                CountBucket::Few,
                CountBucket::Tens,
                CountBucket::Hundreds,
                CountBucket::Many,
            ]
            .iter()
            .any(|c| c.label() == v)
            {
                return Err(SchemaError);
            }
        }
        if p.optional(",\"port\":") && !self.ports.contains(&p.port()?) {
            return Err(SchemaError);
        }
        p.literal("}")?;
        if p.i == p.s.len() {
            Ok(())
        } else {
            Err(SchemaError)
        }
    }
}

/// A cursor over one log line, for [`Schema::validate`].
struct LineParser<'a> {
    s: &'a [u8],
    i: usize,
}

impl LineParser<'_> {
    fn literal(&mut self, lit: &str) -> Result<(), SchemaError> {
        if self.optional(lit) {
            Ok(())
        } else {
            Err(SchemaError)
        }
    }

    fn optional(&mut self, lit: &str) -> bool {
        let lit = lit.as_bytes();
        if self.s[self.i..].starts_with(lit) {
            self.i += lit.len();
            true
        } else {
            false
        }
    }

    /// A JSON string of printable ASCII in which only `"` and `\` are
    /// escaped; its value must pass [`entry_is_plain`].
    fn string(&mut self) -> Result<String, SchemaError> {
        self.literal("\"")?;
        let mut out = String::new();
        loop {
            let b = *self.s.get(self.i).ok_or(SchemaError)?;
            self.i += 1;
            match b {
                b'"' => break,
                b'\\' => {
                    let e = *self.s.get(self.i).ok_or(SchemaError)?;
                    self.i += 1;
                    if e != b'"' && e != b'\\' {
                        return Err(SchemaError);
                    }
                    out.push(char::from(e));
                }
                0x20..=0x7e => out.push(char::from(b)),
                _ => return Err(SchemaError),
            }
        }
        if entry_is_plain(&out) {
            Ok(out)
        } else {
            Err(SchemaError)
        }
    }

    /// A port: 1 to 5 decimal digits, no leading zero, at most 65535.
    fn port(&mut self) -> Result<u16, SchemaError> {
        let start = self.i;
        while self.i < self.s.len() && self.s[self.i].is_ascii_digit() && self.i - start < 6 {
            self.i += 1;
        }
        let digits = &self.s[start..self.i];
        if digits.is_empty() || digits.len() > 5 || digits[0] == b'0' {
            return Err(SchemaError);
        }
        std::str::from_utf8(digits)
            .ok()
            .and_then(|d| d.parse().ok())
            .ok_or(SchemaError)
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

/// Counts log events the layer dropped: events that did not come from
/// [`Event::emit`] (a library's events, for example), lines that failed
/// the schema, and lines the sink did not take whole (a failed or partial
/// write).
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

/// The log layer: writes events from [`Event::emit`] that pass the schema,
/// and drops the rest.
pub struct SchemaLayer {
    writer: SharedWriter,
    drops: Arc<DropCounter>,
    max: MaxLevel,
    schema: Schema,
    /// The last write stopped part way through a line (changed only while
    /// the writer's lock is held).
    torn: AtomicBool,
}

impl SchemaLayer {
    /// A layer that writes events at `max` and above, each line checked
    /// against `schema`, to `writer`.
    pub fn new(
        writer: SharedWriter,
        drops: Arc<DropCounter>,
        max: MaxLevel,
        schema: Schema,
    ) -> Self {
        Self {
            writer,
            drops,
            max,
            schema,
            torn: AtomicBool::new(false),
        }
    }
}

/// Write `line` (which ends in a newline) to `w`, after a newline first if
/// `resync`. Returns whether the whole line was written, and whether the
/// sink is now part way through a line (a fragment, or a resync newline
/// that never went out).
fn write_line(w: &mut dyn Write, line: &[u8], resync: bool) -> (bool, bool) {
    let start = usize::from(resync);
    let mut buf = Vec::with_capacity(start + line.len());
    if resync {
        buf.push(b'\n');
    }
    buf.extend_from_slice(line);
    let mut written = 0;
    while written < buf.len() {
        match w.write(&buf[written..]) {
            Ok(0) => break,
            Ok(n) => written += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
    if written == buf.len() {
        return (w.flush().is_ok(), false);
    }
    // Failed part way. The sink is mid-line if a fragment of the line went
    // out, or if the newline owed from before did not.
    let torn = (written == 0 && resync) || (written > start && written < buf.len());
    (false, torn)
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
        // Belt and braces: the line was built from catalog values, but only
        // a line the schema accepts is written.
        if self.schema.validate(&line[..line.len() - 1]).is_err() {
            self.drops.add();
            return;
        }
        let Ok(mut w) = self.writer.lock() else {
            self.drops.add();
            return;
        };
        // A failed or partial write loses the line: there is nowhere safe
        // to report it, so it is counted. After a partial write the sink
        // holds a fragment with no newline; the next write starts with a
        // newline, so the collector, which splits on newlines and drops a
        // line that fails the schema, loses only the fragment.
        let resync = self.torn.load(Ordering::Relaxed);
        let (ok, torn) = write_line(&mut *w, line.as_bytes(), resync);
        self.torn.store(torn, Ordering::Relaxed);
        if !ok {
            self.drops.add();
        }
    }
}

/// Run `f` with `layer` as this thread's subscriber (for tests).
pub fn with_layer<R>(layer: SchemaLayer, f: impl FnOnce() -> R) -> R {
    tracing::subscriber::with_default(Registry::default().with(layer), f)
}

/// A global log subscriber, or the configured ports, are already set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InitError;

/// Install the panic hook, fix the configured listener ports from `schema`,
/// then install the log layer, writing lines that pass `schema` to `sink`,
/// as the global subscriber. Call it once, after [`silence_std_streams`].
pub fn init(
    max: MaxLevel,
    sink: SharedWriter,
    schema: Schema,
    drops: Arc<DropCounter>,
) -> Result<(), InitError> {
    install_panic_hook();
    CONFIGURED_PORTS
        .set(schema.ports.clone())
        .map_err(|_| InitError)?;
    tracing::subscriber::set_global_default(
        Registry::default().with(SchemaLayer::new(sink, drops, max, schema)),
    )
    .map_err(|_| InitError)
}

/// The environment variable that names the log sink: the path of a Unix
/// stream socket the log collector listens on.
pub const SINK_ENV: &str = "ZARU_LOG_SOCKET";

/// The log sink could not be opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SinkError {
    /// `ZARU_LOG_SOCKET` is not set.
    Unset,
    /// The socket could not be connected.
    Connect,
}

/// Connect to the sink named by `ZARU_LOG_SOCKET`. Unset is an error: a
/// service must not start without the place its logs go (with `ZARU_LOG`
/// at `off`, the service needs no sink: see [`MaxLevel`]).
pub fn sink_from_env() -> Result<SharedWriter, SinkError> {
    let path = std::env::var_os(SINK_ENV).ok_or(SinkError::Unset)?;
    connect_sink(std::path::Path::new(&path)).map_err(|_| SinkError::Connect)
}

/// A sink that drops every line, for a service run with `ZARU_LOG=off`.
pub fn no_sink() -> SharedWriter {
    Arc::new(Mutex::new(std::io::sink()))
}

/// Connect to the log sink at `path`: a Unix stream socket, one line per
/// event. The read half is shut: the sink only receives. A write that
/// blocks for more than a second fails, and that line is lost and counted
/// in the [`DropCounter`]. The stream is opened once, at start, and never
/// reopened: if the collector goes away, every later line is lost (and
/// counted) until the service restarts. After a partial write the next
/// line starts with a newline; the collector splits on newlines and drops
/// any line that fails [`Schema::validate`], so it loses only the
/// fragment.
#[cfg(unix)]
pub fn connect_sink(path: &std::path::Path) -> std::io::Result<SharedWriter> {
    let stream = std::os::unix::net::UnixStream::connect(path)?;
    stream.set_write_timeout(Some(std::time::Duration::from_secs(1)))?;
    stream.shutdown(std::net::Shutdown::Read)?;
    Ok(Arc::new(Mutex::new(stream)))
}

/// Connect to the log sink at `path`: services run only on Unix.
#[cfg(not(unix))]
pub fn connect_sink(_path: &std::path::Path) -> std::io::Result<SharedWriter> {
    Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
}

/// The standard streams could not be pointed at `/dev/null`. The service
/// must not start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SilenceError;

/// Point file descriptors 0, 1 and 2 at `/dev/null`, so that anything
/// written to stdin, stdout or stderr from here on, by any code in the
/// process or by a child process, goes nowhere. `zaru_service::run` calls
/// it first, before the runtime or any other code runs.
// Audited spot (log/tests/structure.rs): the one file this crate opens.
#[cfg(unix)]
#[allow(clippy::disallowed_methods)]
pub fn silence_std_streams() -> Result<(), SilenceError> {
    use std::os::fd::AsRawFd;
    let null = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/null")
        .map_err(|_| SilenceError)?;
    for fd in 0..=2 {
        if !point_fd_at(null.as_raw_fd(), fd) {
            return Err(SilenceError);
        }
    }
    Ok(())
}

/// Services run only on Unix: elsewhere the streams cannot be silenced, so
/// the service does not start.
#[cfg(not(unix))]
pub fn silence_std_streams() -> Result<(), SilenceError> {
    Err(SilenceError)
}

/// `dup2(from, to)`: make `to` refer to the file `from` refers to. Whether
/// it worked.
// Audited spot (log/tests/structure.rs): the first `unsafe` block in the
// services workspace.
#[cfg(unix)]
#[allow(unsafe_code)]
fn point_fd_at(from: std::os::fd::RawFd, to: std::os::fd::RawFd) -> bool {
    // SAFETY: `from` is a descriptor this function's caller owns and keeps
    // open for the call. `dup2` atomically replaces `to` (0, 1 or 2) with a
    // copy of it. std's stdin, stdout and stderr handles refer to those
    // numbers, not to the files, so they stay valid and now reach
    // `/dev/null`; no Rust object owns 0 to 2 in a way the swap breaks.
    unsafe { libc::dup2(from, to) == to }
}

/// The process could not be hardened. The service must not start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HardenError;

/// Make sure a crash leaves no copy of the process's memory: set the core
/// file size limit (soft and hard) to 0, and on Linux mark the process not
/// dumpable (`PR_SET_DUMPABLE` 0), which also makes its `/proc/<pid>`
/// entries, thread names among them, readable only by root, and refuses
/// `ptrace` by other processes of the same user. `zaru_service::run` calls
/// it right after [`silence_std_streams`]. A crash (a stack overflow, a
/// double panic, an allocation failure) still ends the process with a
/// signal; it writes no core.
#[cfg(unix)]
pub fn harden_process() -> Result<(), HardenError> {
    if forbid_core_dumps() {
        Ok(())
    } else {
        Err(HardenError)
    }
}

/// Services run only on Unix.
#[cfg(not(unix))]
pub fn harden_process() -> Result<(), HardenError> {
    Err(HardenError)
}

/// `setrlimit(RLIMIT_CORE, 0)` and, on Linux, `prctl(PR_SET_DUMPABLE, 0)`.
/// Whether both worked.
// Audited spot (log/tests/structure.rs): the second `unsafe` block in the
// services workspace.
#[cfg(unix)]
#[allow(unsafe_code)]
fn forbid_core_dumps() -> bool {
    let none = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `none` is a valid `rlimit` that lives for the call, and
    // `setrlimit` only reads it. Lowering a limit needs no privilege.
    let limited = unsafe { libc::setrlimit(libc::RLIMIT_CORE, &none) } == 0;
    #[cfg(target_os = "linux")]
    let undumpable = {
        let zero: libc::c_ulong = 0;
        // SAFETY: `PR_SET_DUMPABLE` takes one integer argument (0 or 1);
        // the rest are unused and passed as 0, as prctl(2) asks. It
        // changes only this process's dumpable flag.
        let done = unsafe { libc::prctl(libc::PR_SET_DUMPABLE, zero, zero, zero, zero) };
        done == 0
    };
    #[cfg(not(target_os = "linux"))]
    let undumpable = true;
    limited && undumpable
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
