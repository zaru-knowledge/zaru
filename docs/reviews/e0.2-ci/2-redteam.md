# Red team: E0.2 CI (branch `e0.2-ci`, tip `270100e`)

Independent attack on the CI change and the protected-path checker, by worker-zaru-e02-redteam (temp), 2026-12-09. Written without the implementer's notes beyond the change record `1-change.md`. Nothing on GitHub was touched; every finding below was found by reading the code or reproduced locally.

**Verdict: FAIL.** One reproducible break: a pull request is graded `light` while the tree that lands on `main` has a protected symlink pointing at the file it edits (rule M5). Fix is small (one line plus a test).

## Blocker

### B1. M5 ignores symlinks that are on the base tip but not in the change's trees

`tools/protected_paths.py:476`: symlinks are resolved only in the "new" trees of the range (the head tree and each commit's tree). When `main` moved on after the branch was cut, a symlink added on `main` since the merge-base is in none of them. The tree that lands (base tip plus the change) has it.

Reproduction (scratch repo, real `.github/protected-paths`):

1. `main`: `docs/research/note-one.md`, `core/lib.rs`.
2. Branch `pr` from there: edit `docs/research/note-one.md`.
3. On `main` (after heavy review): add `core/config.md -> ../docs/research/note-one.md` (symlink).
4. `protected_paths.py --base main --head pr` prints **`grade: light`**, `docs/research/note-one.md` safe.
5. `git merge pr` on `main`: the result holds `120000 core/config.md` pointing at the edited note. A protected file's content was changed through a light review, which is what M5 exists to stop.
6. Control: the same edit on a branch cut after step 3 grades `protected` ("M5: a symlink points at 'docs/research/note-one.md'").

Smallest fix: also resolve the base tip's symlinks, e.g.
`for tree in sorted({new for _, new in pairs} | {git.tree_of(base_c)}):` at line 476, plus a regression test in `tools/test_protected_paths.py` ("link added on the base after the branch point"). The same reasoning applies to the poison checks (case clashes) in that tree.

Residual after the fix: a grade can still go stale when `main` moves after the run, because `pull_request_target` does not fire on pushes to the base. See S1 (merge-time re-check).

## Should fix

### S1. The `light` label is not a trustworthy signal on its own

`.github/workflows/review-gate.yml:26-28, 110-129`. What I checked: the gate removes `light` before grading, labels with `always()`, and gives `light` only for a clean `light` grade. That holds for one run. The label still says `light` while it is false in these cases:

- **Between a push and the next run starting.** A force-push or new commit leaves the old `light` on the pull request until the queued run reaches its first step (queue time can be minutes).
- **When `main` moves** after grading (B1 residual): no event re-grades.
- **Set by hand or by another workflow.** Anyone with triage or write access can add `light`; the event type `labeled` is not in `types`, so nothing re-grades. A `pull_request_target` workflow on any other base branch runs that branch's file with a write token and can add the label too (an agent with push access can do this by opening a pull request into its own branch, then retargeting; main's `edited` run removes `light`, but a still-running job from the other branch can re-add it later).

Smallest fix, two parts:
1. Add `labeled` to `types` at line 28 (events made with `GITHUB_TOKEN` do not start workflows, so no loop), so a hand-added `light` is graded again.
2. Merge rule, written where agents read it (change record threat note; the protected docs need their own review): the merging agent re-runs `tools/protected_paths.py --base <current main> --head <pull request head>` from `main`, or reads the review-gate check run whose head SHA equals the pull request's head right now. Never the label alone. The summary already prints the head SHA prefix, so the check run can be matched.

### S2. `[skip ci]` makes every `pull_request` workflow silently absent

GitHub docs (skip-workflow-runs): skip strings in the HEAD commit of a pull request skip `push` and `pull_request` runs, and "won't stop a workflow that's triggered `on: pull_request_target`". So a head commit `docs: x [skip ci]` skips `policy` (commit-message hook, SPDX, tool tests), `rust`, `flutter` and `supply-chain`; their checks stay Pending, never red. On the free plan nothing requires them, so "CI green" can mean "CI never ran". The review gate still runs.

