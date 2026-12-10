// SPDX-License-Identifier: AGPL-3.0-only

//! The structure that keeps identifiers and free text out of the logs
//! (E0.4; threat model S-9). The log crate's types do the work (see
//! `src/lib.rs`); these tests make sure nothing goes around them:
//!
//! 1. Only zaru-log has `tracing`, `log` or any other logging crate in its
//!    dependency graph (`cargo tree`), so no other crate can reach a
//!    logging macro, under any name or through any re-export.
//! 2. Every crate but the two audited ones uses the workspace lints, which
//!    "forbid" the clippy rules of `clippy.toml`; the two audited crates
//!    allow them only at the spots listed in [`AUDITED_SPOTS`].
//! 3. `clippy.toml` still holds every rule, is the only clippy config, and
//!    no `.cargo` config can change the flags.
//! 4. Every `.rs` file in the workspace is scanned, whatever its directory
//!    is called; none pulls in code with `#[path]` or `include!`; every
//!    target's source is inside its crate; `main` never returns a `Result`
//!    (its error would be printed to stderr).
//! 5. Every proof of concept from review 1 and red team 1, kept in
//!    `tests/poc/`, fails to build under the workspace rules, and a control
//!    that logs the intended way builds.
//!
//! This file runs cargo and reads files, which clippy refuses elsewhere:
//! it is itself an audited spot.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Crate names that log. None may appear in the dependency graph of a
/// workspace crate other than zaru-log.
fn is_logging_crate(name: &str) -> bool {
    name.starts_with("tracing")
        || name.starts_with("log4")
        || name.starts_with("slog")
        || [
            "log",
            "env_logger",
            "pretty_env_logger",
            "fern",
            "simplelog",
            "flexi_logger",
            "syslog",
            "defmt",
            "stderrlog",
        ]
        .contains(&name)
}

/// The two audited crates: the lints at "deny", with allows at the spots
/// below. Every other crate uses the workspace lints ("forbid").
const AUDITED_CRATES: &[&str] = &["zaru-log", "zaru-service-skeleton"];

/// Every allow of the disallowed-* lints in the workspace, by file and
/// count of mentions. Any other mention fails `allows_are_only_at_the_audited_spots`.
const AUDITED_SPOTS: &[(&str, usize)] = &[
    // The one handle on stdout, and the one panic hook.
    ("log/src/lib.rs", 3),
    // This file: runs cargo and reads the workspace.
    ("log/tests/structure.rs", 2),
    // The one accept call; the peer address is dropped there.
    ("skeleton/src/net.rs", 1),
];

/// The rules `clippy.toml` must hold.
const REQUIRED_RULES: &[&str] = &[
    "std::println",
    "std::print",
    "std::eprintln",
    "std::eprint",
    "std::dbg",
    "std::io::stdout",
    "std::io::stderr",
    "std::process::Command::new",
    "std::fs::File::create",
    "std::fs::OpenOptions::open",
    "std::fs::write",
    "std::fs::copy",
    "std::panic::set_hook",
    "std::panic::take_hook",
    "axum::serve::Listener::accept",
    "axum::serve::IncomingStream::remote_addr",
    "axum::Router::into_make_service_with_connect_info",
    "tokio::net::TcpListener::accept",
    "tokio::net::TcpListener::poll_accept",
    "tokio::net::TcpStream::peer_addr",
    "tokio::net::UdpSocket::recv_from",
    "std::net::TcpListener::accept",
    "std::net::TcpListener::incoming",
    "std::net::TcpStream::peer_addr",
    "std::net::UdpSocket::recv_from",
    "std::io::Stdout",
    "std::io::Stderr",
    "axum::extract::ConnectInfo",
];

fn services() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("log/ sits in services/")
        .to_path_buf()
}

