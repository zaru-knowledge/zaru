# Change note: E0.2 CI (Rust, Flutter, services, protected-path check)

Not a review. A note from the agent that built the change (worker-zaru-e02-ci, temp), on branch `e0.2-ci` from `main` at `ee50556`, 2026-12-09.

## Constraints this change works under

- **Owner answer HAG-17 (H1-2), "Free for now":** no spend. GitHub Free on a private repo has limited Actions minutes, macOS minutes cost about 10x, and rulesets and enforced reviews need a paid plan. So CI **reports**; agents hold the merge policy. No branch protection, ruleset or required check is assumed or configured.
- **ADR-0078:** web is built and tested, never released or deployed. No build output is uploaded.
- **No keys:** no signing key exists and CI never creates or stores one (H13; stop condition 4). Signed artifacts are deferred, below.
- **D-028:** every tool, version and policy the docs do not name is listed in owner question E0.2-1; the residual from check 6 is owner question E0.2-2. Neither is assumed answered.

## What changed

| Path | What it does |
|---|---|
| `.github/workflows/rust.yml` | For every Cargo workspace (found from the tracked `Cargo.toml` files; `core/` today): `cargo fmt --check`, `cargo clippy --locked ... -D warnings`, `cargo test --locked`, `cargo deny --locked check`. Rust pinned to `1.95.0`. Runs on pull requests that touch Rust paths, every push to `main`, weekly (new advisories) and by hand. Linux. |
| `.github/workflows/flutter.yml` | For every `pubspec.yaml`: `flutter pub get --enforce-lockfile`, `dart format` check, `flutter analyze`, `flutter test`; `flutter build apk --debug` for packages with `android/`, `flutter build web` for packages with `web/` (not released). iOS (`flutter build ios --debug --no-codesign`, macOS) runs only when started by hand with input `ios`. Flutter `3.50.0` cloned from its git repo, commit checked against `ab29120...`. No `pubspec.yaml` exists yet, so today the job finds nothing and stops after the check-out. |
| `.github/workflows/supply-chain.yml` | CycloneDX 1.6 JSON SBOM of the core (`cargo-cyclonedx`), kept 14 days as a run artifact; reproducibility check **stub**: the core built twice from two checkout paths and target folders, every output compared by SHA-256. |
| `.github/workflows/policy.yml` | Every commit in the range and the pull request title through `tools/git-hooks/commit-msg` **as it is on the base branch**; SPDX header check; tests of the three tools; an informational self-grade from the change's own checker. |
| `.github/workflows/review-gate.yml` | The protected-path grade that counts. `pull_request_target`: the workflow, the checker and the safe list all come from the base branch; the change's commits are fetched as git data and never run. Labels the pull request `light` or `protected` and writes the review gates that apply into the run summary. Also grades each push to `main` (summary only). |
| `tools/protected_paths.py` | The checker, M1 to M9 as written in `.github/protected-paths`. |
| `tools/test_protected_paths.py` | 48 tests (more with sub-cases), each on a throwaway git repo built with plumbing, against the real `.github/protected-paths`. |
| `tools/spdx_headers.py`, `tools/test_spdx_headers.py` | SPDX check: `AGPL-3.0-only` under `services/`, `Apache-2.0` elsewhere; compares the header with the licence (red team 2, S4). |
| `core/deny.toml` | cargo-deny policy: advisories (vulnerable, unsound, unmaintained, yanked) fail; licences: only `Apache-2.0`; duplicate versions, wildcards, unknown registries and git sources fail. |
| `.gitignore` | `__pycache__/`. |
| `docs/owner-queue.md` | Open entries E0.2-1 and E0.2-2; one sentence in the Open intro. |

Every `uses:` names one of GitHub's own actions (`actions/checkout` v7.0.1, `actions/cache` v6.1.0, `actions/upload-artifact` v7.0.2) by full commit hash, looked up through the GitHub API on 2026-12-09. No third-party action. Every workflow sets `permissions: contents: read`; only the review gate's job adds `pull-requests: write` and `issues: write` (labels). Every check-out sets `persist-credentials: false`.

## The protected-path checker, rule by rule

Read from `.github/protected-paths`, "MATCHING RULES" and "Notes for E0.2". A path that fails any rule is protected; one protected path makes the change protected.

