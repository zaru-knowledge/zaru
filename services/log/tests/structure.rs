// SPDX-License-Identifier: AGPL-3.0-only

//! The structure that keeps identifiers and free text out of the logs
//! (E0.4; threat model S-9; scope in ADR-0081).
//!
//! The primary guarantee is at run time (see `src/lib.rs`): every service
//! points stdin, stdout and stderr at `/dev/null` first thing, and log
//! lines go to one sink, each checked against a strict schema. The tests in
//! the last section run every proof of concept (PoC) from the reviews and
//! red teams that printed an identifier, and show that nothing reaches the
//! sink, stdout, stderr or stdin.
//!
//! The build checks here catch *accidental* leaks, by class, cheaply.
//! Deliberate evasion inside Zaru's own code is for the protected review
//! and the runtime guarantee (ADR-0081); these tests do not add one rule
//! per trick.
//!
//! 1. Only zaru-log has `tracing`, `log` or any other logging crate in its
//!    dependency graph (`cargo tree`).
//! 2. Lints: every crate but the two audited ones uses the workspace lints,
//!    which "forbid" the clippy rules; the two audited crates allow them
//!    only at the spots in [`AUDITED_SPOTS`]. Manifests are parsed as TOML,
//!    so a commented-out line does not count.
//! 3. `clippy.toml` holds exactly [`EXPECTED_RULES`] (parsed as TOML, both
//!    ways), is the only clippy config, and no `.cargo` config exists.
//! 4. The dependency graph (cargo metadata JSON): every package is a
//!    workspace member under `services/` or comes from crates.io; no
//!    `[patch]` or `[replace]`; no build-dependency or build script in a
//!    member; tokio's features are exactly [`TOKIO_FEATURES`] (no `io-std`,
//!    `process` or `fs`).
//! 5. The source scan: no `#[path]`, `include!`, `cfg(clippy)` or
//!    `cfg(not(clippy))`; no hand-written `Catalog` impl; `main` returns
//!    `()` or `ExitCode` and calls `zaru_service::run`, whose first act is
//!    to silence the standard streams.
//! 6. Every clippy PoC in `tests/poc/` fails to build under the workspace
//!    rules, and a control that logs the intended way builds.
//! 7. The runtime PoCs in `tests/poc-run/` leak with the guarantee off (the
//!    control) and leak nothing with it on.
//!
//! This file runs cargo and reads files, which clippy refuses elsewhere:
//! it is itself an audited spot.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::collections::{BTreeMap, BTreeSet};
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
    // The one panic hook, and the one file zaru-log opens (/dev/null).
    ("log/src/lib.rs", 2),
    // This file: runs cargo and reads the workspace.
    ("log/tests/structure.rs", 2),
    // The one accept call; the peer address is dropped there.
    ("skeleton/src/net.rs", 1),
    // The one thread name: the runtime's, a constant.
    ("skeleton/src/lib.rs", 1),
    // Starts the skeleton binary to check what it writes.
    ("skeleton/tests/run.rs", 1),
];

/// The two allows of `unsafe_code`: the dup2 call of `silence_std_streams`
/// and the setrlimit and prctl calls of `harden_process`.
const UNSAFE_SPOTS: &[(&str, usize)] = &[("log/src/lib.rs", 2)];

/// Exactly the rules `clippy.toml` holds, by key. Compared both ways with
/// the parsed file: a rule missing, commented out or added fails.
const EXPECTED_RULES: &[(&str, &[&str])] = &[
    (
        "disallowed-macros",
        &[
            "std::println",
            "std::print",
            "std::eprintln",
            "std::eprint",
            "std::dbg",
        ],
    ),
    (
        "disallowed-methods",
        &[
            "std::io::stdout",
            "std::io::stderr",
            "std::process::Command::new",
            "std::fs::File::create",
            "std::fs::File::create_new",
            "std::fs::OpenOptions::open",
            "std::fs::write",
            "std::fs::copy",
            "std::panic::set_hook",
            "std::panic::take_hook",
            "std::thread::Builder::name",
            "tokio::runtime::Builder::thread_name",
            "tokio::runtime::Builder::thread_name_fn",
            "std::process::exit",
            "std::process::abort",
            "axum::serve::Listener::accept",
            "axum::serve::IncomingStream::remote_addr",
            "axum::Router::into_make_service_with_connect_info",
            "tokio::net::TcpListener::accept",
            "tokio::net::TcpListener::poll_accept",
            "tokio::net::TcpStream::peer_addr",
            "tokio::net::UdpSocket::recv_from",
            "tokio::net::UdpSocket::try_recv_from",
            "tokio::net::UdpSocket::poll_recv_from",
            "tokio::net::UdpSocket::peek_from",
            "tokio::net::UdpSocket::poll_peek_from",
            "tokio::net::UdpSocket::try_peek_from",
            "tokio::net::UdpSocket::peek_sender",
            "tokio::net::UdpSocket::try_peek_sender",
            "tokio::net::UdpSocket::poll_peek_sender",
            "tokio::net::UdpSocket::peer_addr",
            "std::net::TcpListener::accept",
            "std::net::TcpListener::incoming",
            "std::net::TcpStream::peer_addr",
            "std::net::UdpSocket::recv_from",
            "std::net::UdpSocket::peek_from",
            "std::net::UdpSocket::peer_addr",
        ],
    ),
    (
        "disallowed-types",
        &[
            "std::io::Stdout",
            "std::io::Stderr",
            "std::io::StdoutLock",
            "std::io::StderrLock",
            "axum::extract::ConnectInfo",
        ],
    ),
];

/// tokio's resolved features (cargo metadata), exactly. Not `io-std`,
/// `io-util`, `process` or `fs`: those give handles on the standard streams
/// and files that clippy's std rules do not name (review 3, B1).
const TOKIO_FEATURES: &[&str] = &[
    "default",
    "libc",
    "macros",
    "mio",
    "net",
    "rt",
    "rt-multi-thread",
    "signal",
    "signal-hook-registry",
    "socket2",
    "sync",
    "time",
    "tokio-macros",
    "windows-sys",
];

/// The only source a package outside the workspace may come from.
const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";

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
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .expect("cargo runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn metadata(dir: &Path, locked: bool) -> Value {
    let mut args = vec!["metadata", "--format-version", "1", "--offline"];
    if locked {
        args.push("--locked");
    }
    let (ok, stdout, stderr) = cargo(dir, &args);
    assert!(ok, "cargo metadata failed: {stderr}");
    json(&stdout)
}

fn read_toml(path: &Path) -> Value {
    toml(
        &fs::read_to_string(path).unwrap(),
        &path.display().to_string(),
    )
}

// ---------------------------------------------------------------------------
// 1. Logging crates
// ---------------------------------------------------------------------------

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

/// `pub use` or `pub extern crate` of `tracing`, on the token stream
/// (review 3, S4: a line break does not hide it).
fn re_exports_tracing(src: &str) -> bool {
    let t = tokens(src);
    (0..t.len()).any(|i| {
        if t[i] != "pub" {
            return false;
        }
        let stmt: Vec<&str> = t[i..]
            .iter()
            .take_while(|x| *x != ";")
            .map(String::as_str)
            .collect();
        // Past `pub(crate)` and the like.
        let mut j = 1;
        if stmt.get(1) == Some(&"(") {
            while j < stmt.len() && stmt[j] != ")" {
                j += 1;
            }
            j += 1;
        }
        matches!(stmt.get(j), Some(&"use") | Some(&"extern")) && stmt.contains(&"tracing")
    })
}