fn cargo(dir: &Path, args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO"))
        .args(args)
        .current_dir(dir)
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .output()
        .expect("cargo runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn tree(extra: &[&str]) -> Vec<String> {
    let mut args = vec![
        "tree",
        "--locked",
        "--workspace",
        "--exclude",
        "zaru-log",
        "--edges",
        "normal,build,dev",
        "--target",
        "all",
        "--prefix",
        "none",
        "--format",
        "{p}",
    ];
    args.extend_from_slice(extra);
    let (ok, stdout, stderr) = cargo(&services(), &args);
    assert!(ok, "cargo tree failed: {stderr}");
    stdout
        .lines()
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn only_the_log_crate_reaches_a_logging_crate() {
    // Control: through zaru-log, tracing is in the graph, so the check can
    // see it.
    let all = tree(&[]);
    assert!(all.iter().any(|n| n == "tracing"), "control: {all:?}");
    assert!(all.iter().any(|n| n == "zaru-service-skeleton"));

    // Without the paths through zaru-log, no logging crate is left.
    let rest = tree(&["--prune", "zaru-log"]);
    assert!(rest.iter().any(|n| n == "axum"), "{rest:?}");
    let found: Vec<_> = rest.iter().filter(|n| is_logging_crate(n)).collect();
    assert!(
        found.is_empty(),
        "a crate other than zaru-log reaches a logging crate: {found:?}; log through zaru_log"
    );
}

#[test]
fn the_log_crate_re_exports_nothing_from_tracing() {
    for file in rust_files(&services().join("log/src")) {
        let text = fs::read_to_string(&file).unwrap();
        for line in text.lines() {
            let t = line.trim_start();
            if t.starts_with("pub") && (t.contains(" use ") || t.contains("extern crate")) {
                assert!(
                    !t.contains("tracing"),
                    "{}: zaru-log must not re-export tracing: {t}",
                    file.display()
                );
            }
        }
    }
}

/// The workspace members: (name, crate directory, Cargo.toml text).
fn members() -> Vec<(String, PathBuf, String)> {
    let (ok, stdout, stderr) = cargo(
        &services(),
        &["metadata", "--locked", "--no-deps", "--format-version", "1"],
    );
    assert!(ok, "cargo metadata failed: {stderr}");
    json_strings(&stdout, "manifest_path")
        .into_iter()
        .map(|manifest| {
            let manifest = PathBuf::from(manifest);
            let text = fs::read_to_string(&manifest).unwrap();
            let name = text
                .lines()
                .find_map(|l| {
                    l.trim()
                        .strip_prefix("name = \"")
                        .and_then(|r| r.strip_suffix('"'))
                })
                .expect("package name")
                .to_owned();
            (name, manifest.parent().unwrap().to_path_buf(), text)
        })
        .collect()
}

/// The values of every `"key":"value"` string in cargo's JSON output.
fn json_strings(json: &str, key: &str) -> Vec<String> {
    let needle = format!("\"{key}\":\"");
    let mut out = Vec::new();
    let mut rest = json;
    while let Some(i) = rest.find(&needle) {
        let after = &rest[i + needle.len()..];
        let end = after.find('"').expect("closing quote");
        out.push(after[..end].replace("\\\\", "\\"));
        rest = &after[end..];
    }
    out
}

fn squash(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

#[test]
fn every_crate_but_the_audited_two_forbids_the_rules() {
    let root = squash(&fs::read_to_string(services().join("Cargo.toml")).unwrap());
    for lint in [
        "disallowed_macros",
        "disallowed_methods",
        "disallowed_types",
    ] {
        assert!(
            root.contains(&format!("{lint}=\"forbid\"")),
            "services/Cargo.toml must forbid {lint}"
        );
    }
    let members = members();
    assert!(members.len() >= AUDITED_CRATES.len());
    for name in AUDITED_CRATES {
        assert!(
            members.iter().any(|(n, _, _)| n == name),
            "audited crate {name} is missing"
        );
    }
    for (name, _, text) in &members {
        let t = squash(text);
        if AUDITED_CRATES.contains(&name.as_str()) {
            for lint in [
                "disallowed_macros",
                "disallowed_methods",
                "disallowed_types",
            ] {
                assert!(
                    t.contains(&format!("{lint}=\"deny\"")),
                    "{name} must deny {lint}"
                );
            }
        } else {
            assert!(
                t.contains("[lints]workspace=true") && !t.contains("[lints."),
                "{name} must use `[lints] workspace = true` and set no lints of its own"
            );
        }
    }
}

#[test]
fn every_target_is_inside_its_crate() {
    let (ok, stdout, stderr) = cargo(
        &services(),
        &["metadata", "--locked", "--no-deps", "--format-version", "1"],
    );
    assert!(ok, "{stderr}");
    let dirs: Vec<PathBuf> = members().into_iter().map(|(_, d, _)| d).collect();
    let srcs = json_strings(&stdout, "src_path");
    assert!(!srcs.is_empty());
    for src in srcs {
        let src = PathBuf::from(src);
        let ok = dirs.iter().any(|d| {
            ["src", "tests", "benches", "examples"]
                .iter()
                .any(|sub| src.starts_with(d.join(sub)))
                || src == d.join("build.rs")
        });
        assert!(
            ok,
            "{}: a target's source must be in its crate's src/, tests/, benches/ or examples/",
            src.display()
        );
    }
}

#[test]
fn the_lint_config_holds_every_rule_and_nothing_overrides_it() {
    let config = fs::read_to_string(services().join("clippy.toml")).unwrap();
    for rule in REQUIRED_RULES {
        assert!(
            config.contains(&format!("path = \"{rule}\"")),
            "clippy.toml lost the rule {rule}"
        );
    }
    // One clippy config: clippy reads the nearest one to each crate, so a
    // second one would replace these rules for the crates under it.
    let mut configs = Vec::new();
    let mut cargo_configs = Vec::new();
    walk(&services(), &mut |p| {
        let name = p.file_name().unwrap().to_string_lossy();
        if name == "clippy.toml" || name == ".clippy.toml" {
            configs.push(p.to_path_buf());
        }
        if p.components().any(|c| c.as_os_str() == ".cargo") {
            cargo_configs.push(p.to_path_buf());
        }
    });
    assert_eq!(configs, [services().join("clippy.toml")]);
    // A .cargo/config could set rustflags (`--cap-lints`) or the clippy
    // config directory.
    assert!(cargo_configs.is_empty(), "{cargo_configs:?}");
    let repo = services().parent().unwrap().to_path_buf();
    for dir in [repo.join(".cargo"), services().join(".cargo")] {
        assert!(!dir.exists(), "{} must not exist", dir.display());
    }
}

/// Every file under `dir`, whatever the directories are called, except the
/// build output at `services/target`. Symbolic links are not followed (the
/// repo bans them, rule M11).
fn walk(dir: &Path, f: &mut dyn FnMut(&Path)) {
    let build = services().join("target");
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let meta = fs::symlink_metadata(&path).unwrap();
        if meta.is_dir() {
            if path != build {
                walk(&path, f);
            }
        } else {
            f(&path);
        }
    }
}

fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    walk(dir, &mut |p| {
        if p.extension().is_some_and(|e| e == "rs") {
            out.push(p.to_path_buf());
        }
    });
    out.sort();
    out
}

fn relative(p: &Path) -> String {
    p.strip_prefix(services())
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/")
}

#[test]
fn allows_are_only_at_the_audited_spots() {
    // Built from pieces, so this file does not count itself.
    let needle = ["clippy", "::disallowed_"].concat();
    let groups = [
        ["clippy", "::all"].concat(),
        ["clippy", "::style"].concat(),
        ["allow", "(warnings"].concat(),
        ["expect", "(warnings"].concat(),
    ];
    let mut found = BTreeMap::new();
    for file in rust_files(&services()) {
        let text = squash(&fs::read_to_string(&file).unwrap());
        let n = text.matches(needle.as_str()).count();
        if n > 0 {
            found.insert(relative(&file), n);
        }
        for g in &groups {
            assert!(
                !text.contains(g.as_str()),
                "{}: lowers a lint group that holds the rules",
                relative(&file)
            );
        }
    }
    let expected: BTreeMap<String, usize> = AUDITED_SPOTS
        .iter()
        .map(|(f, n)| ((*f).to_owned(), *n))
        .collect();
    assert_eq!(
        found, expected,
        "an allow of the disallowed-* lints outside the audited spots"
    );
}

/// The tokens of Rust source: identifiers and numbers as words, every other
/// character on its own, each string or character literal as `"`, and no
/// comments. Enough to find attributes and macro calls whatever the
/// spacing, and not be fooled by `//` inside a string.
fn tokens(src: &str) -> Vec<String> {
    let c: Vec<char> = src.chars().collect();
    let word = |ch: char| ch.is_alphanumeric() || ch == '_';
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch == '/' && c.get(i + 1) == Some(&'/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if ch == '/' && c.get(i + 1) == Some(&'*') {
            let mut depth = 0;
            while i < c.len() {
                if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
        } else if (ch == 'r' || (ch == 'b' && c.get(i + 1) == Some(&'r')))
            && (i == 0 || !word(c[i - 1]))
            && {
                let mut j = i + if ch == 'b' { 2 } else { 1 };
                while c.get(j) == Some(&'#') {
                    j += 1;
                }
                c.get(j) == Some(&'"')
            }
        {
            // A raw string: r"..", r#".."#, br"..".
            i += if ch == 'b' { 2 } else { 1 };
            let mut hashes = 0;
            while c[i] == '#' {
                hashes += 1;
                i += 1;
            }
            i += 1;
            while i < c.len() {
                if c[i] == '"' && (0..hashes).all(|k| c.get(i + 1 + k) == Some(&'#')) {
                    i += 1 + hashes;
                    break;
                }
                i += 1;
            }
            out.push("\"".to_owned());
        } else if ch == '"' {
            i += 1;
            while i < c.len() && c[i] != '"' {
                i += if c[i] == '\\' { 2 } else { 1 };
            }
            i += 1;
            out.push("\"".to_owned());
        } else if ch == '\'' && (c.get(i + 1) == Some(&'\\') || c.get(i + 2) == Some(&'\'')) {
            // A character literal, not a lifetime.
            i += 1;
            while i < c.len() && c[i] != '\'' {
                i += if c[i] == '\\' { 2 } else { 1 };
            }
            i += 1;
            out.push("\"".to_owned());
        } else if word(ch) {
            let start = i;
            while i < c.len() && word(c[i]) {
                i += 1;
            }
            out.push(c[start..i].iter().collect());
        } else {
            out.push(ch.to_string());
            i += 1;
        }
    }
    out
}

/// What the source scan refuses in one file, as messages.
fn scan(text: &str) -> Vec<&'static str> {
    let t = tokens(text);
    let at = |i: usize| t.get(i).map(String::as_str).unwrap_or("");
    let mut bad = Vec::new();
    for i in 0..t.len() {
        let before = if i > 0 { at(i - 1) } else { "" };
        // `#[path = ..]`, also inside `cfg_attr(.., path = ..)`.
        if at(i) == "path" && at(i + 1) == "=" && matches!(before, "[" | "," | "(") {
            bad.push("#[path] pulls in a file from elsewhere");
        }
        // `include!`, `std::include!`, or `include` renamed in a `use`.
        if at(i) == "include"
            && (at(i + 1) == "!" || at(i + 1) == "as" || matches!(before, ":" | "{" | ","))
        {
            bad.push("include! pulls in code from elsewhere");
        }
        // `main` returns `()` or `ExitCode`: a `Result` error goes to stderr.
        if at(i) == "fn" && at(i + 1) == "main" && at(i + 2) == "(" {
            let mut j = i + 3;
            while j < t.len() && at(j) != ")" {
                j += 1;
            }
            let sig: String = t[(j + 1).min(t.len())..]
                .iter()
                .take_while(|tok| *tok != "{" && *tok != ";")
                .map(String::as_str)
                .collect();
            if !(sig.is_empty() || sig == "->ExitCode" || sig == "->std::process::ExitCode") {
                bad.push("main must return () or ExitCode, never a Result");
            }
        }
    }
    bad
}

