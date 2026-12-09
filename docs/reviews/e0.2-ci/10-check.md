# Check 4 of fix 4: E0.2 CI (branch `e0.2-ci`)

By worker-zaru-e02-check4 (temp), 2026-12-09. Checked: the fix diff `31c964f..259f2f1` (commits `1441a07`, `3c77dc5`, `259f2f1`) against B1 of [8-check.md](8-check.md), using the map in [9-fix-report.md](9-fix-report.md).

## Verdict: PASS

B1 is closed. M11 is now an allow-list: the checker and the plain-git policy job both fail any change that writes a tree entry other than mode `100644` or `100755`, or writes a `.gitmodules` or `.gitattributes` file. A gitlink, `.gitmodules` or `.gitattributes` already in a tree checked makes every path protected. None of my bypasses of M11 worked. The M10 evasions I found all need a pointer file that is planted, in plain sight, by a heavy-reviewed edit. Check 2 already accepted that class ([4-check.md](4-check.md), attempt 3). There is one nit (N1). Residual items 13 and 14 of the fix report stay accepted as known limits.

## B1 of check 3 (a submodule hides agent rules from M10)

| Part | Result | Evidence |
|---|---|---|
| Allow-list in the checker | **Holds** | `M11_FILE_MODES` `tools/protected_paths.py:88`, `m11_reason` `:121`, the ban over the range `:778` to `:792`. CLI exits 1 and prints the M11 error. |
| `.gitmodules` / `.gitattributes` ban | **Holds** | `m11_file` `:112`: the last path part, folded to lower case, with trailing dots and spaces removed, or as a short name `gitmod~N` / `gitatt~N`. |
| Fail closed for entries already in a tree (attempts h and i) | **Holds** | `m11_foreign` `:133`, added to the poison list at `:742`. Covered by the base-only and main-gained tests in `AllowedEntries`. |
| Plain-git policy job | **Holds** | `.github/workflows/policy.yml:113` to `:175`. I pulled its `run:` script out of the workflow and ran it by hand on every attempt below. It agreed with the checker on every ban. |
| Review gate | Reads correctly | `.github/workflows/review-gate.yml`: only the comments, the step name and the error text changed. Exit 1 still means "banned". |
| Owner-queue nit from check 3 | Done | `docs/owner-queue.md:2145` now says "Question (agent summary, not the card text; ...)". |

## Tests

- `python3 tools/test_protected_paths.py`: 100 tests, OK (79 before, plus 21 in `AllowedEntries`).
- `python3 tools/test_spdx_headers.py`: OK. `sh tools/test-commit-msg.sh`: all passed. `python3 tools/spdx_headers.py`: passed.
- `python3 tools/protected_paths.py --base ec5b64c --head 259f2f1`: exit 0 (nothing banned).
- `git ls-tree -r 259f2f1`: 204 entries of mode `100644` and 1 of mode `100755`. No gitlink, symlink, `.gitmodules` or `.gitattributes`.

## CI on `259f2f1`

Green. I checked through the GitHub API (actions runs for the full head SHA, event `pull_request`). `policy` (run 48425229565) passed, with both its jobs, `policy (commits, SPDX, tool tests)` and `allowed tree entries (M11)`, at `success`. `supply-chain`, `rust` (all three jobs) and `flutter` (analyze, test, Android, Web) are `success` too. `flutter (iOS build, manual)` was `skipped`, as expected for a manual job.

## My bypass attempts (scratch clone of `259f2f1`, script not committed)

"Job" means the policy job's own `run:` script, taken from `policy.yml` and run with the pull-request inputs.

| # | Attempt | Rule | Checker | Job | Result |
|---|---|---|---|---|---|
| A1 | An orphan history whose root commit holds a gitlink `.kiro`, brought in with `git merge --allow-unrelated-histories` | M11 | exit 1, `.kiro` banned and poisons | exit 1 (the root commit, plus the merge against its first parent) | Caught |
| A2 | An "evil" octopus merge (main plus two branches) whose result alone adds `docs/.GitAttributes` with `filter=lfs` (mixed case, in a subfolder, in no parent) | M11 | exit 1, banned and poisons | exit 1 | Caught |
| A3 | A gitlink `.roo` added in one commit, then replaced by a real folder `.roo/` in a later commit, so the head tree is clean | M11 | exit 1 | exit 1 (the first commit) | Caught |
| A4 | A regular file turned into a folder of the same name (`README.md` becomes `README.md/a.txt`), a harmless change | M11 | **exit 1, banned** | exit 0 | False positive, fails closed (N1) |
| A5 | Pointer `.vscode/settings.json` on the base names the note with a JSON escape of a letter (`docs/research/host-app-trust.md`); the change edits `docs/research/host-app-trust.md` | M10 | light, no warning | pass | Evasion, needs a heavy-reviewed plant |
| A6 | Pointer `.kiro/steering/rules.md` on the base wraps the note's name across a line break (`host-app-` / `trust.md`); the change edits the note | M10 | light, no warning | pass | Evasion, needs a heavy-reviewed plant |
| A7 | Pointer `.kiro/steering/r2.md` on the base uses HTML entities for the hyphens (`host&#x2D;app&#x2D;trust.md`); the change edits the note | M10 | light, no warning | pass | Evasion, needs a heavy-reviewed plant |
| A8 | Windows names `GI7EBA~1` (git's own hashed short name for `.gitmodules`) and `.gitmodules::$DATA` (an NTFS data stream). Reasoned, not run. | M11 | not matched | not matched | Not a bypass (below) |

A5 to A7 are the same class check 2 accepted ([4-check.md](4-check.md) attempt 3: "deliberate obfuscation, which no text scan stops"). Every pointer file is a protected path, because every safe path is a Markdown file outside dot folders that passes M8 and M9. So planting one takes a heavy review, and the escape is plain to see in that diff. That differs from B1, where the rules text was not in the repo's objects at all. M10's text lists only the separator escapes it decodes, so these results match the rule as written. Fix report item 14 is the same kind of limit.

A8 is not a bypass. A short name only refers to a long name that already exists in the folder, and M11 bans `.gitmodules` and poisons on it. Git for Windows refuses to check out a path that holds `:`. On other systems both are ordinary file names that git never reads as `.gitmodules`.

## Findings

### N1 (nit): a file or a gitlink replaced by a folder of the same name is banned

`m11_reason` (`:121`) gets the new entry from `git.tree(new).get(path)`, and that lookup returns the folder (`040000`) when a folder now sits at the path. A path that was a file or a gitlink in the old tree, and is a folder in the new one, is therefore banned with "writes mode 040000 (only 100644, 100755, 040000 are allowed ...)". That message contradicts itself, and the rule allows folders. The plain-git job allows the same change. This errs on the strict side and is not a bypass. A fix could treat a new `040000` entry as a removal of the old one, so the files under the folder get checked one by one. Not a blocker.

## Merge

PASS, so merged as the dispatch says: `main` had not moved since `ec5b64c`, which is already in the branch. `git merge --no-ff e0.2-ci` into `main`, then a fast-forward push of `main`.
