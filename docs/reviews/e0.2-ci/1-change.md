# Change note: E0.2 CI (Rust, Flutter, services, protected-path check)

Not a review. A note from the agent that built the change (worker-zaru-e02-ci, temp), on branch `e0.2-ci` from `main` at `ee50556`, 2026-12-09.

## Constraints this change works under

- **Owner answer HAG-17 (H1-2), "Free for now":** no spend. GitHub Free on a private repo has limited Actions minutes, macOS minutes cost about 10x, and rulesets and enforced reviews need a paid plan. So CI **reports**; agents hold the merge policy. No branch protection, ruleset or required check is assumed or configured.
- **ADR-0078:** web is built and tested, never released or deployed. No build output is uploaded.
- **No keys:** no signing key exists and CI never creates or stores one (H13; stop condition 4). Signed artifacts are not built; whether they may wait is owner question E0.2-3 (open), below.
- **ADR-0065** (owner answer "In scope" on HAG-43): "E0.2 and E10.5 must state who reproduces a build, how dependencies are controlled and which key signs releases." See "Supply chain".
- **D-028:** every tool, version and policy the docs do not name was listed in owner question E0.2-1; the residual from check 6 was owner question E0.2-2. Both were answered on 2026-12-09 (card HAG-73) and are applied by fix 1 (`3-fix-report.md`). E0.2-3 is open.

## What changed

| Path | What it does |
|---|---|
| `.github/workflows/rust.yml` | For every Cargo workspace (found from the tracked `Cargo.toml` files; `core/` today): `cargo deny --locked check` first (straight after its install), then `cargo fmt --check`, `cargo clippy --locked ... -D warnings`, `cargo test --locked`; a separate job runs `cargo audit --deny warnings` (`cargo-audit` `0.23.0`, owner answer E0.2-1). Rust pinned to `1.95.0`. Runs on pull requests that touch Rust paths, every push to `main`, weekly (new advisories) and by hand. Linux. |
| `.github/workflows/flutter.yml` | For every `pubspec.yaml`: `flutter pub get --enforce-lockfile`, `dart format` check, `flutter analyze`, `flutter test`; `flutter build apk --debug` for packages with `android/`, `flutter build web` for packages with `web/` (not released). iOS (`flutter build ios --debug --no-codesign`, macOS) runs only when started by hand with input `ios`. Flutter `3.50.0` cloned from its git repo, commit checked against `ab29120...`. No `pubspec.yaml` exists yet, so today the job finds nothing and stops after the check-out. |
| `.github/workflows/supply-chain.yml` | CycloneDX 1.6 JSON SBOM of the core (`cargo-cyclonedx`), kept 14 days as a run artifact; reproducibility check **stub**: the core built twice from two checkout paths and target folders, every output compared by SHA-256. |
| `.github/workflows/policy.yml` | Every commit in the range and the pull request title through `tools/git-hooks/commit-msg` **as it is on the base branch**; SPDX header check; tests of the three tools; an informational self-grade from the change's own checker. |
| `.github/workflows/review-gate.yml` | The protected-path grade that counts. `pull_request_target`: the workflow, the checker and the safe list all come from the base branch; the change's commits are fetched as git data and never run. Labels the pull request `light` or `protected` and writes the review gates that apply into the run summary. Also grades each push to `main` (summary only). |
| `tools/protected_paths.py` | The checker, M1 to M10 as written in `.github/protected-paths`. |
| `.github/protected-paths` | Fix 1: rule M10 (owner answer E0.2-2); M5 text says the base tip is scanned and targets resolve one part at a time. |
| `tools/test_protected_paths.py` | 64 tests (more with sub-cases), each on a throwaway git repo built with plumbing, against the real `.github/protected-paths`. |
| `tools/spdx_headers.py`, `tools/test_spdx_headers.py` | SPDX check: `AGPL-3.0-only` under `services/`, `Apache-2.0` elsewhere; compares the header with the licence (red team 2, S4). |
| `core/deny.toml` | cargo-deny policy: advisories (vulnerable, unsound, unmaintained, yanked) fail; licences: only `Apache-2.0`; duplicate versions, wildcards, unknown registries and git sources fail. |
| `.gitignore` | `__pycache__/`. |
| `docs/owner-queue.md` | E0.2-1 and E0.2-2 (answered, under Answered); E0.2-3 (open). |

Every `uses:` names one of GitHub's own actions (`actions/checkout` v7.0.1, `actions/cache` v6.1.0, `actions/upload-artifact` v7.0.2) by full commit hash, looked up through the GitHub API on 2026-12-09. No third-party action. Every workflow sets `permissions: contents: read`; only the review gate's job adds `pull-requests: write` and `issues: write` (labels). Every check-out sets `persist-credentials: false`.

## The protected-path checker, rule by rule

Read from `.github/protected-paths`, "MATCHING RULES" and "Notes for E0.2". A path that fails any rule is protected; one protected path makes the change protected.