- **Range (Notes, "commits that land on main").** The paths of every commit in `merge-base(base, head)..head` against each of its parents, plus the net diff. A file added and removed again inside a pull request is still graded (a merge commit lands every commit).
- **M7.** `git diff -z --name-only --no-renames`, split on NUL.
- **M6.** Any byte outside 0x20 to 0x7E protects the path. Paths are shown with every other byte escaped, so a name cannot write workflow commands or Markdown into the logs.
- **M4.** Mode `100644` or absent, in the old and the new tree of every diff the path appears in. Symlinks, executables, submodules and a path that is a folder on one side are protected.
- **M5.** Every symlink in every new tree of the range is resolved: relative to its folder, `.` and `..` normalised, chains followed (also through a symlinked folder), compared without regard to case. Any path equal to or under a target is protected. Fail closed for the whole change when a target is absolute, leaves the repo, loops (64 hops), is the repo root, is empty or not ASCII, **does not exist in the tree**, or runs through a file, and when two entries differ only in case and one is a symlink or they are of different kinds. *Implementation reading:* the file says "cannot be resolved"; a dangling target is read as unresolvable (stricter).
- **M8.** File-name prefixes (a), folder names (b), and prefixes after one leading dot (c), after folding.
- **M3, M1, M2.** Patterns parsed strictly: each must start with `/`, must not end with `/`, no `!`, no `?`, `[`, `]`, `{`, `}` or `\`, no `//`, printable ASCII; `**` only as `**/`. Any violation fails the check. Each pattern becomes an anchored regular expression (`*` is `[^/]*`, `**/` is `(?:[^/]*/)*`) used with `re.fullmatch` on the folded path. Not `git check-ignore`. An empty list protects everything.
- **M9.** For a path matching `/docs/research/*.md` (folded), the file name as committed must fully match `[a-z0-9]+(-[a-z0-9]+)+\.md`.
- **Base list.** Read with `git show <base>:.github/protected-paths`; comments may be any UTF-8, patterns must be ASCII. Missing or unparsable: exit 2, the review gate labels `protected` and fails.
- **Empty change:** protected (nothing to grade).
- **Residual from check 6** (a protected file pointing a tool at a hyphenated research note): reported as a **warning** in the summary when a safe research note is named by an agent instruction file (M8) or a non-Markdown file. The grade does not change, because M1 to M9 do not make it a rule; owner question E0.2-2 asks whether to add one. Tests: `Residual` in `tools/test_protected_paths.py`.

**Tests** cover every case the file's notes list: mixed-case safe and protected paths; a folder named `README.md` holding `Cargo.toml`; a symlink at a safe path; a protected symlink whose target is a safe file; an executable `.md`; a submodule; non-ASCII paths (`café`, Cyrillic `Е`, zero-width space); a rename from `core/` into `docs/research/`; `docs/research/sub/a-b.md`; `apps/regression/lib/main.dart` and `apps/regression/test/a_test.dart`; `README.md` + newline and `docs/research/a<newline>b.md`; symlinks with `..`, a chain, an absolute target and a loop; all fifteen M8 names; the seven M9 names plus doubled, leading and trailing hyphens and `.MD`; the two safe notes. Also: a pull request that adds its own path to the safe list (still protected), an empty list, a missing list, eight unparsable lists, a link added inside the change, a link only in an intermediate commit, a base that moved on, and the exit codes.

**Review gates printed:** light: CI, regression app (D-025), one independent agent review. Protected: those plus the red-team check (E13) and a second independent review. Always added: the ★ rule (3 red-team agents and consultant sign-off), because a ★ task cannot be told from paths.

## Supply chain

- **SBOM:** Rust core only. Flutter packages do not exist yet; their SBOM tool is part of E0.2-1's follow-up when they do.
- **Reproducibility:** a stub. It shows the core build does not depend on its checkout path or on leftovers (checked locally too: two builds, same SHA-256 of `libzaru.rlib`, once the macOS `/tmp` symlink is resolved). Independent builders, published hashes and the release log are E10.5.
- **Signed artifacts: deferred** to the release tasks (E10.5, E12.x). No key exists, none is created, and nothing is released. When a release task adds signing, the key comes from the H13 ceremony, never from CI secrets made by an agent.

## Choices made alone (implementation mechanics, reversible)