#[test]
fn the_log_crate_re_exports_nothing_from_tracing() {
    assert!(re_exports_tracing("pub use\n    tracing::info;"));
    assert!(re_exports_tracing("pub(crate) use tracing as t;"));
    assert!(re_exports_tracing("pub extern crate tracing;"));
    assert!(!re_exports_tracing(
        "use tracing::Subscriber; pub fn f() {}"
    ));
    for file in rust_files(&services().join("log/src")) {
        assert!(
            !re_exports_tracing(&fs::read_to_string(&file).unwrap()),
            "{}: zaru-log must not re-export tracing",
            file.display()
        );
    }
}

// ---------------------------------------------------------------------------
// 2. Lints, from the parsed manifests
// ---------------------------------------------------------------------------

/// The workspace members: (name, crate directory, parsed Cargo.toml).
fn members(meta: &Value) -> Vec<(String, PathBuf, Value)> {
    let ids: BTreeSet<&str> = meta
        .get("workspace_members")
        .unwrap()
        .arr()
        .iter()
        .filter_map(Value::str)
        .collect();
    meta.get("packages")
        .unwrap()
        .arr()
        .iter()
        .filter(|p| ids.contains(p.at("id").and_then(Value::str).unwrap()))
        .map(|p| {
            let manifest = PathBuf::from(p.at("manifest_path").and_then(Value::str).unwrap());
            (
                p.at("name").and_then(Value::str).unwrap().to_owned(),
                manifest.parent().unwrap().to_path_buf(),
                read_toml(&manifest),
            )
        })
        .collect()
}

fn table(pairs: &[(&str, Value)]) -> Value {
    Value::Table(
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), v.clone()))
            .collect(),
    )
}

fn s(v: &str) -> Value {
    Value::Str(v.to_owned())
}

/// The `[lints]` table a crate must have: `level` for the three clippy
/// lints, and `unsafe_level` for `unsafe_code`.
fn lints(level: &str, unsafe_level: &str) -> Value {
    table(&[
        ("rust", table(&[("unsafe_code", s(unsafe_level))])),
        (
            "clippy",
            table(&[
                ("disallowed_macros", s(level)),
                ("disallowed_methods", s(level)),
                ("disallowed_types", s(level)),
            ]),
        ),
    ])
}

#[test]
fn every_crate_but_the_audited_two_forbids_the_rules() {
    let root = read_toml(&services().join("Cargo.toml"));
    assert_eq!(
        root.at("workspace.lints"),
        Some(&lints("forbid", "forbid")),
        "services/Cargo.toml: [workspace.lints] must forbid the rules and unsafe code, and set nothing else"
    );
    let members = members(&metadata(&services(), true));
    for name in AUDITED_CRATES {
        assert!(
            members.iter().any(|(n, _, _)| n == name),
            "audited crate {name} is missing"
        );
    }
    let workspace = table(&[("workspace", Value::Bool(true))]);
    for (name, _, manifest) in &members {
        let expected = match name.as_str() {
            "zaru-log" => lints("deny", "deny"),
            "zaru-service-skeleton" => lints("deny", "forbid"),
            _ => workspace.clone(),
        };
        assert_eq!(
            manifest.get("lints"),
            Some(&expected),
            "{name}: [lints] must be exactly `workspace = true` (the audited crates: their audited levels)"
        );
    }
}

#[test]
fn every_target_is_inside_its_crate() {
    let meta = metadata(&services(), true);
    let dirs: Vec<PathBuf> = members(&meta).into_iter().map(|(_, d, _)| d).collect();
    let mut n = 0;
    for p in meta.get("packages").unwrap().arr() {
        let dir = PathBuf::from(p.at("manifest_path").and_then(Value::str).unwrap());
        if !dirs.contains(&dir.parent().unwrap().to_path_buf()) {
            continue;
        }
        let d = dir.parent().unwrap();
        for t in p.get("targets").unwrap().arr() {
            n += 1;
            let src = PathBuf::from(t.at("src_path").and_then(Value::str).unwrap());
            let ok = ["src", "tests", "benches", "examples"]
                .iter()
                .any(|sub| src.starts_with(d.join(sub)));
            assert!(
                ok,
                "{}: a target's source must be in its crate's src/, tests/, benches/ or examples/",
                src.display()
            );
        }
    }
    assert!(n > 0);
}

// ---------------------------------------------------------------------------
// 3. clippy.toml, parsed
// ---------------------------------------------------------------------------

/// The rules of a parsed clippy.toml, by key; and the keys that are not
/// rule lists (a config key such as `allow-print-in-tests` would weaken a
/// rule, so none is allowed).
fn clippy_rules(config: &Value) -> (BTreeMap<String, BTreeSet<String>>, Vec<String>) {
    let mut rules = BTreeMap::new();
    let mut other = Vec::new();
    for key in config.keys() {
        if !EXPECTED_RULES.iter().any(|(k, _)| *k == key) {
            other.push(key.to_owned());
            continue;
        }
        let set: BTreeSet<String> = config
            .get(key)
            .unwrap()
            .arr()
            .iter()
            .map(|e| {
                assert_eq!(
                    e.keys(),
                    ["path", "reason"],
                    "clippy.toml: each rule is {{ path, reason }}"
                );
                e.at("path").and_then(Value::str).unwrap().to_owned()
            })
            .collect();
        rules.insert(key.to_owned(), set);
    }
    (rules, other)
}

fn expected_rules() -> BTreeMap<String, BTreeSet<String>> {
    EXPECTED_RULES
        .iter()
        .map(|(k, v)| ((*k).to_owned(), v.iter().map(|r| (*r).to_owned()).collect()))
        .collect()
}

#[test]
fn the_lint_config_holds_exactly_the_expected_rules() {
    let (rules, other) = clippy_rules(&read_toml(&services().join("clippy.toml")));
    assert!(
        other.is_empty(),
        "clippy.toml: keys that are not rule lists: {other:?}"
    );
    assert_eq!(
        rules,
        expected_rules(),
        "clippy.toml differs from EXPECTED_RULES"
    );

    // Review 3, B2: a commented-out rule is a missing rule; an extra key
    // is refused.
    let text = fs::read_to_string(services().join("clippy.toml")).unwrap();
    let commented = text.replace(
        "    { path = \"std::eprintln\"",
        "#    { path = \"std::eprintln\"",
    );
    assert_ne!(commented, text, "control: the rule is in the file");
    let (rules, _) = clippy_rules(&toml(&commented, "mutated clippy.toml"));
    assert_ne!(rules, expected_rules());
    let (_, other) = clippy_rules(&toml(
        &format!("allow-print-in-tests = true\n{text}"),
        "mutated clippy.toml",
    ));
    assert_eq!(other, ["allow-print-in-tests"]);
}

#[test]
fn nothing_overrides_the_lint_config() {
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
    // A .cargo/config could set rustflags (`--cap-lints`), `[patch]` or the
    // clippy config directory.
    assert!(cargo_configs.is_empty(), "{cargo_configs:?}");
    let repo = services().parent().unwrap().to_path_buf();
    for dir in [repo.join(".cargo"), services().join(".cargo")] {
        assert!(!dir.exists(), "{} must not exist", dir.display());
    }
}

// ---------------------------------------------------------------------------
// 4. The dependency graph, from cargo metadata
// ---------------------------------------------------------------------------

