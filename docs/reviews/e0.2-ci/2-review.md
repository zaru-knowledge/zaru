# Second review: E0.2 CI (branch `e0.2-ci` at `270100e`)

Independent second review by worker-zaru-e02-review (temp), 2026-12-09. Diff read: `ee50556..270100e` (the merge-base with `main`; `main` is now at `edbaadc`, and the branch still merges with it cleanly, checked with `git merge-tree`; `.github/protected-paths` is the same on both). Owner words are taken only from the hive cards (HAG-17, HAG-43, HAG-73) and the ADRs that record them. Nothing on GitHub was opened or changed.

## Verdict: FAIL

Three blockers: two inputs on which the checker grades `light` although rule M5 says the path is protected (fail open), and a plan deliverable plus an ADR requirement put off without asking the owner.

## What was checked

- Read every file in the diff, `.github/protected-paths`, plan row E0.2, ADR-0065, cards HAG-17, HAG-43 and HAG-73, and the reviews in `docs/reviews/e0.1-protect-by-default/`.
- Ran `tools/test_protected_paths.py` (48 tests, all pass, about 61 s), `tools/test_spdx_headers.py` (10 tests, all pass) and `tools/spdx_headers.py` on the branch (passes).
- Added 7 cases of my own (script not committed; each builds a repo with the change's own `Repo` test helper and calls `pp.check`):
  - every name from `6-check.md` line 13 (`QWEN.md`, `qwen.md`, `CLAUDE.local.md`, `AGENTS.override.md`, `AGENT.md`, `agent.md`, `airules.md`, `CONVENTIONS.md`, `conventions.md`, `guidelines.md`, `best_practices.md`, `copilot-instructions.md`, `x.instructions.md`, `.goosehints`, `.rules`, `a-b.MD`, `a--b.md`, `-a-b.md`, `a-b-.md`, `a-b.md` + newline) under `docs/research/`: all **protected**, as required;
  - the four names `6-check.md` says still pass (`ai-rules.md`, `project-rules.md`, `agent-notes.md`, `llms-full.md`): light, as that check states;
  - `README.md/Cargo.toml` (from `2-redteam.md`): protected; `docs/research/.md` and `docs/research/a-b.md/x`: protected; `Docs/Research/a-b.md` and `Readme.MD`: light, which is what M3 intends;
  - a symlink to the `docs` folder: protected;
  - the cases behind B1, B2, S4 and N1 below.
- Confirmed B1 on a real file system: macOS resolved the link to the research note, not to the decoy the checker reports.

## Rule by rule: `tools/protected_paths.py` against M1 to M9

| Rule | Faithful? | Where |
|---|---|---|
| M1 whole path, file only | Yes. `re.fullmatch` on the whole folded path; a folder named like a safe file stays protected | `:200` |
| M2 syntax | Yes, and stricter: a trailing `**`, `?`, `[`, `{`, `\` and `//` are refused | `:101-152` |
| M3 case folding | Yes, path and pattern both folded; M9 reads the name as committed | `:150`, `:195`, `:204` |
| M4 regular files only | Yes, old and new tree of every diff the path is in; a folder on one side is protected | `:485-491` |
| M5 symlink targets | **No: see B1 and B2** | `:303-388`, `:476` |
| M6 printable ASCII | Yes | `:159`, `:192` |
| M7 renames off, NUL-split | Yes | `:256-259` |
| M8 agent instruction files | Yes: (a), (b), (c), all 13 prefixes and 7 folders | `:51-56`, `:174-184` |
| M9 research note names | Yes: the name as committed, fullmatch | `:60`, `:203-209` |
| Notes: commits that land on main, list read from the base, fail closed | Yes: every commit against each parent plus the net diff; list from `--base`; empty, missing or unparsable list fails closed | `:442-512` |

## Blockers

### B1. M5: a `..` after a symlinked folder is resolved by text, not as the OS resolves it (fail open)

- **Where:** `tools/protected_paths.py:344` normalises the whole target (`_normalise`) before it follows any symlink; `:372-381` then follows links only in a path that has no `..` left.
- **Input:** `dl -> docs/research/z` (a folder), a decoy `host-app-trust.md` at the root, and `core/build.rs -> ../dl/../host-app-trust.md`, all already on `main`. A later pull request edits only `docs/research/host-app-trust.md`.
- **Result:** the checker computes the target as the root `host-app-trust.md` and grades the edit **light**, with no poison. The OS resolves `dl/..` through the link to `docs/research`, so `core/build.rs` reads the research note: checked on macOS, `cat core/build.rs` printed the note and `os.path.realpath` gave `docs/research/host-app-trust.md`. That is exactly what M5 exists to stop ("otherwise a protected file that is a symlink hands every edit to its safe target").
- **Smallest fix:** resolve one part at a time. Walk the target's parts in order, and before applying a `..`, resolve the folder you are in if it is a symlink (or poison when a `..` follows a part that is a symlink). Add this input as a test.

### B2. M5: symlinks on the base tip are never scanned (fail open)

- **Where:** `tools/protected_paths.py:463-477` scans only the trees of the range `merge-base..head`. The tree that lands on `main` also holds what `main` gained since the merge-base.
- **Input:** a pull request branches from `B` and edits `docs/research/host-app-trust.md`. Meanwhile `main` merges `core/l -> ../docs/research/host-app-trust.md` (heavily reviewed). The pull request is then graded with `--base main`.
- **Result:** **light**. After the merge, a symlink on `main` points at the edited note. The existing test `test_base_moved_on` (`tools/test_protected_paths.py:397`) covers only a non-link change on `main`. Also, `review-gate.yml:28` does not re-grade when `main` moves, so an old `light` label stays.
- **Smallest fix:** add `git.tree_of(base_c)` to the trees given to `symlink_targets` (`:476`), plus a test. Say in the change note that a `light` label is valid only against the base it was graded on.

### B3. Signed artifacts and the ADR-0065 statements are put off without an owner question

- **Where:** plan row E0.2 (`docs/implementation-plan.md:76`) lists "signed artifacts" and "reproducibility check". ADR-0065, recording the owner's "In scope" on HAG-43, says: "They must state who reproduces a build, how dependencies are controlled and which key signs releases", with "they" meaning E0.2 and E10.5. The change defers signing to "E10.5, E12.x" and independent reproduction to E10.5 (`.github/workflows/supply-chain.yml:9-16`; `docs/reviews/e0.2-ci/1-change.md`, "Supply chain"). It never cites ADR-0065, and neither E0.2-1 nor E0.2-2 nor card HAG-73 asks about either deferral.
- **Why it blocks:** the CLAUDE.md stop conditions say never to work around a blocker by "narrowing a deliverable", and D-028 says to ask about scope. Missing keys (H13) is a good reason, but the owner has to decide the deferral, not an agent.
- **Smallest fix:** add owner question E0.2-3 to `docs/owner-queue.md` and to the card. Options: put signed artifacts and the "who reproduces / which key" statements off to E10.5, or say what E0.2 must state now. Cite ADR-0065 in `1-change.md` and say which of its three statements E0.2 makes today (dependencies: `core/deny.toml`) and which it leaves to E10.5.

## Should-fix

- **S1. `cargo deny` runs after code from the change and its dependencies.** `.github/workflows/rust.yml:125-139`: `clippy` and `test` run build scripts (the crate's and any dependency's) before `cargo deny`, under the same user, and `~/.cargo-tools/bin/cargo-deny` can be written by them. A hostile dependency, which ADR-0065 puts in scope, could replace the checker before it runs. This is reasoning only, not reproduced on GitHub. *Fix:* move the `cargo deny` step to straight after its install, before `fmt`, `clippy` and `test`.
- **S2. An agent choice is described as following from the owner's answer.** `.github/workflows/flutter.yml:5-7` says iOS is manual only because "the owner chose 'Free for now' (HAG-17)". Lines like it are `rust.yml:5` and `supply-chain.yml:4`. HAG-17 chose free plans, not which runners run, and `1-change.md` itself lists manual-only iOS under "Choices made alone". It changes plan scope (Flutter iOS) and how much of D-025 is covered, so it is not mechanics either. In E0.2-1 and on card Q1 it appears only as a fact ("Linux except a manual iPhone build"). *Fix:* reword those comments to "agent choice, asked in E0.2-1". Move it out of "Choices made alone", and make it a named item in E0.2-1 and card Q1, with its downside: an iOS break goes unseen until someone runs the build by hand.
- **S3. Card Q1 shows less than queue entry E0.2-1.** Card HAG-73 Q1 leaves out four things: that only `Apache-2.0` passes today, so the first dependency fails CI; the bans on duplicate versions and git sources; the tool versions (`cargo-deny 0.22.3`, `cargo-cyclonedx 0.5.10`); and what counts as a "source file". "Approve as on the branch" would approve all of them. *Fix:* one more sentence on the card naming them, or a pointer to the queue entry.
- **S4. The pointer warning and E0.2-2 cover research notes but not READMEs.** Red team 2, N1 (`docs/reviews/e0.1-protect-by-default/2-redteam.md:57`) asked E0.2 for this: "a safe file that a protected file includes is protected, as in M5" (`include_str!` doctests, `readme =`, the pub.dev page). In my test, `core/zaru/src/lib.rs` with `#![doc = include_str!("../../README.md")]` plus an edit to `core/README.md` grades light **with no warning**. *Fix:* run `pointer_warnings` over every safe path (`tools/protected_paths.py:503` limits it to M9 paths), and widen E0.2-2 and card Q2 to "a safe file (research note or README)".

## Nits

- **N1.** The warning matches only the note's file name with `.md`. In my test, a `core/CLAUDE.md` saying `read docs/research/host-app-trust` (no `.md`) got no warning, so card Q2's "CI already warns about this" overstates a little.
- **N2.** The `rust.yml` path filters (`:14-24`) leave out a root `rustfmt.toml` or `.rustfmt.toml`. rustfmt searches parent folders, so such a file changes `cargo fmt` in `core/`. I did not check whether clippy does the same for `clippy.toml`. Every push to `main` still runs everything.
- **N3.** The dispatch called `ee50556` "main". It is the merge-base; `main` has moved to `edbaadc` (research notes and reviews only, and the merge is clean).

## The questions asked

- **Plan row E0.2 within HAG-17.** Met:
  - Rust: fmt, clippy, test and deny, for every workspace, which picks up `services/` once it holds Rust.
  - Flutter: Android and Web on Linux.
  - SBOM: core only.
  - "Required checks": reporting only, which matches the option the owner chose ("CI (E0.2) is built to report, and agents hold the merge policy").

  Not met without an owner answer: signed artifacts, the reproducibility check beyond a stub, and the ADR-0065 statements (B3); iOS on every pull request (S2). I did not check the green CI run on GitHub (out of bounds); the green status comes from `1-change.md` only.
- **Faithful to M1-M9.** Yes for every rule except M5: B1, and B2 under the Notes' "the new tree".
- **E0.2-1/-2 honest and matching the card.** Mostly. The card is a shorter version of the queue entries; S3 lists what it leaves out. Neither entry is presented as answered. Missing: the B3 question and the README half of E0.2-2 (S4).
- **Agent choice as owner policy.** Two places:
  - the HAG-17 attributions in S2;
  - the B3 deferrals, which are written as settled scope but rest on no owner answer.

  `core/deny.toml` and `tools/spdx_headers.py:10` correctly mark their choices as agent readings sent to the owner.