- Python 3 standard library for the checkers, so no new dependency (runners and macOS ship it).
- One job per workflow where possible: GitHub bills each job rounded up to the minute.
- Path filters on `rust`, `flutter` and `supply-chain` for pull requests; every push to `main` runs them all.
- `pull_request_target` for the grade and `pull_request` for everything that runs the change's code (read-only token, no secrets).
- iOS is manual only, not nightly, to keep macOS minutes at zero unless someone asks.

Tools, versions and the three policies (licence allow-list, `pubspec.lock` and `dart format`, the meaning of "source file") are **not** mechanics: they are in owner question E0.2-1.

## Threat note

- *A pull request grades itself light* by editing the checker, the safe list or the workflow: the review gate runs all three from the base branch (`pull_request_target`), and any change under `.github/` or `tools/` is protected by M8(b) or by not being on the list.
- *A pull request runs code with the write token*: the review gate never builds, runs or sources anything from the change; its check-out of the change is sparse (one file) and credential-free. Workflows that run the change's code (`rust`, `flutter`, `policy`, `supply-chain`) have a read-only token and no secrets.
- *Script injection* through a title, commit message or file name: untrusted text reaches the shell only through environment variables or files; Python prints paths escaped.
- *A moved tag* on an action or on Flutter: actions are pinned by commit hash; the Flutter clone is checked against its commit.
- *The checker's own gaps*: it cannot see that a task is ★, and it trusts git's object store. The labels are information; on the free plan nothing stops a merge, so the merge policy still rests on agents (HAG-17).

## CI on GitHub

Draft pull request [#1](https://github.com/zaru-knowledge/zaru/pull/1). First run, on commit `f0590ab` (event `pull_request`), 2026-12-09:

| Workflow | Job | Result | Time | Runner |
|---|---|---|---|---|
| rust | find workspaces | pass | 4 s | ubuntu-24.04 |
| rust | rust (core): fmt, clippy, test, cargo-deny | pass | 149 s (cold caches, cargo-deny built from source) | ubuntu-24.04 |
| supply-chain | SBOM and reproducibility (core) | pass | 179 s (cold, cargo-cyclonedx built from source) | ubuntu-24.04 |
| policy | commits, PR title, SPDX, tool tests, self-grade | pass | 13 s | ubuntu-24.04 |
| flutter | analyze, test, Android, Web | pass: no Flutter package yet, stopped after the check-out | 6 s | ubuntu-24.04 |
| flutter | iOS build | skipped (manual only) | 0 | macos-15 |
| review-gate | grade and label | did not run: `pull_request_target` uses `main`'s workflows | 0 | - |

Billed minutes (each job rounded up to the minute): about 9 Linux minutes, no macOS minutes. Later runs should be shorter: the tool caches skip the two `cargo install` builds.

The self-grade (policy job, informational) and the local run of `tools/protected_paths.py --base ee50556 --head HEAD` both say **protected**: every path is off the safe list, and the five workflows also fail M8(b).

After the first run, an automated security review flagged that a `light` label could survive a re-grade that is cancelled or fails part way (fail-open drift). Fixed in the second commit: the review gate removes any `light` label before grading, labels with `always()`, gives `light` only for a successful grade of exactly `light`, and fails the run on any grade step that did not finish cleanly.

## Still open

- **E0.2-1** (tools, versions, dependency policy) and **E0.2-2** (rule M10): owner questions. The branch should not merge before E0.2-1.
- **Required checks are not enforced** on the free plan (HAG-17). The plan's deliverable says "merge policy enforced by checks"; here the checks grade and report, and agents enforce. Raise again before a second person joins or the repo goes public.
- **E0.6-26 (d)** (the protected-path list in `CLAUDE.md` against the plan) is still formally open in the owner queue. The checker treats `CLAUDE.md` and `docs/decisions.md` as protected under either reading (protected by default), so the answer does not change E0.2's behaviour.
- **H1-2 in `docs/owner-queue.md`** still shows no answer; the answer "Free for now" is on card HAG-17 and is to be recorded by its own fix pass.
- **The review gate cannot run on this pull request**: `pull_request_target` uses the workflow on `main`, where it does not exist yet. `policy.yml` prints the change's self-grade instead, and the grade is recorded below.
- The SPDX rule's "source file" list will need the generated Flutter files (platform folders) decided when E1.7a adds them.
- Protected change (`.github/`, `tools/`, `core/deny.toml`, `docs/owner-queue.md`): needs the second review and the red-team check before merge.
