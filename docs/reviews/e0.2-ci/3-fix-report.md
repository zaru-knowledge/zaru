# Fix report 1: E0.2 CI (branch `e0.2-ci`)

By worker-zaru-e02-fix1 (temp), 2026-12-09. Branch cut from `e0.2-ci` at `270100e`. Merged in: red team 2 (`48e46ea`), review 2 (`b9b7016`), then `main` (`edbaadc`, and later `17c437f`; one conflict in the owner-queue intro sentence, both texts kept). Fixes every blocker, should-fix and nit in [2-review.md](2-review.md) and [2-redteam.md](2-redteam.md), and applies owner answers E0.2-1 and E0.2-2 (card HAG-73). Line numbers are at this branch's tip.

Tests: `tools/test_protected_paths.py` 64 tests pass (was 48); `tools/test_spdx_headers.py` and `tools/spdx_headers.py` pass.

## Review 2 (`2-review.md`)

| Finding | Fix | Where |
|---|---|---|
| **B1** `..` after a symlinked folder resolved by text | Targets resolve one part at a time, as the OS does: a symlink part is replaced by its own target before the next part is read. The review's input is now a test | `tools/protected_paths.py:307` (`_resolve`); test `tools/test_protected_paths.py:271`; rule text `.github/protected-paths:63` |
| **B2** base-tip symlinks never scanned | The base tip tree is added to the trees checked, for M5 and M10 | `tools/protected_paths.py:590`; tests `tools/test_protected_paths.py:415` (M5), `:475` (M10); `.github/protected-paths:63`; change record says a grade holds only against its base (`1-change.md:76`) |
| **B3** signed artifacts and ADR-0065 statements put off without asking | Not decided. Owner question **E0.2-3** opened. ADR-0065 cited; the change record says which of its three statements E0.2 makes (dependencies) and which it does not (who reproduces, which key) | `docs/owner-queue.md:335`, intro `:17`; `1-change.md:10`, `:57`; `.github/workflows/supply-chain.yml:14`, `:16-20` |
| **S1** `cargo deny` ran after build scripts | `cargo deny` now runs straight after its install, before fmt, clippy and test. `cargo audit` runs in its own job that builds nothing | `.github/workflows/rust.yml:134`, `:157`; `1-change.md:78` |
| **S2** iOS manual-only presented as HAG-17 | Reworded as an agent choice in all three workflows; moved out of "Choices made alone" into "Agent choices that are not mechanics", with its downside | `.github/workflows/flutter.yml:6`, `rust.yml:5-9`, `supply-chain.yml:4-5`; `1-change.md:67` |
| **S3** card Q1 shorter than the queue entry | Moot: the owner has answered (card is god's, not edited here). The queue entry keeps the full text and now quotes the card word for word | `docs/owner-queue.md:1987` |
| **S4** pointer warning missed READMEs (`include_str!`) | Now rule M10, over every safe path (READMEs included); warnings kept for loose mentions | `tools/protected_paths.py:485`, `:619`; test `tools/test_protected_paths.py:441`; `.github/protected-paths:121` |
| **N1** a name without `.md` was missed | `.md` is added to a run that holds a folder ("read docs/research/x") | `tools/protected_paths.py:444`; test `tools/test_protected_paths.py:437` |
| **N2** rustfmt and clippy configs not in path filter | Added `rustfmt.toml`, `.rustfmt.toml`, `clippy.toml`, `.clippy.toml` at any depth | `.github/workflows/rust.yml:24` |
| **N3** `ee50556` called "main" | Noted; this branch has `main` (`edbaadc`) merged in | merge commit `fb7c68d` |

## Red team 2 (`2-redteam.md`)

| Finding | Fix | Where |
|---|---|---|
| **B1** base-tip symlink | Same as review B2 | as above |
| **S1** `light` label trusted alone | `labeled` added to the gate's events, so a hand-added label is graded again. Merge rule written in the gate and in the change record's threat note: re-run the checker against current `main`, or read the check run at the current head SHA; never the label alone; both labels mean protected | `.github/workflows/review-gate.yml:22`, `:43`; `1-change.md:76` |
| **S2** `[skip ci]` hides every `pull_request` workflow | The gate (not skipped) fails when the head commit holds `[skip ci]`, `[ci skip]`, `[no ci]`, `[skip actions]`, `[actions skip]` or `skip-checks: true`, or cannot be read. The message goes to a file, never into an expression | `.github/workflows/review-gate.yml:126`, `:163`; `1-change.md:77` |
| **N1** change's files checked out in the write-token job | `sparse-checkout: "!/*"`: no file of the change is written (checked locally with git) | `.github/workflows/review-gate.yml:100` |
| **N2** cancelled run can re-add `light` | Covered by the merge rule (both labels mean protected) | `review-gate.yml:22` |
| **N3**, **N4** mutable tools and runner image | Recorded in the threat note; not fixable on hosted runners | `1-change.md:79` |

## Owner answers (card HAG-73, read from `tasks.json` humanQA)

| Entry | Owner's words | Applied | Where |
|---|---|---|---|
| E0.2-1 | "Approve, and also run cargo-audit" | Job `audit` in `rust.yml`: `cargo-audit` `0.23.0` (latest on crates.io, 2026-11-10), `cargo install --locked`, own cache, `cargo audit --deny warnings` (fails on unmaintained, unsound and yanked too, as `deny.toml` does), per workspace, needs `Cargo.lock` | `.github/workflows/rust.yml:49`, `:157`; `docs/owner-queue.md:1987` |
| E0.2-2 | "Add the rule" | Rule M10 in `.github/protected-paths`; checker; 17 tests in `Pointers` | `.github/protected-paths:121`, `:182`; `tools/protected_paths.py:418-619`; `tools/test_protected_paths.py:424`; `docs/owner-queue.md:2012` |

Both moved to "Answered" with the card's question and options quoted.

## M10 as built

- **Pointer file:** an agent instruction file (M8), any file not ending in `.md`, or an executable `.md`. Protected Markdown docs that are not agent files (plan, decisions, reviews) are not pointer files, which keeps the owner's "Nothing points at a note today" true.
- **Not pointer files:** `.github/protected-paths`, `tools/protected_paths.py`, `tools/test_protected_paths.py` (`tools/protected_paths.py:418`). Naming safe paths is their job; without this, the test fixtures would protect `README.md`, `core/README.md` and `host-app-trust.md` for good. **Agent choice:** reviewers should check it.
- **Names it:** resolves from the pointer's folder or the root; `.md` added to a run with a folder; a URL-like suffix when the run resolves to no file; any run whose last two parts match (`research/x.md`); for a research note, a bare file name (names are unique in its one folder); escaped separators (`\/`, `\u002f`, `%2f`, backslash) read as `/`, with the file read both as written and unescaped (union, so unescaping only adds matches). The last three came from the automated security review of this fix (`tools/protected_paths.py:424`, `:478`; tests `tools/test_protected_paths.py:450`, `:454`).
- **Effect on today's tree:** M10 protects the root `README.md` (named by `tools/git-hooks/commit-msg` and `tools/spdx_headers.py`) and no research note.
- **Agent readings, recorded in the queue entry:** "agent file or config" read as M8 or any non-Markdown file (so code counts); READMEs covered (review S4). Both only make more paths protected.

## Open

- **E0.2-3** is open; the branch should not merge before the owner answers it.
- **Chains through Markdown are not followed** (automated security review of this fix). A `CLAUDE.md` that imports a protected doc that names a note still leaves that note light. Checked on today's tree: following such chains (5 hops) makes **every** research note and every README protected, through `CLAUDE.md` → `docs/implementation-plan.md` and the ADRs. That would empty the safe list the owner approved in E0.1-14, so it is a trade-off for the owner, not a fix. Not raised as a queue entry here (the dispatch named only E0.2-3); god to decide whether to ask.
- **Folder and glob references** (`docs/research/`, `docs/research/*.md`) are not followed, for the same reason: `CLAUDE.md` names `docs/research/*.md`.
- **The review gate changes are untested on GitHub** until the first pull request after merge (`pull_request_target` runs `main`'s copy).
- `sdk/flutter/README.md` becomes the pub.dev page with no pointer in the repo; M10 cannot see that. Today it stays light.
