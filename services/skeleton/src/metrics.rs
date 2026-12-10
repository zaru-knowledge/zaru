// SPDX-License-Identifier: AGPL-3.0-only

//! Aggregate metrics in the Prometheus text format (E0.4).
//!
//! Observability carries no identifiers (threat model S-9). Every metric is
//! a process-wide counter; labels come from closed sets (a route template
//! the router declares, or `unmatched`, and a status class). There is no
//! latency histogram and no per-request timestamp: per-user timing is never
//! recorded. Metrics are served on the admin listener only, never on the
//! public one (see `crate::admin_router`), so a client cannot poll the
//! counters to time other users' requests.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

/// The label used for a request that matched no route. The request path is
/// never a label: it may hold an identifier.
pub const UNMATCHED_ROUTE: &str = "unmatched";

/// The process's counters.
#[derive(Debug, Default)]
pub struct Metrics {
    requests: Mutex<BTreeMap<(String, &'static str), u64>>,
    log_events_dropped: AtomicU64,
    log_fields_dropped: AtomicU64,
}

/// The status class label of an HTTP status code.
pub fn status_class(code: u16) -> &'static str {
    match code {
        100..=199 => "1xx",
        200..=299 => "2xx",
        300..=399 => "3xx",
        400..=499 => "4xx",
        _ => "5xx",
    }
}

impl Metrics {
    /// Count one request to `route` (a route template or
    /// [`UNMATCHED_ROUTE`]) that ended with `status`.
    pub fn request(&self, route: &str, status: u16) {
        if let Ok(mut map) = self.requests.lock() {
            *map.entry((route.to_owned(), status_class(status)))
                .or_insert(0) += 1;
        }
    }

    /// Count one log event dropped by the schema layer.
    pub fn log_event_dropped(&self) {
        self.log_events_dropped.fetch_add(1, Ordering::Relaxed);
    }

    /// Count `n` log fields dropped by the schema layer.
    pub fn log_fields_dropped(&self, n: u64) {
        self.log_fields_dropped.fetch_add(n, Ordering::Relaxed);
    }

    /// Log events dropped so far.
    pub fn log_events_dropped_total(&self) -> u64 {
        self.log_events_dropped.load(Ordering::Relaxed)
    }

    /// Log fields dropped so far.
    pub fn log_fields_dropped_total(&self) -> u64 {
        self.log_fields_dropped.load(Ordering::Relaxed)
    }

    /// The counters in the Prometheus text exposition format, version 0.0.4.
    pub fn render(&self) -> String {
        let mut out = String::new();
        out.push_str(
            "# HELP zaru_http_requests_total HTTP requests by route template and status class.\n",
        );
        out.push_str("# TYPE zaru_http_requests_total counter\n");
        if let Ok(map) = self.requests.lock() {
            for ((route, class), n) in map.iter() {
                let _ = writeln!(
                    out,
                    "zaru_http_requests_total{{route=\"{}\",status_class=\"{class}\"}} {n}",
                    escape_label(route)
                );
            }
        }
        out.push_str("# HELP zaru_log_events_dropped_total Log events dropped because they came from outside Zaru code.\n");
        out.push_str("# TYPE zaru_log_events_dropped_total counter\n");
        let _ = writeln!(
            out,
            "zaru_log_events_dropped_total {}",
            self.log_events_dropped_total()
        );
        out.push_str("# HELP zaru_log_fields_dropped_total Log fields dropped because the log schema does not allow them.\n");
        out.push_str("# TYPE zaru_log_fields_dropped_total counter\n");
        let _ = writeln!(
            out,
            "zaru_log_fields_dropped_total {}",
            self.log_fields_dropped_total()
        );
        out
    }
}

fn escape_label(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out
}
