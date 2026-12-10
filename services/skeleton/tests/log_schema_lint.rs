// SPDX-License-Identifier: AGPL-3.0-only

//! The log schema lint (E0.4; threat model S-9).
//!
//! Scans the production source of every crate in the services workspace
//! (each `src/` directory and `build.rs`) and fails on code that could log
//! an identifier, an IP address or per-user timing, or read a client
//! address. It complements the run-time schema layer
//! (`zaru_service::logging`), which cannot see whether a message was built
//! by interpolation. Tests are not scanned: they never ship.
//!
//! Rules:
//!
//! 1. No `println!`, `print!`, `eprintln!`, `eprint!` or `dbg!` (clippy's
//!    `disallowed-macros` refuses them too).
//! 2. Logging only through the level macros of `tracing` (`trace!` to
//!    `error!`, and `trace_span!` to `error_span!`), never `event!`,
//!    `span!`, the `log` crate, or a renamed import of `tracing`.
//! 3. In a level macro: every field is named in `LOG_SCHEMA`; a string
//!    field's value is a string literal (except `DYNAMIC_STR_FIELDS`); no
//!    `?` or `%` sigil; no `target:`, `parent:` or `name:`; the message is a
//!    plain string literal with no `{` or `}` and nothing after it (no
//!    interpolation). A span's name is a string literal.
//! 4. `#[instrument]` only as `#[instrument(skip_all)]`, optionally with
//!    `level`; never `fields`, `ret` or `err`.
//! 5. No peer address: no `ConnectInfo`, `into_make_service_with_connect_info`,
//!    `peer_addr`, `remote_addr`, and no forwarding header (`Forwarded`,
//!    `X-Forwarded-For`, `X-Real-IP` and the like) by name or constant.
//! 6. Outside the log layer itself (`skeleton/src/logging.rs`), no low-level
//!    tracing API that writes fields without the macros (`dispatcher`,
//!    `Dispatch`, `Event::`, `valueset!`, `field::debug`, `field::display`).

use std::fs;
use std::path::{Path, PathBuf};

use zaru_service::logging::{DYNAMIC_STR_FIELDS, FieldKind, schema_kind};

const LEVEL_MACROS: &[&str] = &["trace", "debug", "info", "warn", "error"];
const SPAN_MACROS: &[&str] = &[
    "trace_span",
    "debug_span",
    "info_span",
    "warn_span",
    "error_span",
];
const PRINT_MACROS: &[&str] = &[
    "println", "print", "eprintln", "eprint", "dbg", "event", "span",
];
const PEER_WORDS: &[&str] = &[
    "ConnectInfo",
    "into_make_service_with_connect_info",
    "peer_addr",
    "remote_addr",
    "FORWARDED",
    "X_FORWARDED_FOR",
    "X_REAL_IP",
];
const FORWARDING_HEADERS: &[&str] = &[
    "forwarded",
    "x-forwarded-for",
    "x-forwarded-host",
    "x-real-ip",
    "x-client-ip",
    "x-cluster-client-ip",
    "cf-connecting-ip",
    "true-client-ip",
    "fastly-client-ip",
    "via",
];
const LOW_LEVEL_TRACING: &[&str] = &[
    "dispatcher",
    "Dispatch",
    "Event::",
    "valueset!",
    "field::debug",
    "field::display",
];
const LOG_LAYER_FILE: &str = "skeleton/src/logging.rs";

/// The source split into views: `code` keeps string literals and replaces
/// comments with spaces; `blank` also replaces string and char literal
/// contents with spaces. Both keep byte offsets.
struct Views {
    code: Vec<u8>,
    blank: Vec<u8>,
    /// The contents of every string literal.
    strings: Vec<String>,
}