Smallest fix: in the review gate's grade step (trusted code), fail the run when the head commit message contains any of `[skip ci]`, `[ci skip]`, `[no ci]`, `[skip actions]`, `[actions skip]`, `skip-checks: true` (read with `git -C change log -1 --format=%B "$HEAD"` into a file, never into an expression). Or state in the merge rule that a missing run counts as a failure.

## Nits

- **N1.** `review-gate.yml:76-84`: the sparse check-out writes the change's `.github/protected-paths` into the workspace of the write-token job, but nothing reads it (the checker reads the list from the base with `git show`). A pull request can make that path a symlink. Harmless today; checking out nothing from the change (fetch only) removes the question.
- **N2.** `review-gate.yml:125-128`: a cancelled older run can still add `light` after the newer run's check at line 126. Window is tiny and the newer run labels `protected` too; both labels on one pull request should be read as `protected` (S1 rule covers it).
- **N3.** Tool downloads rest on TLS and registry checksums, not signatures: `rustup toolchain install 1.95.0` (rust.yml:97, supply-chain.yml:64), `cargo install --locked cargo-deny@0.22.3` / `cargo-cyclonedx` (rust.yml:123, supply-chain.yml:76), Flutter's engine artifacts. A cached Flutter SDK is checked only by `rev-parse HEAD` (flutter.yml:101), not its working tree or `bin/cache`. Caches are written only by runs on `main` for `main`, so this needs `main` compromised first. Tool choice is already owner question E0.2-1; flagging so it is in scope there.
- **N4.** Runner image `ubuntu-24.04` and its `gh`, `git`, `python3` are mutable and run in the write-token job. Unavoidable on hosted runners; record it.

## Attacks tried that held

| Attack | Result |
|---|---|
| Pull request edits the checker, safe list or gate to grade itself | Held: all three come from the base SHA (`pull_request_target`); `.github/` and `tools/` are protected by default and M8(b). |
| Pull request code runs with the write token or secrets | Held: the gate never builds, runs or sources the change; `persist-credentials: false`; `GH_TOKEN` only in the two label steps; no `secrets.*` anywhere. Code-running workflows use `pull_request` with `contents: read`. Python runs from `trusted/tools`, so the change cannot plant a module on `sys.path`. |
| Script injection via title, branch name, commit message, path | Held: no `${{ }}` with untrusted text inside any `run:` block in the five workflows (grepped); title goes through `env`; matrix dirs only reach `working-directory`, cache `path` and `env`; checker escapes paths in text and Markdown. |
| Renames, case variants, executable, symlink in the change, submodule, non-ASCII, newline in a name | Held: M7 `--no-renames`, M3 fold, M4, M5, M6; covered by the 48 tests, which pass locally (`tools/test_protected_paths.py`, 61 s). |
| Merge commits, evil merge, file added then removed | Held: every commit against every parent plus the net diff. |
| Force-push after grading | Held for the grade (`synchronize` removes `light` first); label window is S1. |
| Pull request retargeted to `main` after a `light` from another base | Held for main's run (`edited` re-grades); a still-running job from the other base is S1. |
| Cache poisoning across branches | Held: `pull_request` caches are scoped to the pull request ref and never restored on `main`; tool caches use exact keys (no `restore-keys`); the gate uses no cache. |
| Mutable actions | Held: only GitHub's own actions, each by full commit hash. I did not re-check the hashes against their tags (no GitHub access in this job). |
| Flutter moved tag | Held: clone checked against `FLUTTER_COMMIT`. |
| Missing base list, unparsable list, checker crash, push with zero `before` | Held: fail closed to `protected` and a red run. |

## What would make this PASS

B1 fixed with its regression test. S1 and S2 are should-fix; the owner or god decides whether they gate the merge.