- **Range (Notes, "commits that land on main").** The paths of every commit in `merge-base(base, head)..head` against each of its parents, plus the net diff. A file added and removed again inside a pull request is still graded (a merge commit lands every commit).
- **M7.** `git diff -z --name-only --no-renames`, split on NUL.
- **M6.** Any byte outside 0x20 to 0x7E protects the path. Paths are shown with every other byte escaped, so a name cannot write workflow commands or Markdown into the logs.
- **M4.** Mode `100644` or absent, in the old and the new tree of every diff the path appears in. Symlinks, executables, submodules and a path that is a folder on one side are protected.
- **M5.** Every symlink in every new tree of the range **and in the base tip** (what `main` gained since the merge-base lands too; review 2 B2) is resolved: relative to its folder, **one part at a time as the OS does**, so a `..` after a symlinked folder climbs out of the folder the link points at (review 2 B1); chains followed; compared without regard to case. Any path equal to or under a target is protected. Fail closed for the whole change when a target is absolute, leaves the repo, loops (64 hops), is the repo root, is empty or not ASCII, **does not exist in the tree**, or runs through a file, and when two entries differ only in case and one is a symlink or they are of different kinds. *Implementation reading:* the file says "cannot be resolved"; a dangling target is read as unresolvable (stricter).
- **M8.** File-name prefixes (a), folder names (b), and prefixes after one leading dot (c), after folding.
- **M3, M1, M2.** Patterns parsed strictly: each must start with `/`, must not end with `/`, no `!`, no `?`, `[`, `]`, `{`, `}` or `\`, no `//`, printable ASCII; `**` only as `**/`. Any violation fails the check. Each pattern becomes an anchored regular expression (`*` is `[^/]*`, `**/` is `(?:[^/]*/)*`) used with `re.fullmatch` on the folded path. Not `git check-ignore`. An empty list protects everything.
- **M9.** For a path matching `/docs/research/*.md` (folded), the file name as committed must fully match `[a-z0-9]+(-[a-z0-9]+)+\.md`.
- **Base list.** Read with `git show <base>:.github/protected-paths`; comments may be any UTF-8, patterns must be ASCII. Missing or unparsable: exit 2, the review gate labels `protected` and fails.
- **Empty change:** protected (nothing to grade).
- **M10** (owner answer E0.2-2, "Add the rule"): a path that passes M1 to M9 (a research note or a README) is protected when a pointer file in any tree checked names it. A pointer file is an agent instruction file (M8) or any file that is not a regular Markdown file (configs, manifests, code such as an `include_str!` doctest, scripts, workflows); the safe list, the checker and its tests are not pointer files, because naming safe paths is their job. "Names it": a path-like run of characters resolves to it from the pointer file's folder or the repo root, also without `.md` when it holds a folder (review 2 N1), or ends with `/` and the path when it resolves to no file (a URL), or ends with the path's last two parts (`research/x.md`: a tool may resolve from its own folder), or, for a research note, is its bare file name; escaped separators (`\/`, `\u002f`, `%2f`, backslash) count as `/` (fail closed; from the automated security review of fix 1). A stem without such a reference gives a warning, as before. On today's tree M10 protects the root `README.md` (named by `tools/git-hooks/commit-msg` and `tools/spdx_headers.py`) and no research note. Tests: `Pointers`.

**Tests** cover every case the file's notes list: mixed-case safe and protected paths; a folder named `README.md` holding `Cargo.toml`; a symlink at a safe path; a protected symlink whose target is a safe file; an executable `.md`; a submodule; non-ASCII paths (`café`, Cyrillic `Е`, zero-width space); a rename from `core/` into `docs/research/`; `docs/research/sub/a-b.md`; `apps/regression/lib/main.dart` and `apps/regression/test/a_test.dart`; `README.md` + newline and `docs/research/a<newline>b.md`; symlinks with `..`, a chain, an absolute target and a loop; all fifteen M8 names; the seven M9 names plus doubled, leading and trailing hyphens and `.MD`; the two safe notes. Also: a pull request that adds its own path to the safe list (still protected), an empty list, a missing list, eight unparsable lists, a link added inside the change, a link only in an intermediate commit, a base that moved on, and the exit codes.

**Review gates printed:** light: CI, regression app (D-025), one independent agent review. Protected: those plus the red-team check (E13) and a second independent review. Always added: the ★ rule (3 red-team agents and consultant sign-off), because a ★ task cannot be told from paths.

## Supply chain

- **SBOM:** Rust core only. Flutter packages do not exist yet; their SBOM tool is part of E0.2-1's follow-up when they do.
- **Reproducibility:** a stub. It shows the core build does not depend on its checkout path or on leftovers (checked locally too: two builds, same SHA-256 of `libzaru.rlib`, once the macOS `/tmp` symlink is resolved). Independent builders, published hashes and the release log are planned in E10.5.
- **Signed artifacts: not built.** No key exists, none is created, and nothing is released. When signing comes, the key comes from the H13 ceremony, never from CI secrets made by an agent.
- **ADR-0065's three statements, as E0.2 stands:** *how dependencies are controlled*: stated (`core/deny.toml`, `cargo deny` and `cargo audit` on every Rust change and weekly, `--locked` everywhere, `pubspec.lock` enforced). *Who reproduces a build*: not stated (the stub runs on one GitHub runner). *Which key signs releases*: not stated (no key before H13). Leaving the last two and signed artifacts to E10.5 / E12.x is **not decided**: owner question E0.2-3 asks it (review 2, B3).

