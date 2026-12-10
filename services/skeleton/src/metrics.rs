// SPDX-License-Identifier: AGPL-3.0-only

//! Aggregate metrics in the Prometheus text format (E0.4).
//!
//! Observability carries no identifiers (threat model S-9). Every metric is
//! a process-wide counter; labels come from closed sets (a route template
//! the router declares, or `unmatched`, and a status class). There is no
//! latency histogram and no per-request timestamp: per-user timing is never
//! recorded. Metrics are served on the admin listener only, never on the
//! public one (see `crate::admin_router`), so a client cannot poll the
//! counters to time other users' requests. Only this crate renders them
//! (`render` is not public), so a service cannot serve them elsewhere.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::{Arc, Mutex};

use zaru_log::{DropCounter, StatusClass};

/// The label used for a request that matched no route. The request path is
/// never a label: it may hold an identifier.
pub const UNMATCHED_ROUTE: &str = "unmatched";

/// The process's counters.
#[derive(Debug, Default)]
pub struct Metrics {
    requests: Mutex<BTreeMap<(String, StatusClass), u64>>,
    log_drops: Arc<DropCounter>,
}

impl Metrics {
    /// Count one request to `route` (a route template or
    /// [`UNMATCHED_ROUTE`]) that ended with `status`.
    pub(crate) fn request(&self, route: &str, status: u16) {
        if let Ok(mut map) = self.requests.lock() {
            *map.entry((route.to_owned(), StatusClass::of(status)))
                .or_insert(0) += 1;
        }
    }

    /// The counter the log layer adds dropped events to; pass it to
    /// `zaru_log::init`.
    pub fn log_drop_counter(&self) -> Arc<DropCounter> {
        self.log_drops.clone()
    }

    /// The counters in the Prometheus text exposition format, version 0.0.4.
    pub(crate) fn render(&self) -> String {
        let mut out = String::new();
        out.push_str(
            "# HELP zaru_http_requests_total HTTP requests by route template and status class.\n",
        );
        out.push_str("# TYPE zaru_http_requests_total counter\n");
        if let Ok(map) = self.requests.lock() {
            for ((route, class), n) in map.iter() {
                let _ = writeln!(
                    out,
                    "zaru_http_requests_total{{route=\"{}\",status_class=\"{}\"}} {n}",
                    escape_label(route),
                    class.label()
                );
            }
        }
        out.push_str("# HELP zaru_log_events_dropped_total Log events dropped: not from zaru_log, not in the schema, or not taken whole by the sink.\n");
        out.push_str("# TYPE zaru_log_events_dropped_total counter\n");
        let _ = writeln!(
            out,
            "zaru_log_events_dropped_total {}",
            self.log_drops.total()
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