fn views(src: &str) -> Views {
    let b = src.as_bytes();
    let mut code = b.to_vec();
    let mut blank = b.to_vec();
    let mut strings = Vec::new();
    let mut i = 0;
    let space = |v: &mut Vec<u8>, from: usize, to: usize| {
        for c in &mut v[from..to] {
            if *c != b'\n' {
                *c = b' ';
            }
        }
    };
    while i < b.len() {
        if b[i..].starts_with(b"//") {
            let end = b[i..]
                .iter()
                .position(|&c| c == b'\n')
                .map_or(b.len(), |p| i + p);
            space(&mut code, i, end);
            space(&mut blank, i, end);
            i = end;
        } else if b[i..].starts_with(b"/*") {
            let mut depth = 0;
            let mut j = i;
            while j < b.len() {
                if b[j..].starts_with(b"/*") {
                    depth += 1;
                    j += 2;
                } else if b[j..].starts_with(b"*/") {
                    depth -= 1;
                    j += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    j += 1;
                }
            }
            space(&mut code, i, j);
            space(&mut blank, i, j);
            i = j;
        } else if let Some((start, end, content)) = string_at(b, i) {
            strings.push(content);
            space(&mut blank, start, end);
            i = end;
        } else if b[i] == b'\'' {
            // A char literal ('a', '\n', '\u{1F600}') or a lifetime ('a).
            let end = if b.get(i + 1) == Some(&b'\\') {
                b[i + 2..]
                    .iter()
                    .position(|&c| c == b'\'')
                    .map(|p| i + 2 + p + 1)
            } else {
                let ch_len = src[i + 1..].chars().next().map_or(1, char::len_utf8);
                (b.get(i + 1 + ch_len) == Some(&b'\'')).then_some(i + 1 + ch_len + 1)
            };
            match end {
                Some(end) => {
                    space(&mut blank, i, end);
                    i = end;
                }
                None => i += 1,
            }
        } else {
            i += 1;
        }
    }
    Views {
        code,
        blank,
        strings,
    }
}

fn is_ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// A string literal starting at `i` ("..", b"..", r".." or r#".."#), as
/// (start, end, contents).
fn string_at(b: &[u8], i: usize) -> Option<(usize, usize, String)> {
    if i > 0 && is_ident(b[i - 1]) {
        return None;
    }
    let mut j = i;
    if b.get(j) == Some(&b'b') || b.get(j) == Some(&b'c') {
        j += 1;
    }
    if b.get(j) == Some(&b'r') {
        let mut k = j + 1;
        let mut hashes = 0;
        while b.get(k) == Some(&b'#') {
            hashes += 1;
            k += 1;
        }
        if b.get(k) != Some(&b'"') {
            return None;
        }
        let mut close = vec![b'"'];
        close.extend(std::iter::repeat_n(b'#', hashes));
        let body = k + 1;
        let end = b[body..]
            .windows(close.len())
            .position(|w| w == close.as_slice())?
            + body;
        let content = String::from_utf8_lossy(&b[body..end]).into_owned();
        return Some((i, end + close.len(), content));
    }
    if b.get(j) != Some(&b'"') {
        return None;
    }
    let mut k = j + 1;
    while k < b.len() && b[k] != b'"' {
        k += if b[k] == b'\\' { 2 } else { 1 };
    }
    let content = String::from_utf8_lossy(&b[j + 1..k.min(b.len())]).into_owned();
    Some((i, (k + 1).min(b.len()), content))
}

/// Offsets where `word` appears as a whole identifier in `text`.
fn find_word(text: &[u8], word: &str) -> Vec<usize> {
    let w = word.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(p) = text[i..].windows(w.len()).position(|x| x == w) {
        let at = i + p;
        let before = at == 0 || !is_ident(text[at - 1]);
        let after_ok = w.last().is_some_and(|c| !is_ident(*c))
            || text.get(at + w.len()).is_none_or(|c| !is_ident(*c));
        if before && after_ok {
            out.push(at);
        }
        i = at + 1;
    }
    out
}

fn line_of(text: &[u8], at: usize) -> usize {
    text[..at].iter().filter(|&&c| c == b'\n').count() + 1
}

/// The offset just after `name!` at `at` and the macro's opening bracket,
/// if `name` at `at` is a macro call.
fn macro_open(blank: &[u8], at: usize, name: &str) -> Option<usize> {
    let mut i = at + name.len();
    if blank.get(i) != Some(&b'!') {
        return None;
    }
    i += 1;
    while blank.get(i).is_some_and(|c| c.is_ascii_whitespace()) {
        i += 1;
    }
    matches!(blank.get(i), Some(b'(' | b'[' | b'{')).then_some(i)
}