/// What is wrong with the dependency graph of the workspace at `root`.
fn graph_problems(meta: &Value, root: &Path) -> Vec<String> {
    let ids: BTreeSet<&str> = meta
        .get("workspace_members")
        .unwrap()
        .arr()
        .iter()
        .filter_map(Value::str)
        .collect();
    let mut bad = Vec::new();
    let mut tokio_id = None;
    for p in meta.get("packages").unwrap().arr() {
        let id = p.at("id").and_then(Value::str).unwrap();
        let name = p.at("name").and_then(Value::str).unwrap();
        let manifest = PathBuf::from(p.at("manifest_path").and_then(Value::str).unwrap());
        if name == "tokio" {
            tokio_id = Some(id.to_owned());
        }
        if !ids.contains(id) {
            if p.get("source").and_then(Value::str) != Some(CRATES_IO) {
                bad.push(format!(
                    "{name}: not a workspace member and not from crates.io (a path, git or [patch] source)"
                ));
            }
            continue;
        }
        if !manifest.starts_with(root) {
            bad.push(format!("{name}: a workspace member outside services/"));
        }
        for d in p.get("dependencies").unwrap().arr() {
            let dep = d.at("name").and_then(Value::str).unwrap();
            if d.get("kind").and_then(Value::str) == Some("build") {
                bad.push(format!("{name}: build-dependency {dep}"));
            }
            if let Some(path) = d.get("path").and_then(Value::str)
                && !Path::new(path).starts_with(root)
            {
                bad.push(format!("{name}: path dependency {dep} outside services/"));
            }
        }
        for t in p.get("targets").unwrap().arr() {
            if t.get("kind").unwrap().arr().contains(&s("custom-build")) {
                bad.push(format!("{name}: a build script"));
            }
        }
    }
    let tokio_id = tokio_id.expect("tokio is in the graph");
    let allowed: BTreeSet<&str> = TOKIO_FEATURES.iter().copied().collect();
    for node in meta.at("resolve.nodes").unwrap().arr() {
        if node.get("id").and_then(Value::str) == Some(tokio_id.as_str()) {
            let features: BTreeSet<&str> = node
                .get("features")
                .unwrap()
                .arr()
                .iter()
                .filter_map(Value::str)
                .collect();
            for f in features.difference(&allowed) {
                bad.push(format!("tokio feature {f} is not on the allow-list"));
            }
            for f in allowed.difference(&features) {
                bad.push(format!(
                    "tokio feature {f} is expected (update TOKIO_FEATURES)"
                ));
            }
        }
    }
    bad
}

/// What is wrong with the root manifest: `[patch]` and `[replace]`
/// redirect a crate to other code.
fn root_manifest_problems(root: &Value) -> Vec<String> {
    ["patch", "replace"]
        .iter()
        .filter(|k| root.get(k).is_some())
        .map(|k| format!("services/Cargo.toml has [{k}]"))
        .collect()
}