## Choices made alone (implementation mechanics, reversible)

- Python 3 standard library for the checkers, so no new dependency (runners and macOS ship it).
- One job per workflow where possible: GitHub bills each job rounded up to the minute.
- Path filters on `rust`, `flutter` and `supply-chain` for pull requests; every push to `main` runs them all.
- `pull_request_target` for the grade and `pull_request` for everything that runs the change's code (read-only token, no secrets).
Tools, versions and the three policies (licence allow-list, `pubspec.lock` and `dart format`, the meaning of "source file") are **not** mechanics: they were owner question E0.2-1.

**Agent choices that are not mechanics** (review 2, S2): iOS builds only by hand (no macOS minutes unless someone asks) and Linux runners for everything else. Owner answer HAG-17 ("Free for now") chose free plans, not runners. E0.2-1 stated the runner split as a fact ("Linux except a manual iPhone build") and the owner approved E0.2-1, but it was never asked on its own. Downside: an iOS break goes unseen until someone runs the iOS build by hand.

## Threat note

- *A pull request grades itself light* by editing the checker, the safe list or the workflow: the review gate runs all three from the base branch (`pull_request_target`), and any change under `.github/` or `tools/` is protected by M8(b) or by not being on the list.
- *A pull request runs code with the write token*: the review gate never builds, runs or sources anything from the change; its check-out of the change writes no file (`sparse-checkout: "!/*"`, red team 2 N1) and is credential-free. Workflows that run the change's code (`rust`, `flutter`, `policy`, `supply-chain`) have a read-only token and no secrets.
- *Script injection* through a title, commit message or file name: untrusted text reaches the shell only through environment variables or files; Python prints paths escaped.
- *A moved tag* on an action or on Flutter: actions are pinned by commit hash; the Flutter clone is checked against its commit.
- *The checker's own gaps*: it cannot see that a task is ★, and it trusts git's object store. The labels are information; on the free plan nothing stops a merge, so the merge policy still rests on agents (HAG-17).
- *A stale or forged `light` label* (red team 2, S1): the gate re-grades on `labeled`, but a label can still be stale between a push and the next run or after `main` moves, and anyone with triage access can add one. **Merge rule:** the merging agent re-runs `python3 tools/protected_paths.py --base <current main> --head <pull request head>` from `main`, or reads the review-gate check run whose head SHA equals the pull request's head now. Never the label alone; a pull request with both labels is protected. A `light` grade holds only against the base it was graded on.
- *`[skip ci]` hides every `pull_request` workflow* (red team 2, S2): the review gate (`pull_request_target`, not skipped) fails when the head commit holds a skip instruction. A missing run counts as a failure.
- *A hostile dependency's build script replaces `cargo-deny`* (review 2, S1): `cargo deny` now runs before any build; `cargo audit` runs in its own job that builds nothing.
- *Mutable tools and runners* (red team 2, N3, N4): `rustup`, `cargo install` and Flutter's engine downloads rest on TLS and registry checksums, not signatures; the cached Flutter SDK is checked by commit only; the `ubuntu-24.04` image and its `gh`, `git` and `python3` are mutable and run in the write-token job. Caches are written only by runs on `main`. Recorded, not fixed: unavoidable on hosted runners.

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

- **E0.2-1** and **E0.2-2**: answered 2026-12-09 and applied in fix 1. **E0.2-3** (signed artifacts and ADR-0065's statements): open; the branch should not merge before it.
- **Required checks are not enforced** on the free plan (HAG-17). The plan's deliverable says "merge policy enforced by checks"; here the checks grade and report, and agents enforce. Raise again before a second person joins or the repo goes public.
- **E0.6-26 (d)** (the protected-path list in `CLAUDE.md` against the plan) is still formally open in the owner queue. The checker treats `CLAUDE.md` and `docs/decisions.md` as protected under either reading (protected by default), so the answer does not change E0.2's behaviour.
- **H1-2 in `docs/owner-queue.md`** still shows no answer; the answer "Free for now" is on card HAG-17 and is to be recorded by its own fix pass.
- **The review gate cannot run on this pull request**: `pull_request_target` uses the workflow on `main`, where it does not exist yet. `policy.yml` prints the change's self-grade instead, and the grade is recorded above. Fix 1's gate changes (`labeled`, skip check, empty check-out) are therefore untested on GitHub until the first pull request after merge.
- The SPDX rule's "source file" list will need the generated Flutter files (platform folders) decided when E1.7a adds them.
- Protected change (`.github/`, `tools/`, `core/deny.toml`, `docs/owner-queue.md`): needs the second review and the red-team check before merge.