/// The arguments of the macro whose opening bracket is at `open`, split at
/// top-level commas (brackets matched on the blank view).
fn macro_args<'a>(code: &'a str, blank: &[u8], open: usize) -> Option<Vec<&'a str>> {
    let mut depth = 0usize;
    let mut args = Vec::new();
    let mut start = open + 1;
    for (i, &c) in blank.iter().enumerate().skip(open) {
        match c {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    let last = code[start..i].trim();
                    if !last.is_empty() {
                        args.push(last);
                    }
                    return Some(args);
                }
            }
            b',' if depth == 1 => {
                args.push(code[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    None
}

/// A whole string literal, as its contents.
fn as_literal(arg: &str) -> Option<String> {
    let b = arg.as_bytes();
    let (_, end, content) = string_at(b, 0)?;
    (end == b.len()).then_some(content)
}

/// The position of a top-level `=` that assigns a field (not `==`, `=>`,
/// `<=`, `>=`, `!=`).
fn field_eq(arg: &str) -> Option<usize> {
    let b = arg.as_bytes();
    let mut depth = 0usize;
    for i in 0..b.len() {
        match b[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            b'"' => return None, // a string before any `=`: not a field
            b'=' if depth == 0 => {
                let prev = i.checked_sub(1).map(|p| b[p]);
                let next = b.get(i + 1).copied();
                if !matches!(prev, Some(b'=' | b'<' | b'>' | b'!'))
                    && !matches!(next, Some(b'=' | b'>'))
                {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

fn check_level_macro(args: &[&str], span: bool, line: usize, out: &mut Vec<String>) {
    let mut rest = args;
    if span {
        match rest.first().map(|a| as_literal(a)) {
            Some(Some(_)) => rest = &rest[1..],
            _ => {
                out.push(format!(
                    "line {line}: a span's name must be a string literal"
                ));
                return;
            }
        }
    }
    for (n, arg) in rest.iter().enumerate() {
        if let Some(msg) = as_literal(arg) {
            if span {
                out.push(format!("line {line}: a span takes no message"));
            }
            if msg.contains('{') || msg.contains('}') {
                out.push(format!(
                    "line {line}: the message interpolates; use a plain literal and schema fields"
                ));
            }
            if n + 1 != rest.len() {
                out.push(format!(
                    "line {line}: arguments after the message (interpolation)"
                ));
            }
            return;
        }
        if let Some(key) = ["target", "parent", "name"].into_iter().find(|k| {
            arg.strip_prefix(k)
                .map(str::trim_start)
                .is_some_and(|r| r.starts_with(':') && !r.starts_with("::"))
        }) {
            out.push(format!(
                "line {line}: `{key}:` is not allowed in a log macro"
            ));
            continue;
        }
        if arg.starts_with('?') || arg.starts_with('%') {
            out.push(format!(
                "line {line}: `{arg}`: `?` and `%` values are not allowed"
            ));
            continue;
        }
        let (name, value) = match field_eq(arg) {
            Some(eq) => (arg[..eq].trim(), Some(arg[eq + 1..].trim())),
            None => (*arg, None),
        };
        if name.is_empty() || !name.bytes().all(is_ident) {
            out.push(format!("line {line}: `{arg}` is not a schema field"));
            continue;
        }
        let Some(kind) = schema_kind(name) else {
            out.push(format!(
                "line {line}: field `{name}` is not in the log schema"
            ));
            continue;
        };
        if name == "message" {
            out.push(format!(
                "line {line}: pass the message as the last argument, not as a field"
            ));
            continue;
        }
        match value {
            Some(v) if v.starts_with('?') || v.starts_with('%') => {
                out.push(format!(
                    "line {line}: field `{name}`: `?` and `%` values are not allowed"
                ));
            }
            Some(v) => {
                if kind == FieldKind::Str
                    && !DYNAMIC_STR_FIELDS.contains(&name)
                    && as_literal(v).is_none()
                {
                    out.push(format!(
                        "line {line}: field `{name}` takes a string literal only"
                    ));
                }
            }
            None => {
                if kind == FieldKind::Str && !DYNAMIC_STR_FIELDS.contains(&name) {
                    out.push(format!(
                        "line {line}: field `{name}` takes a string literal only"
                    ));
                }
            }
        }
    }
}

/// Lint one file's source. `rel` is its path from the services workspace
/// root. Returns the problems found.
fn lint_source(rel: &str, src: &str) -> Vec<String> {
    let v = views(src);
    let code = String::from_utf8_lossy(&v.code).into_owned();
    let blank = &v.blank;
    let mut out = Vec::new();

    for name in PRINT_MACROS {
        for at in find_word(blank, name) {
            if macro_open(blank, at, name).is_some() {
                out.push(format!(
                    "line {}: `{name}!` is not allowed (rules 1, 2)",
                    line_of(blank, at)
                ));
            }
        }
    }
    for at in find_word(blank, "log") {
        if blank[at + 3..].starts_with(b"::") {
            let preceded = at >= 2 && &blank[at - 2..at] == b"::";
            if !preceded {
                out.push(format!(
                    "line {}: the `log` crate is not allowed (rule 2)",
                    line_of(blank, at)
                ));
            }
        }
    }
    for at in find_word(blank, "use") {
        let end = blank[at..]
            .iter()
            .position(|&c| c == b';')
            .map_or(blank.len(), |p| at + p);
        let stmt = String::from_utf8_lossy(&blank[at..end]);
        if stmt.contains("tracing") && find_word(stmt.as_bytes(), "as").iter().any(|_| true) {
            out.push(format!(
                "line {}: renamed `tracing` imports are not allowed (rule 2)",
                line_of(blank, at)
            ));
        }
    }
    for (names, span) in [(LEVEL_MACROS, false), (SPAN_MACROS, true)] {
        for name in names {
            for at in find_word(blank, name) {
                let Some(open) = macro_open(blank, at, name) else {
                    continue;
                };
                let line = line_of(blank, at);
                match macro_args(&code, blank, open) {
                    Some(args) => {
                        let mut problems = Vec::new();
                        check_level_macro(&args, span, line, &mut problems);
                        out.extend(
                            problems
                                .into_iter()
                                .map(|p| format!("{p} (rule 3, `{name}!`)")),
                        );
                    }
                    None => out.push(format!("line {line}: unbalanced `{name}!` (rule 3)")),
                }
            }
        }
    }
    for at in find_word(blank, "instrument") {
        let before = &blank[..at];
        let attr_start = before.iter().rposition(|&c| c == b'[');
        let is_attr = attr_start.is_some_and(|s| {
            s > 0
                && blank[s - 1] == b'#'
                && blank[s + 1..at]
                    .iter()
                    .all(|c| c.is_ascii_whitespace() || is_ident(*c) || *c == b':')
        });
        if !is_attr {
            continue;
        }
        let end = blank[at..]
            .iter()
            .position(|&c| c == b']')
            .map_or(blank.len(), |p| at + p);
        let attr = String::from_utf8_lossy(&blank[at..end]);
        let words: Vec<&str> = attr
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .filter(|w| !w.is_empty())
            .collect();
        let line = line_of(blank, at);
        if !words.contains(&"skip_all") {
            out.push(format!(
                "line {line}: `#[instrument]` must use `skip_all` (rule 4)"
            ));
        }
        for bad in [
            "fields",
            "ret",
            "err",
            "name",
            "target",
            "parent",
            "follows_from",
        ] {
            if words.contains(&bad) {
                out.push(format!(
                    "line {line}: `#[instrument({bad})]` is not allowed (rule 4)"
                ));
            }
        }
    }
    for word in PEER_WORDS {
        for at in find_word(blank, word) {
            out.push(format!(
                "line {}: `{word}` reads a client address (rule 5)",
                line_of(blank, at)
            ));
        }
    }
    for s in &v.strings {
        let lower = s.trim().to_ascii_lowercase();
        if FORWARDING_HEADERS.contains(&lower.as_str()) {
            out.push(format!("header \"{s}\" carries a client address (rule 5)"));
        }
    }
    if rel != LOG_LAYER_FILE {
        for word in LOW_LEVEL_TRACING {
            let hits = if word.ends_with("::") || word.contains("::") || word.ends_with('!') {
                let w = word.as_bytes();
                blank
                    .windows(w.len())
                    .enumerate()
                    .filter(|(i, x)| *x == w && (*i == 0 || !is_ident(blank[i - 1])))
                    .map(|(i, _)| i)
                    .collect::<Vec<_>>()
            } else {
                find_word(blank, word)
            };
            for at in hits {
                out.push(format!(
                    "line {}: `{word}` bypasses the log macros (rule 6)",
                    line_of(blank, at)
                ));
            }
        }
    }
    out
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if name != "target" && !name.starts_with('.') {
                collect(&path, out);
            }
        } else if name.ends_with(".rs") {
            out.push(path);
        }
    }
}

/// Production sources of the workspace: every `.rs` file under a `src`
/// directory, and every `build.rs`.
fn production_sources(root: &Path) -> Vec<PathBuf> {
    let mut all = Vec::new();
    collect(root, &mut all);
    all.retain(|p| {
        let rel = p.strip_prefix(root).unwrap();
        rel.components().any(|c| c.as_os_str() == "src")
            || rel.file_name().is_some_and(|n| n == "build.rs")
    });
    all.sort();
    all
}

#[test]
fn services_workspace_follows_the_log_schema() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let files = production_sources(root);
    let rels: Vec<String> = files
        .iter()
        .map(|p| {
            p.strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect();
    // Fail closed: the scan must see the skeleton's own sources.
    for must in [
        "skeleton/src/lib.rs",
        "skeleton/src/main.rs",
        LOG_LAYER_FILE,
    ] {
        assert!(
            rels.iter().any(|r| r == must),
            "the lint did not find {must}"
        );
    }
    let mut problems = Vec::new();
    for (path, rel) in files.iter().zip(&rels) {
        let src = fs::read_to_string(path).unwrap();
        for p in lint_source(rel, &src) {
            problems.push(format!("{rel}: {p}"));
        }
    }
    assert!(
        problems.is_empty(),
        "log schema lint:\n{}",
        problems.join("\n")
    );
}

// The lint's own tests: each rule catches what it should and passes clean
// code.

fn lint(src: &str) -> Vec<String> {
    lint_source("x/src/lib.rs", src)
}

#[test]
fn clean_code_passes() {
    let src = r#"
        // println!("comments are ignored"); tracing::info!(ip = %x);
        /* eprintln!("block comments too") */
        fn f(port: u16, route: &str) {
            tracing::info!(component = "public", port = u64::from(port), "listening");
            tracing::warn!(route = route, status = 503_u64, "unavailable");
            tracing::error!(error_kind = "io", ok = false);
            tracing::debug!("plain");
            let _s = tracing::info_span!("request", count = 1_u64);
            let _x = "a string that says println!(\"hi\") and {braces}";
            let _c = '{';
            let _l: &'static str = "x";
        }
        #[tracing::instrument(skip_all)]
        fn g() {}
        #[instrument(skip_all, level = "debug")]
        fn h() {}
    "#;
    assert_eq!(lint(src), Vec::<String>::new());
}

#[test]
fn print_macros_are_refused() {
    for m in [
        "println!(\"x\")",
        "eprintln!(\"x\")",
        "print!(\"x\")",
        "eprint!(\"x\")",
        "dbg!(x)",
        "std::println!(\"x\")",
    ] {
        let src = format!("fn f() {{ {m}; }}");
        assert!(!lint(&src).is_empty(), "{m} passed");
    }
}

#[test]
fn generic_event_and_span_macros_and_the_log_crate_are_refused() {
    for src in [
        "fn f() { tracing::event!(tracing::Level::INFO, \"x\"); }",
        "fn f() { let _s = tracing::span!(tracing::Level::INFO, \"x\"); }",
        "fn f() { log::info!(\"x\"); }",
        "use log::info;",
        "use tracing::info as say;",
        "use tracing::{info as say, warn};",
    ] {
        assert!(!lint(src).is_empty(), "{src} passed");
    }
}

#[test]
fn fields_outside_the_schema_are_refused() {
    for src in [
        "fn f() { tracing::info!(ip = 1_u64, \"x\"); }",
        "fn f() { tracing::info!(user_id = \"u\", \"x\"); }",
        "fn f() { tracing::info!(nullifier, \"x\"); }",
        "fn f() { tracing::info!(peer.addr = 1_u64); }",
        "fn f() { tracing::info!(message = \"x\"); }",
        "fn f() { let _s = tracing::info_span!(\"r\", user = \"u\"); }",
    ] {
        assert!(!lint(src).is_empty(), "{src} passed");
    }
}

#[test]
fn sigils_targets_and_dynamic_strings_are_refused() {
    for src in [
        "fn f() { tracing::info!(count = ?n, \"x\"); }",
        "fn f() { tracing::info!(count = %n, \"x\"); }",
        "fn f() { tracing::info!(?count, \"x\"); }",
        "fn f() { tracing::info!(%count); }",
        "fn f() { tracing::info!(target: \"zaru_x\", \"x\"); }",
        "fn f() { tracing::info!(target: \"zaru::x\", \"x\"); }",
        "fn f() { tracing::info!(parent: None, \"x\"); }",
        "fn f() { tracing::info!(name: \"n\", \"x\"); }",
        "fn f(e: &str) { tracing::info!(error_kind = e, \"x\"); }",
        "fn f(e: &str) { tracing::info!(component = e.as_str()); }",
        "fn f(component: &str) { tracing::info!(component); }",
        "fn f() { let _s = tracing::info_span!(NAME); }",
    ] {
        assert!(!lint(src).is_empty(), "{src} passed");
    }
}

#[test]
fn interpolated_messages_are_refused() {
    for src in [
        "fn f(ip: u8) { tracing::info!(\"peer {}\", ip); }",
        "fn f(ip: u8) { tracing::info!(\"peer {ip}\"); }",
        "fn f(ip: u8) { tracing::warn!(count = 1_u64, \"peer {:?}\", ip); }",
        "fn f(m: &str) { tracing::info!(m); }",
        "fn f(m: &str) { tracing::error!(\"{}\", m); }",
        "fn f() { tracing::info![\"peer {}\", 1]; }",
        "fn f() { tracing::info! { \"peer {x}\" }; }",
    ] {
        assert!(!lint(src).is_empty(), "{src} passed");
    }
}

#[test]
fn instrument_must_skip_all() {
    for src in [
        "#[instrument] fn f(user: &str) {}",
        "#[tracing::instrument] fn f(user: &str) {}",
        "#[instrument(skip(a))] fn f(a: u8, user: &str) {}",
        "#[instrument(skip_all, fields(user = %u))] fn f(u: &str) {}",
        "#[instrument(skip_all, ret)] fn f() -> String { String::new() }",
        "#[instrument(skip_all, err)] fn f() -> Result<(), String> { Ok(()) }",
    ] {
        assert!(!lint(src).is_empty(), "{src} passed");
    }
}

#[test]
fn client_addresses_are_refused() {
    for src in [
        "use axum::extract::ConnectInfo;",
        "fn f(r: axum::Router) { let _ = r.into_make_service_with_connect_info::<std::net::SocketAddr>(); }",
        "fn f(s: &std::net::TcpStream) { let _ = s.peer_addr(); }",
        "fn f(h: &HeaderMap) { let _ = h.get(\"X-Forwarded-For\"); }",
        "fn f(h: &HeaderMap) { let _ = h.get(\"x-real-ip\"); }",
        "fn f(h: &HeaderMap) { let _ = h.get(\"Forwarded\"); }",
        "fn f(h: &HeaderMap) { let _ = h.get(r\"cf-connecting-ip\"); }",
        "fn f(h: &HeaderMap) { let _ = h.get(header::FORWARDED); }",
    ] {
        assert!(!lint(src).is_empty(), "{src} passed");
    }
}

#[test]
fn low_level_tracing_is_refused_outside_the_log_layer() {
    let src =
        "fn f() { tracing::dispatcher::get_default(|_| ()); let _ = tracing::field::display(1); }";
    assert_eq!(lint(src).len(), 2);
    assert!(lint_source(LOG_LAYER_FILE, src).is_empty());
}

#[test]
fn only_production_sources_are_scanned() {
    let dir = std::env::temp_dir().join(format!("zaru-lint-{}", std::process::id()));
    for f in [
        "a/src/lib.rs",
        "a/src/x/y.rs",
        "a/build.rs",
        "a/tests/t.rs",
        "a/target/debug/z.rs",
        "a/benches/b.rs",
    ] {
        let p = dir.join(f);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, "").unwrap();
    }
    let got: Vec<String> = production_sources(&dir)
        .iter()
        .map(|p| {
            p.strip_prefix(&dir)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect();
    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(got, vec!["a/build.rs", "a/src/lib.rs", "a/src/x/y.rs"]);
}