#[test]
fn the_dependency_graph_holds_only_members_and_crates_io() {
    let bad = graph_problems(&metadata(&services(), true), &services());
    assert!(bad.is_empty(), "{bad:#?}");
    let bad = root_manifest_problems(&read_toml(&services().join("Cargo.toml")));
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn the_graph_check_refuses_each_class() {
    // Red team 3, B3; review 3, B1: each change, in a copy of services/
    // with one more member, is refused by the same functions.
    let ws = services().join("target/graph-ws");
    harness(&ws, &["poc"]);
    let outside = services().join("target/graph-outside");
    let _ = fs::remove_dir_all(&outside);
    fs::create_dir_all(outside.join("rtlog/src")).unwrap();
    fs::write(
        outside.join("rtlog/Cargo.toml"),
        "[package]\nname = \"rtlog\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .unwrap();
    fs::write(outside.join("rtlog/src/lib.rs"), "").unwrap();

    let base = "[package]\nname = \"poc\"\nversion = \"0.0.0\"\nedition.workspace = true\n\
                license.workspace = true\npublish = false\n\n[lints]\nworkspace = true\n\n";
    let cases: &[(&str, &str, &str)] = &[
        ("control", "[dependencies]\ntokio.workspace = true\n", ""),
        (
            "tokio io-std",
            "[dependencies]\ntokio = { workspace = true, features = [\"io-std\", \"process\", \"fs\"] }\n",
            "tokio feature io-std",
        ),
        (
            "outside path",
            "[dependencies]\nrtlog = { path = \"../../graph-outside/rtlog\" }\n",
            "rtlog: not a workspace member",
        ),
        (
            "build-dependency",
            "[build-dependencies]\nlibc.workspace = true\n",
            "poc: build-dependency libc",
        ),
    ];
    for (what, deps, expect) in cases {
        let krate = ws.join("poc");
        let _ = fs::remove_dir_all(&krate);
        fs::create_dir_all(krate.join("src")).unwrap();
        fs::write(krate.join("src/lib.rs"), "").unwrap();
        fs::write(krate.join("Cargo.toml"), format!("{base}{deps}")).unwrap();
        let bad = graph_problems(&metadata(&ws, false), &ws);
        if expect.is_empty() {
            assert!(bad.is_empty(), "{what}: {bad:#?}");
        } else {
            assert!(
                bad.iter().any(|b| b.contains(expect)),
                "{what}: expected {expect:?} in {bad:#?}"
            );
        }
        if *what == "tokio io-std" {
            for f in ["process", "fs"] {
                assert!(
                    bad.iter()
                        .any(|b| b.contains(&format!("tokio feature {f} ")))
                );
            }
        }
    }
    // A build script.
    fs::write(ws.join("poc/Cargo.toml"), base).unwrap();
    fs::write(ws.join("poc/build.rs"), "fn main() {}\n").unwrap();
    let bad = graph_problems(&metadata(&ws, false), &ws);
    assert!(
        bad.iter().any(|b| b.contains("poc: a build script")),
        "{bad:#?}"
    );
    let _ = fs::remove_file(ws.join("poc/build.rs"));

    // [patch]: a local fork of a crate in the graph (one no dependent asks
    // features of, so the fork needs none).
    fs::create_dir_all(outside.join("fork/src")).unwrap();
    fs::write(
        outside.join("fork/Cargo.toml"),
        "[package]\nname = \"pin-project-lite\"\nversion = \"0.2.19\"\nedition = \"2021\"\n\n[workspace]\n",
    )
    .unwrap();
    fs::write(outside.join("fork/src/lib.rs"), "").unwrap();
    let root = fs::read_to_string(ws.join("Cargo.toml")).unwrap();
    let patched = format!(
        "{root}\n[patch.crates-io]\npin-project-lite = {{ path = \"../graph-outside/fork\" }}\n"
    );
    fs::write(ws.join("Cargo.toml"), &patched).unwrap();
    assert_eq!(
        root_manifest_problems(&toml(&patched, "patched")),
        ["services/Cargo.toml has [patch]"]
    );
    let bad = graph_problems(&metadata(&ws, false), &ws);
    assert!(
        bad.iter()
            .any(|b| b.starts_with("pin-project-lite: not a workspace member")),
        "{bad:#?}"
    );
}

// ---------------------------------------------------------------------------
// Files and the allow count
// ---------------------------------------------------------------------------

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

fn squash(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Mentions of `needle` in every `.rs` file, by file.
fn mentions(needle: &str) -> BTreeMap<String, usize> {
    let mut found = BTreeMap::new();
    for file in rust_files(&services()) {
        let n = squash(&fs::read_to_string(&file).unwrap())
            .matches(needle)
            .count();
        if n > 0 {
            found.insert(relative(&file), n);
        }
    }
    found
}

fn spots(list: &[(&str, usize)]) -> BTreeMap<String, usize> {
    list.iter().map(|(f, n)| ((*f).to_owned(), *n)).collect()
}

#[test]
fn allows_are_only_at_the_audited_spots() {
    // Built from pieces, so this file does not count itself.
    assert_eq!(
        mentions(&["clippy", "::disallowed_"].concat()),
        spots(AUDITED_SPOTS),
        "an allow of the disallowed-* lints outside the audited spots"
    );
    assert_eq!(
        mentions(&["allow(unsafe", "_code"].concat()),
        spots(UNSAFE_SPOTS),
        "an allow of unsafe code outside the audited spot"
    );
    for g in [
        ["clippy", "::all"].concat(),
        ["clippy", "::style"].concat(),
        ["allow", "(warnings"].concat(),
        ["expect", "(warnings"].concat(),
    ] {
        assert!(
            mentions(&g).is_empty(),
            "a lint group that holds the rules is lowered: {g}"
        );
    }
}

// ---------------------------------------------------------------------------
// 5. The source scan
// ---------------------------------------------------------------------------

/// What the source scan refuses in one file, as messages. `log_crate` is
/// true for `log/src/lib.rs`, which defines the catalog seal.
fn scan(text: &str, log_crate: bool) -> Vec<&'static str> {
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
        // Red team 3, B1: `cfg(clippy)`, `cfg(not(clippy))`, `cfg!(..)` and
        // `cfg_attr(clippy, ..)` give clippy different code from the build.
        // Only the predicate of `cfg_attr` counts, so `cfg_attr(test,
        // allow(clippy::x))` is not refused here.
        if matches!(at(i), "cfg" | "cfg_attr") {
            let attr = at(i) == "cfg_attr";
            let mut j = i + 1;
            if at(j) == "!" {
                j += 1;
            }
            if at(j) == "(" {
                let mut depth = 0;
                while j < t.len() {
                    match at(j) {
                        "(" => depth += 1,
                        ")" => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        "," if attr && depth == 1 => break,
                        "clippy" if at(j + 1) != ":" => {
                            bad.push("cfg on clippy: clippy must see the code the build compiles");
                        }
                        _ => {}
                    }
                    j += 1;
                }
            }
        }
        // `Catalog` is sealed: only `catalog!` (in zaru-log) implements it.
        if !log_crate && at(i) == "__private" {
            bad.push("the catalog seal is zaru-log's alone");
        }
        if !log_crate && at(i) == "impl" {
            let head: Vec<&str> = t[i..]
                .iter()
                .map(String::as_str)
                .take_while(|tok| !matches!(*tok, "{" | ";"))
                .collect();
            if let Some(f) = head.iter().position(|tok| *tok == "for")
                && head[..f]
                    .iter()
                    .any(|tok| matches!(*tok, "Catalog" | "Sealed"))
            {
                bad.push("a hand-written Catalog impl: declare catalogs with catalog!");
            }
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
    let refused = |src: &str| !scan(src, false).is_empty();
    // Red team 1, B4: code pulled in from outside `src`.
    assert!(refused(r#"#[path = "../other/m.rs"] mod m;"#));
    assert!(refused(r#"#[ path = "x/.y.rs" ] mod y;"#));
    assert!(refused(r#"#[cfg_attr(all(), path = "x.rs")] mod x;"#));
    assert!(refused(r#"include!("../../outside.rs");"#));
    assert!(refused(r#"std::include! ("x.rs");"#));
    assert!(refused("use std::{include as inc};"));
    assert!(refused("fn main() -> Result<(), String> { Ok(()) }"));
    // Red team 3, B1: code clippy does not see.
    assert!(refused("#[cfg(not(clippy))] fn leak() {}"));
    assert!(refused("#[cfg(clippy)] fn quiet() {}"));
    assert!(refused("#[cfg(all(unix, not(clippy)))] fn leak() {}"));
    assert!(refused("#[cfg_attr(not(clippy), path = \"x\")] mod x;"));
    assert!(refused(
        "#[cfg_attr(not(clippy), allow(dead_code))] fn f() {}"
    ));
    assert!(refused("if cfg!(clippy) { }"));
    // Review 3, S1: a hand-written catalog.
    assert!(refused("impl zaru_log::Catalog for Leak { }"));
    assert!(refused("impl<T: Copy> Catalog for Leak<T> { }"));
    assert!(refused("impl zaru_log::__private::Sealed for Leak {}"));
    assert!(scan("impl $crate::__private::Sealed for $name {}", true).is_empty());
    // Not hidden behind a `//` inside a string, or a raw string.
    assert!(refused(r#"let u = "http://x"; include!("../x.rs");"#));
    assert!(refused(r##"let u = r#"//"#; #[path = "y.rs"] mod y;"##));
    // What is fine.
    let fine = |src: &str| scan(src, false).is_empty();
    assert!(fine(
        r#"let path = "x"; include_str!("a.txt"); fn included() {}"#
    ));
    assert!(fine(
        "// a comment may say include!(..) or #[path = ..] or cfg(clippy)\n"
    ));
    assert!(fine(r#"let s = "include!(x) #[path = "y"]";"#));
    assert!(fine("fn main() -> ExitCode { run() }"));
    assert!(fine("fn main() {}"));
    assert!(fine(
        "#[cfg_attr(test, allow(clippy::unwrap_used))] fn f() {}"
    ));
    assert!(fine(
        "#[cfg(unix)] fn f() {} impl MessageText for X {} impl Display for Catalog {}"
    ));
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
        let log_crate = file.ends_with("log/src/lib.rs");
        let bad = scan(&fs::read_to_string(&file).unwrap(), log_crate);
        assert!(bad.is_empty(), "{}: {bad:?}", relative(&file));
    }
}

/// Why a binary's source is not one `main` whose body is exactly one call
/// `zaru_service::run(a, b)`, each argument a closure or a path, or `None`.
/// That shape means nothing the service builds (its routes, its catalogs)
/// runs before `run` has silenced the standard streams and installed the
/// panic hook (review 4, B1: `run(routes(), ..)` built the router first,
/// and a panic there printed its payload).
fn main_shape_problem(src: &str) -> Option<String> {
    let t = tokens(src);
    let is_word = |s: &str| s.chars().all(|c| c.is_alphanumeric() || c == '_');
    // `fn main` or `fn r#main`, exactly once.
    let mains: Vec<usize> = (0..t.len())
        .filter(|&i| {
            t[i] == "fn"
                && (t.get(i + 1).map(String::as_str) == Some("main")
                    || t[i + 1..]
                        .iter()
                        .take(3)
                        .map(String::as_str)
                        .eq(["r", "#", "main"]))
        })
        .collect();
    if mains.len() != 1 {
        return Some(format!("{} definitions of main, not one", mains.len()));
    }
    let at = mains[0];
    if at > 0 && t[at - 1] == "]" {
        return Some("an attribute on main (it would run code first)".to_owned());
    }
    let name_end = if t[at + 1] == "main" { at + 2 } else { at + 4 };
    let open = name_end + t[name_end..].iter().position(|x| x == "{")?;
    let signature = t[name_end..open].join(" ");
    if signature != "( ) - > ExitCode" && signature != "( ) - > std : : process : : ExitCode" {
        return Some(format!(
            "main's signature is `{signature}`, not `() -> ExitCode`"
        ));
    }
    // The body, to the matching brace.
    let mut depth = 0;
    let mut close = None;
    for (i, x) in t.iter().enumerate().skip(open) {
        match x.as_str() {
            "{" => depth += 1,
            "}" => {
                depth -= 1;
                if depth == 0 {
                    close = Some(i);
                    break;
                }
            }
            _ => {}
        }
    }
    let body = &t[open + 1..close?];
    let head = ["zaru_service", ":", ":", "run", "("];
    if body.len() < head.len() + 1
        || !body[..head.len()].iter().map(String::as_str).eq(head)
        || body.last().map(String::as_str) != Some(")")
    {
        return Some(format!(
            "main's body is `{}`, not one call zaru_service::run(..)",
            body.join(" ")
        ));
    }
    // The arguments, split at top-level commas; the call's `(` must close
    // at the body's last token.
    let inner = &body[head.len()..body.len() - 1];
    let mut args: Vec<Vec<&str>> = vec![Vec::new()];
    let mut depth = 0i32;
    for x in inner {
        match x.as_str() {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth -= 1,
            "," if depth == 0 => {
                args.push(Vec::new());
                continue;
            }
            _ => {}
        }
        if depth < 0 {
            return Some("main's body is more than one call".to_owned());
        }
        args.last_mut().unwrap().push(x.as_str());
    }
    if args.last().is_some_and(Vec::is_empty) {
        args.pop();
    }
    if args.len() != 2 {
        return Some(format!(
            "zaru_service::run takes 2 arguments, not {}",
            args.len()
        ));
    }
    for arg in &args {
        let closure = arg.starts_with(&["|", "|"]) || arg.starts_with(&["move", "|", "|"]);
        let path =
            !arg.is_empty() && is_word(arg[0]) && arg.iter().all(|x| *x == ":" || is_word(x));
        if !closure && !path {
            return Some(format!(
                "argument `{}` of zaru_service::run is neither a closure nor a path: it would run before the streams are silenced",
                arg.join(" ")
            ));
        }
    }
    None
}

#[test]
fn every_binary_is_one_call_to_run_and_run_silences_first() {
    // Every binary of every member is exactly `zaru_service::run(..)` with
    // closure or path arguments (red team 3, B2: an accidental `main` of
    // its own would skip the guarantee; review 4, B1: code before the call
    // or in its arguments ran before it).
    let meta = metadata(&services(), true);
    let mut bins = 0;
    for p in meta.get("packages").unwrap().arr() {
        if p.get("source").and_then(Value::str).is_some() {
            continue;
        }
        for t in p.get("targets").unwrap().arr() {
            if t.get("kind").unwrap().arr().contains(&s("bin")) {
                bins += 1;
                let src = t.at("src_path").and_then(Value::str).unwrap();
                let problem = main_shape_problem(&fs::read_to_string(src).unwrap());
                assert_eq!(problem, None, "{src}");
            }
        }
    }
    assert!(bins >= 1);

    // The check itself: what it accepts and what it refuses.
    for good in [
        "fn main() -> ExitCode { zaru_service::run(Router::new, Schema::new) }",
        "fn main() -> std::process::ExitCode { zaru_service::run(routes, || Schema::new().messages::<M>(),) }",
        "fn main() -> ExitCode { zaru_service::run(move || build(&CONFIG), || { let s = Schema::new(); s }) }",
    ] {
        assert_eq!(main_shape_problem(good), None, "{good}");
    }
    for bad in [
        // Review 4, B1: the router is built (and may panic) before `run`.
        "fn main() -> ExitCode { zaru_service::run(routes(), Schema::new()) }",
        "fn main() -> ExitCode { let r = routes(); zaru_service::run(move || r, Schema::new) }",
        "fn main() -> ExitCode { zaru_service::run({ load(); || r }, Schema::new) }",
        "fn main() -> ExitCode { zaru_service::run(a, b); zaru_service::run(a, b) }",
        "fn main() -> ExitCode { zaru_service::run(a, b, c) }",
        "fn main() -> ExitCode { zaru_service::run(a) }",
        "fn main() -> ExitCode { return zaru_service::run(a, b); }",
        "#[tokio::main] fn main() -> ExitCode { zaru_service::run(a, b) }",
        "fn main() -> Result<(), E> { zaru_service::run(a, b) }",
        "fn main() { serve() }",
        "fn r#main() -> ExitCode { zaru_service::run(a, b) } fn main() -> ExitCode { zaru_service::run(a, b) }",
        "fn other() {}",
    ] {
        assert!(main_shape_problem(bad).is_some(), "accepted: {bad}");
    }

    // `run` silences the standard streams first and hardens the process
    // second, before the panic hook, the runtime or any service code.
    let lib = tokens(&fs::read_to_string(services().join("skeleton/src/lib.rs")).unwrap());
    let start = lib
        .windows(4)
        .position(|w| w[0] == "pub" && w[1] == "fn" && w[2] == "run" && w[3] == "(")
        .expect("zaru_service::run");
    let body = start + lib[start..].iter().position(|t| t == "{").unwrap() + 1;
    let first_two = [
        "if zaru_log : : silence_std_streams ( ) . is_err ( ) { return ExitCode : : from ( 2 ) ; }",
        "if zaru_log : : harden_process ( ) . is_err ( ) { return ExitCode : : from ( 2 ) ; }",
    ]
    .join(" ");
    let n = first_two.split(' ').count();
    assert_eq!(
        lib[body..body + n].join(" "),
        first_two,
        "run must first silence the streams, then harden the process"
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

// ---------------------------------------------------------------------------
// The harness: a copy of services/ with more members
// ---------------------------------------------------------------------------

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap();
        if name == "target" {
            continue;
        }
        if fs::symlink_metadata(&path).unwrap().is_dir() {
            copy_dir(&path, &to.join(name));
        } else {
            fs::copy(&path, to.join(name)).unwrap();
        }
    }
}

/// Make `ws` a copy of services/ (root manifest, lock file, clippy.toml and
/// every member crate) whose members are services/'s plus `extra`. The
/// members come from the parsed manifest, so a new service does not break
/// the harness (review 3, S3; red team 3, N1).
fn harness(ws: &Path, extra: &[&str]) {
    let services = services();
    let _ = fs::remove_dir_all(ws);
    fs::create_dir_all(ws).unwrap();
    let text = fs::read_to_string(services.join("Cargo.toml")).unwrap();
    let root = toml(&text, "services/Cargo.toml");
    let workspace = root.get("workspace").expect("[workspace]");
    for key in workspace.keys() {
        assert!(
            ["resolver", "members", "package", "dependencies", "lints"].contains(&key),
            "the harness does not know [workspace] key {key}: teach it"
        );
    }
    let members: Vec<String> = workspace
        .get("members")
        .unwrap()
        .arr()
        .iter()
        .map(|m| m.str().unwrap().to_owned())
        .collect();
    let all: Vec<String> = members
        .iter()
        .cloned()
        .chain(extra.iter().map(|e| (*e).to_owned()))
        .collect();
    let mut out = format!(
        "[workspace]\nresolver = {:?}\nmembers = {:?}\n\n",
        workspace.get("resolver").and_then(Value::str).unwrap(),
        all
    );
    // Every other table, as written. A table header starts a line.
    let mut keep = false;
    for line in text.lines() {
        if line.starts_with('[') {
            keep = line.trim() != "[workspace]";
        }
        if keep {
            out.push_str(line);
            out.push('\n');
        }
    }
    fs::write(ws.join("Cargo.toml"), out).unwrap();
    fs::copy(services.join("Cargo.lock"), ws.join("Cargo.lock")).unwrap();
    fs::copy(services.join("clippy.toml"), ws.join("clippy.toml")).unwrap();
    for m in &members {
        copy_dir(&services.join(m), &ws.join(m));
    }
}

#[test]
fn the_harness_copies_any_members() {
    let ws = services().join("target/harness-ws");
    harness(&ws, &["poc", "other"]);
    let root = read_toml(&ws.join("Cargo.toml"));
    let members: Vec<&str> = root
        .at("workspace.members")
        .unwrap()
        .arr()
        .iter()
        .filter_map(Value::str)
        .collect();
    assert_eq!(members, ["log", "skeleton", "poc", "other"]);
    assert_eq!(
        root.at("workspace.lints"),
        read_toml(&services().join("Cargo.toml")).at("workspace.lints")
    );
    assert!(ws.join("skeleton/src/lib.rs").exists());
}

// ---------------------------------------------------------------------------
// 6. The clippy proofs of concept
// ---------------------------------------------------------------------------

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
    harness(&ws, &["poc"]);
    let target = services.join("target/poc-target");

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
             zaru-service-skeleton = { path = \"../skeleton\" }\n\n[lints]\nworkspace = true\n",
        )
        .unwrap();
        for (path, body) in files {
            let path = krate.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, body).unwrap();
        }
        let (ok, _, stderr) = cargo(
            &ws,
            &[
                "clippy",
                "--offline",
                "--quiet",
                "-p",
                "poc",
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

// ---------------------------------------------------------------------------
// 7. The runtime guarantee, against every PoC that printed an identifier
// ---------------------------------------------------------------------------

/// What one run of a PoC binary wrote: on stdout, stderr and stdin (a
/// socket, so a write to a copy of stdin can be seen), and on the sink.
#[cfg(unix)]
struct Captured {
    streams: String,
    sink: Vec<String>,
}

#[cfg(unix)]
fn run_poc(bin: &Path, control: bool, tag: &str) -> Captured {
    use std::io::Read;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::process::Stdio;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    let path = std::env::temp_dir().join(format!("zrt{}{tag}.sock", std::process::id()));
    let _ = fs::remove_file(&path);
    let listener = UnixListener::bind(&path).unwrap();
    listener.set_nonblocking(true).unwrap();
    let sink = Arc::new(Mutex::new(Vec::new()));
    let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let acceptor = {
        let (sink, done) = (sink.clone(), done.clone());
        std::thread::spawn(move || {
            let mut readers = Vec::new();
            while !done.load(std::sync::atomic::Ordering::SeqCst) {
                match listener.accept() {
                    Ok((mut conn, _)) => {
                        conn.set_nonblocking(false).unwrap();
                        let sink = sink.clone();
                        readers.push(std::thread::spawn(move || {
                            let mut buf = Vec::new();
                            let _ = conn.read_to_end(&mut buf);
                            sink.lock().unwrap().extend_from_slice(&buf);
                        }));
                    }
                    Err(_) => std::thread::sleep(Duration::from_millis(5)),
                }
            }
            for r in readers {
                let _ = r.join();
            }
        })
    };

    let (mut ours, theirs) = UnixStream::pair().unwrap();
    // Set before the child runs: macOS refuses it once the peer is closed.
    ours.set_read_timeout(Some(Duration::from_millis(300)))
        .unwrap();
    let mut cmd = Command::new(bin);
    cmd.arg("user-7f3a9c")
        .env("ZARU_LOG_SOCKET", &path)
        .env_remove("ZARU_LOG")
        .stdin(Stdio::from(std::os::fd::OwnedFd::from(theirs)))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if control {
        cmd.env("POC_CONTROL", "1");
    } else {
        cmd.env_remove("POC_CONTROL");
    }
    let mut child = cmd.spawn().unwrap();
    drop(cmd);
    let mut out = child.stdout.take().unwrap();
    let mut err = child.stderr.take().unwrap();
    let readers = [
        std::thread::spawn(move || {
            let mut b = Vec::new();
            let _ = out.read_to_end(&mut b);
            b
        }),
        std::thread::spawn(move || {
            let mut b = Vec::new();
            let _ = err.read_to_end(&mut b);
            b
        }),
    ];
    let deadline = Instant::now() + Duration::from_secs(60);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() > deadline {
            let _ = child.kill();
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let mut stdin_side = Vec::new();
    let _ = ours.read_to_end(&mut stdin_side);
    let mut streams = String::from_utf8_lossy(&stdin_side).into_owned();
    for r in readers {
        streams.push_str(&String::from_utf8_lossy(&r.join().unwrap()));
    }
    // Let the sink readers finish the child's last bytes.
    std::thread::sleep(Duration::from_millis(100));
    done.store(true, std::sync::atomic::Ordering::SeqCst);
    acceptor.join().unwrap();
    let _ = fs::remove_file(&path);
    let sink = String::from_utf8_lossy(&sink.lock().unwrap()).into_owned();
    Captured {
        streams,
        sink: sink.lines().map(str::to_owned).collect(),
    }
}

#[cfg(unix)]
#[test]
fn the_runtime_guarantee_silences_every_proof_of_concept() {
    let services = services();
    let ws = services.join("target/poc-run-ws");
    harness(&ws, &["leak"]);
    let outside = services.join("target/poc-run-outside");
    let _ = fs::remove_dir_all(&outside);
    fs::create_dir_all(outside.join("src")).unwrap();
    fs::write(
        outside.join("Cargo.toml"),
        "[package]\nname = \"rtlog\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .unwrap();
    fs::write(
        outside.join("src/lib.rs"),
        "pub fn note(s: &str) { println!(\"{s}\"); }\n",
    )
    .unwrap();

    let dir = services.join("log/tests/poc-run");
    let krate = ws.join("leak");
    fs::create_dir_all(krate.join("src/bin")).unwrap();
    // No [lints]: this crate is built with plain cargo, as a service whose
    // code got past every build check would be.
    fs::write(
        krate.join("Cargo.toml"),
        "[package]\nname = \"leak\"\nversion = \"0.0.0\"\nedition.workspace = true\n\
         license.workspace = true\npublish = false\n\n[dependencies]\n\
         tokio = { workspace = true, features = [\"io-std\", \"io-util\", \"process\", \"fs\", \"rt\"] }\n\
         axum.workspace = true\nzaru-log.workspace = true\n\
         zaru-service-skeleton = { path = \"../skeleton\" }\n\
         rtlog = { path = \"../../poc-run-outside\" }\n",
    )
    .unwrap();
    fs::copy(dir.join("lib.rs.txt"), krate.join("src/lib.rs")).unwrap();
    let mut pocs = Vec::new();
    for entry in fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let Some(stem) = name.strip_suffix(".rs.txt") else {
            continue;
        };
        if stem == "lib" {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        let marker = text
            .lines()
            .find_map(|l| l.strip_prefix("// marker: "))
            .expect("a marker line")
            .to_owned();
        fs::write(krate.join(format!("src/bin/{stem}.rs")), text).unwrap();
        pocs.push((stem.to_owned(), marker));
    }
    pocs.sort();
    assert!(pocs.len() >= 14, "runtime proofs of concept are missing");

    let target = services.join("target/poc-run-target");
    let (ok, _, stderr) = cargo(
        &ws,
        &[
            "build",
            "--offline",
            "--quiet",
            "-p",
            "leak",
            "--bins",
            "--target-dir",
            target.to_str().unwrap(),
        ],
    );
    assert!(ok, "the runtime PoCs must build: {stderr}");

    let schema = zaru_log::Schema::new().messages::<Started>();
    let mut failures = Vec::new();
    for (i, (name, marker)) in pocs.iter().enumerate() {
        let bin = target.join("debug").join(name);
        // Control: without the guarantee, the PoC leaks the marker.
        let c = run_poc(&bin, true, &format!("c{i}"));
        let leaked = c.streams.contains(marker.as_str())
            || c.sink.iter().any(|l| l.contains(marker.as_str()));
        if !leaked {
            failures.push(format!(
                "{name}: the control did not leak {marker:?}: {:?}",
                c.streams
            ));
        }
        // With it: nothing on the streams, and every line that passes the
        // schema (what the collector stores) is free of the marker.
        let r = run_poc(&bin, false, &format!("r{i}"));
        if r.streams.contains(marker.as_str()) || !r.streams.is_empty() {
            failures.push(format!(
                "{name}: wrote to a standard stream: {:?}",
                r.streams
            ));
        }
        let stored: Vec<&String> = r
            .sink
            .iter()
            .filter(|l| schema.validate(l).is_ok())
            .collect();
        if stored.iter().any(|l| l.contains(marker.as_str())) {
            failures.push(format!("{name}: the marker reached the store: {stored:?}"));
        }
        if !stored
            .iter()
            .any(|l| *l == r#"{"level":"info","message":"started"}"#)
        {
            failures.push(format!(
                "{name}: the legitimate line is missing: {:?}",
                r.sink
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// The PoC crate's catalog, for the collector's schema in the test above.
zaru_log::catalog! {
    enum Started: MessageText {
        Started => "started",
    }
}

// ---------------------------------------------------------------------------
// Parsers. No third-party crate may be added for a test, so these read just
// enough TOML (Cargo manifests, clippy.toml) and JSON (cargo metadata) to
// check structure instead of text. Anything they do not understand is a
// test failure, never a skip.
// ---------------------------------------------------------------------------

/// A TOML or JSON value.
#[derive(Clone, Debug, PartialEq)]
enum Value {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<Value>),
    Table(BTreeMap<String, Value>),
}

impl Value {
    fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Table(t) => t.get(key),
            _ => None,
        }
    }

    /// The value at a dotted path (`workspace.lints.clippy`).
    fn at(&self, path: &str) -> Option<&Value> {
        path.split('.').try_fold(self, |v, k| v.get(k))
    }

    fn str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    fn arr(&self) -> &[Value] {
        match self {
            Value::Arr(a) => a,
            _ => &[],
        }
    }

    fn table(&self) -> Option<&BTreeMap<String, Value>> {
        match self {
            Value::Table(t) => Some(t),
            _ => None,
        }
    }

    fn keys(&self) -> Vec<&str> {
        self.table()
            .map(|t| t.keys().map(String::as_str).collect())
            .unwrap_or_default()
    }
}

struct Cursor<'a> {
    c: Vec<char>,
    i: usize,
    what: &'a str,
}

impl Cursor<'_> {
    fn new<'a>(text: &str, what: &'a str) -> Cursor<'a> {
        Cursor {
            c: text.chars().collect(),
            i: 0,
            what,
        }
    }

    fn peek(&self) -> Option<char> {
        self.c.get(self.i).copied()
    }

    fn fail(&self, msg: &str) -> ! {
        let line = self.c[..self.i.min(self.c.len())]
            .iter()
            .filter(|c| **c == '\n')
            .count()
            + 1;
        panic!("{}: line {line}: {msg}", self.what)
    }

    fn expect(&mut self, ch: char) {
        if self.peek() != Some(ch) {
            self.fail(&format!("expected {ch:?}"));
        }
        self.i += 1;
    }

    /// Skip spaces and tabs; with `newlines`, also newlines and comments.
    fn skip(&mut self, newlines: bool) {
        while let Some(ch) = self.peek() {
            match ch {
                ' ' | '\t' | '\r' => self.i += 1,
                '\n' if newlines => self.i += 1,
                '#' if newlines => {
                    while self.peek().is_some_and(|c| c != '\n') {
                        self.i += 1;
                    }
                }
                _ => break,
            }
        }
    }

    /// The rest of a TOML line must be empty or a comment.
    fn end_of_line(&mut self) {
        self.skip(false);
        if self.peek() == Some('#') {
            while self.peek().is_some_and(|c| c != '\n') {
                self.i += 1;
            }
        }
        match self.peek() {
            None => {}
            Some('\n') => self.i += 1,
            Some(_) => self.fail("expected the end of the line"),
        }
    }

    fn basic_string(&mut self) -> String {
        self.expect('"');
        if self.peek() == Some('"') && self.c.get(self.i + 1) == Some(&'"') {
            self.fail("multi-line strings are not used here");
        }
        let mut out = String::new();
        loop {
            let Some(ch) = self.peek() else {
                self.fail("unterminated string")
            };
            self.i += 1;
            match ch {
                '"' => return out,
                '\n' => self.fail("newline in a string"),
                '\\' => {
                    let Some(e) = self.peek() else {
                        self.fail("bad escape")
                    };
                    self.i += 1;
                    match e {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'n' => out.push('\n'),
                        't' => out.push('\t'),
                        'r' => out.push('\r'),
                        'b' => out.push('\u{8}'),
                        'f' => out.push('\u{c}'),
                        'u' => {
                            let hex: String = self.c[self.i..(self.i + 4).min(self.c.len())]
                                .iter()
                                .collect();
                            self.i += 4;
                            let ch = u32::from_str_radix(&hex, 16)
                                .ok()
                                .and_then(char::from_u32)
                                .unwrap_or_else(|| self.fail("bad \\u escape"));
                            out.push(ch);
                        }
                        _ => self.fail("bad escape"),
                    }
                }
                ch => out.push(ch),
            }
        }
    }

    fn literal_string(&mut self) -> String {
        self.expect('\'');
        let mut out = String::new();
        loop {
            match self.peek() {
                None | Some('\n') => self.fail("unterminated literal string"),
                Some('\'') => {
                    self.i += 1;
                    return out;
                }
                Some(ch) => {
                    out.push(ch);
                    self.i += 1;
                }
            }
        }
    }

    fn bare_word(&mut self) -> String {
        let start = self.i;
        while self.peek().is_some_and(|c| {
            c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '+' || c == '.'
        }) {
            self.i += 1;
        }
        if start == self.i {
            self.fail("expected a value");
        }
        self.c[start..self.i].iter().collect()
    }

    // TOML ------------------------------------------------------------------

    fn toml_key_part(&mut self) -> String {
        self.skip(false);
        let k = match self.peek() {
            Some('"') => self.basic_string(),
            Some('\'') => self.literal_string(),
            _ => {
                let start = self.i;
                while self
                    .peek()
                    .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                {
                    self.i += 1;
                }
                if start == self.i {
                    self.fail("expected a key");
                }
                self.c[start..self.i].iter().collect()
            }
        };
        self.skip(false);
        k
    }

    fn toml_key(&mut self) -> Vec<String> {
        let mut parts = vec![self.toml_key_part()];
        while self.peek() == Some('.') {
            self.i += 1;
            parts.push(self.toml_key_part());
        }
        parts
    }

    fn toml_value(&mut self) -> Value {
        self.skip(false);
        match self.peek() {
            Some('"') => Value::Str(self.basic_string()),
            Some('\'') => Value::Str(self.literal_string()),
            Some('[') => {
                self.i += 1;
                let mut items = Vec::new();
                loop {
                    self.skip(true);
                    if self.peek() == Some(']') {
                        self.i += 1;
                        return Value::Arr(items);
                    }
                    items.push(self.toml_value());
                    self.skip(true);
                    match self.peek() {
                        Some(',') => self.i += 1,
                        Some(']') => {}
                        _ => self.fail("expected , or ] in an array"),
                    }
                }
            }
            Some('{') => {
                self.i += 1;
                let mut t = Value::Table(BTreeMap::new());
                self.skip(false);
                if self.peek() == Some('}') {
                    self.i += 1;
                    return t;
                }
                loop {
                    let key = self.toml_key();
                    self.expect('=');
                    let v = self.toml_value();
                    self.insert(&mut t, &key, v);
                    self.skip(false);
                    match self.peek() {
                        Some(',') => self.i += 1,
                        Some('}') => {
                            self.i += 1;
                            return t;
                        }
                        _ => self.fail("expected , or } in an inline table"),
                    }
                }
            }
            _ => {
                let w = self.bare_word();
                match w.as_str() {
                    "true" => Value::Bool(true),
                    "false" => Value::Bool(false),
                    w if w.bytes().all(|b| b.is_ascii_digit() || b == b'_')
                        || (w.starts_with(['-', '+'])
                            && w[1..].bytes().all(|b| b.is_ascii_digit())) =>
                    {
                        Value::Num(w.to_owned())
                    }
                    _ => self.fail(&format!("unsupported value {w:?}")),
                }
            }
        }
    }

    /// The table at `path` under `root`, created if missing; a key that
    /// holds an array of tables gives its last table.
    fn table_at<'v>(&self, root: &'v mut Value, path: &[String]) -> &'v mut Value {
        let mut cur = root;
        for k in path {
            let Value::Table(t) = cur else {
                self.fail("a key is both a value and a table")
            };
            cur = t
                .entry(k.clone())
                .or_insert_with(|| Value::Table(BTreeMap::new()));
            if let Value::Arr(a) = cur {
                cur = a
                    .last_mut()
                    .unwrap_or_else(|| self.fail("empty array of tables"));
            }
        }
        cur
    }

    fn insert(&self, root: &mut Value, key: &[String], v: Value) {
        let (last, parents) = key.split_last().unwrap();
        let Value::Table(t) = self.table_at(root, parents) else {
            self.fail("a key is both a value and a table")
        };
        if t.insert(last.clone(), v).is_some() {
            self.fail(&format!("duplicate key {last}"));
        }
    }
}

/// Parse a TOML document (the subset Cargo manifests and clippy.toml use).
/// Comments are dropped: a commented-out line is not there.
fn toml(text: &str, what: &str) -> Value {
    let mut p = Cursor::new(text, what);
    let mut root = Value::Table(BTreeMap::new());
    let mut current: Vec<String> = Vec::new();
    loop {
        p.skip(true);
        let Some(ch) = p.peek() else { return root };
        if ch == '[' {
            p.i += 1;
            let array = p.peek() == Some('[');
            if array {
                p.i += 1;
            }
            let path = p.toml_key();
            p.expect(']');
            if array {
                p.expect(']');
                let (last, parents) = path.split_last().unwrap();
                let Value::Table(t) = p.table_at(&mut root, parents) else {
                    p.fail("bad array of tables")
                };
                let entry = t
                    .entry(last.clone())
                    .or_insert_with(|| Value::Arr(Vec::new()));
                let Value::Arr(a) = entry else {
                    p.fail("a key is both a table and an array of tables")
                };
                a.push(Value::Table(BTreeMap::new()));
            } else {
                p.table_at(&mut root, &path);
            }
            current = path;
            p.end_of_line();
        } else {
            let key = p.toml_key();
            p.expect('=');
            let v = p.toml_value();
            let mut full = current.clone();
            full.extend(key);
            p.insert(&mut root, &full, v);
            p.end_of_line();
        }
    }
}

/// Parse a JSON document (cargo metadata's output).
fn json(text: &str) -> Value {
    fn value(p: &mut Cursor) -> Value {
        p.skip(true);
        match p.peek() {
            Some('"') => Value::Str(p.basic_string()),
            Some('[') => {
                p.i += 1;
                let mut items = Vec::new();
                p.skip(true);
                if p.peek() == Some(']') {
                    p.i += 1;
                    return Value::Arr(items);
                }
                loop {
                    items.push(value(p));
                    p.skip(true);
                    match p.peek() {
                        Some(',') => p.i += 1,
                        Some(']') => {
                            p.i += 1;
                            return Value::Arr(items);
                        }
                        _ => p.fail("expected , or ]"),
                    }
                }
            }
            Some('{') => {
                p.i += 1;
                let mut t = BTreeMap::new();
                p.skip(true);
                if p.peek() == Some('}') {
                    p.i += 1;
                    return Value::Table(t);
                }
                loop {
                    p.skip(true);
                    let k = p.basic_string();
                    p.skip(true);
                    p.expect(':');
                    let v = value(p);
                    t.insert(k, v);
                    p.skip(true);
                    match p.peek() {
                        Some(',') => p.i += 1,
                        Some('}') => {
                            p.i += 1;
                            return Value::Table(t);
                        }
                        _ => p.fail("expected , or }"),
                    }
                }
            }
            _ => match p.bare_word().as_str() {
                "null" => Value::Null,
                "true" => Value::Bool(true),
                "false" => Value::Bool(false),
                n => Value::Num(n.to_owned()),
            },
        }
    }
    // JSON has no comments; `#` never appears outside a string in cargo's
    // output, so `skip(true)` is safe here.
    let mut p = Cursor::new(text, "cargo metadata");
    let v = value(&mut p);
    p.skip(true);
    if p.peek().is_some() {
        p.fail("trailing data");
    }
    v
}

#[test]
fn the_parsers_read_what_they_should() {
    let t = toml(
        "# c\n[a]\nb = \"x#y\" # c\nc.d = true\n\"e.f\" = [1, 'g', { h = \"i\" },\n  # c\n]\n\
         [[bin]]\nname = \"p\"\n[[bin]]\nname = \"q\"\n[a.k]\nz = -1\n",
        "test",
    );
    assert_eq!(t.at("a.b").and_then(Value::str), Some("x#y"));
    assert_eq!(t.at("a.c.d"), Some(&Value::Bool(true)));
    assert_eq!(t.get("a").unwrap().get("e.f").unwrap().arr().len(), 3);
    assert_eq!(t.get("bin").unwrap().arr().len(), 2);
    assert_eq!(t.at("a.k.z"), Some(&Value::Num("-1".to_owned())));
    // A commented-out line is not there.
    let t = toml("[lints]\n# workspace = true\n", "test");
    assert_eq!(t.get("lints").unwrap().keys(), Vec::<&str>::new());
    let j = json(r#"{"a":[1,null,{"b":"c\"A"}],"d":true}"#);
    assert_eq!(
        j.get("a").unwrap().arr()[2].at("b").and_then(Value::str),
        Some("c\"A")
    );
}

#[test]
#[should_panic(expected = "duplicate key")]
fn the_toml_parser_refuses_a_duplicate_key() {
    toml("[lints]\nworkspace = true\nworkspace = false\n", "test");
}