#[test]
fn the_scan_refuses_what_it_should() {
    // Red team 1, B4: code pulled in from outside `src`.
    assert!(!scan(r#"#[path = "../other/m.rs"] mod m;"#).is_empty());
    assert!(!scan(r#"#[ path = "x/.y.rs" ] mod y;"#).is_empty());
    assert!(!scan(r#"#[cfg_attr(all(), path = "x.rs")] mod x;"#).is_empty());
    assert!(!scan(r#"include!("../../outside.rs");"#).is_empty());
    assert!(!scan(r#"std::include! ("x.rs");"#).is_empty());
    assert!(!scan("use std::{include as inc};").is_empty());
    assert!(!scan("fn main() -> Result<(), String> { Ok(()) }").is_empty());
    // Not hidden behind a `//` inside a string, or a raw string.
    assert!(!scan(r#"let u = "http://x"; include!("../x.rs");"#).is_empty());
    assert!(!scan(r##"let u = r#"//"#; #[path = "y.rs"] mod y;"##).is_empty());
    // What is fine.
    assert!(scan(r#"let path = "x"; include_str!("a.txt"); fn included() {}"#).is_empty());
    assert!(
        scan(
            "// a comment may say include!(..) or #[path = ..]
"
        )
        .is_empty()
    );
    assert!(scan(r#"let s = "include!(x) #[path = "y"]";"#).is_empty());
    assert!(scan("fn main() -> ExitCode { run() }").is_empty());
    assert!(scan("fn main() {}").is_empty());
}

#[test]
fn every_source_file_passes_the_scan() {
    let files = rust_files(&services());
    // Every crate's sources are found, whatever the directories are called.
    assert!(files.iter().any(|f| f.ends_with("skeleton/src/net.rs")));
    assert!(files.iter().any(|f| f.ends_with("log/src/lib.rs")));
    for file in files {
        // This file holds the scan's own test strings.
        if file.ends_with("log/tests/structure.rs") {
            continue;
        }
        let bad = scan(&fs::read_to_string(&file).unwrap());
        assert!(bad.is_empty(), "{}: {bad:?}", relative(&file));
    }
}

/// One proof of concept: its expected failure and its files.
fn parse_poc(text: &str) -> (String, Vec<(String, String)>) {
    let expect = text
        .lines()
        .find_map(|l| l.strip_prefix("// expect: "))
        .expect("an expect line")
        .to_owned();
    let mut files: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        if line.starts_with("// SPDX") || line.starts_with("// expect: ") {
            continue;
        }
        if let Some(path) = line.strip_prefix("// file: ") {
            files.push((path.to_owned(), String::new()));
            continue;
        }
        if files.is_empty() {
            files.push(("src/lib.rs".to_owned(), String::new()));
        }
        let body = &mut files.last_mut().unwrap().1;
        body.push_str(line);
        body.push('\n');
    }
    (expect, files)
}

#[test]
fn every_proof_of_concept_is_refused() {
    let services = services();
    let ws = services.join("target/poc-ws");
    let _ = fs::remove_dir_all(&ws);
    fs::create_dir_all(&ws).unwrap();

    // A workspace like services/, with one crate under its rules.
    let root = fs::read_to_string(services.join("Cargo.toml")).unwrap();
    let root = root
        .replace("members = [\"log\", \"skeleton\"]", "members = [\"poc\"]")
        .replace(
            "zaru-log = { path = \"log\" }",
            &format!(
                "zaru-log = {{ path = {:?} }}\nzaru-service-skeleton = {{ path = {:?} }}",
                services.join("log"),
                services.join("skeleton")
            ),
        );
    assert!(
        root.contains("members = [\"poc\"]"),
        "workspace members moved"
    );
    fs::write(ws.join("Cargo.toml"), root).unwrap();
    fs::copy(services.join("Cargo.lock"), ws.join("Cargo.lock")).unwrap();
    fs::copy(services.join("clippy.toml"), ws.join("clippy.toml")).unwrap();

    let mut pocs: Vec<PathBuf> = fs::read_dir(services.join("log/tests/poc"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.to_string_lossy().ends_with(".rs.txt"))
        .collect();
    pocs.sort();
    assert!(pocs.len() >= 20, "proofs of concept are missing");

    let mut failures = Vec::new();
    for poc in &pocs {
        let (expect, files) = parse_poc(&fs::read_to_string(poc).unwrap());
        let krate = ws.join("poc");
        let _ = fs::remove_dir_all(&krate);
        fs::create_dir_all(krate.join("src")).unwrap();
        fs::write(
            krate.join("Cargo.toml"),
            "[package]\nname = \"poc\"\nversion = \"0.0.0\"\nedition.workspace = true\n\
             license.workspace = true\npublish = false\n\n[dependencies]\n\
             axum.workspace = true\ntokio.workspace = true\nzaru-log.workspace = true\n\
             zaru-service-skeleton.workspace = true\n\n[lints]\nworkspace = true\n",
        )
        .unwrap();
        for (path, body) in files {
            let path = krate.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, body).unwrap();
        }
        let target = services.join("target/poc-target");
        let (ok, _, stderr) = cargo(
            &ws,
            &[
                "clippy",
                "--offline",
                "--quiet",
                "--target-dir",
                target.to_str().unwrap(),
                "--",
                "-D",
                "warnings",
            ],
        );
        let name = poc.file_name().unwrap().to_string_lossy().into_owned();
        let passed = if expect == "PASS" {
            ok
        } else {
            !ok && stderr.contains(&expect)
        };
        if !passed {
            failures.push(format!(
                "{name}: expected {expect:?}, cargo {}:\n{stderr}",
                if ok { "succeeded" } else { "failed" }
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}
