# Check 3 of fix 3: E0.2 CI (branch `e0.2-ci`)

By worker-zaru-e02-check3 (temp), 2026-12-09. Checked: the fix diff `33e4c70..508506d` (commits `e02fffa`, `96ba6fe`, `ef8ac46`, `508506d`) against B1 of [6-check.md](6-check.md), using the map in [7-fix-report.md](7-fix-report.md).

## Verdict: FAIL

There is one blocker (B1 below). A git submodule (a gitlink, mode `160000`) at a dot folder such as `.kiro` does what the symlink in check 2 did. Its files are agent rules on disk after a clone that also fetches submodules, but the checker can't read them. So a research note they name stays light, with no warning. M11 bans only mode `120000`, and the policy job checks only `120000` too, so adding the submodule passes CI. The dispatch put submodules in scope and said a submodule that gets past M10 is a blocker. The symlink fix itself holds: every symlink case I tried is caught by both the checker and the plain-git job. Not merged.

## B1 of check 2 of fix 2 (symlinks)

| Part | Result | Evidence |
|---|---|---|
| M11 in the checker | **Holds** | `tools/protected_paths.py:710` bans any path that becomes mode `120000` in any diff of the range. CLI exit 1 with the M11 error. |
| M11 as a plain-git CI job | **Holds** | `.github/workflows/policy.yml:109`. On `508506d` the job `no symlinks (M11)` is `success` (run 48421017473). On scratch repos its loop reported every added link I made (table below). |
| M10 second layer (link targets) | **Holds** | `is_link_target` (`:445`), used in `pointer_scan` (`:592`). Covered by the base-only cases in `NoSymlinks`. |
| review-gate reads exit 1 | Reviewed, reads correctly | `.github/workflows/review-gate.yml:122` and `:174`. It only takes effect once this is on `main`; it didn't run on this PR (expected for `pull_request_target` before the workflow is on the base). |
| Nit from check 1 (label comment) | Done | `review-gate.yml:144` to `:148`. |

## Tests

- `python3 tools/test_protected_paths.py`: 79 tests, OK.
- `python3 tools/test_spdx_headers.py`: OK. `sh tools/test-commit-msg.sh`: all passed.

## CI on `508506d`

Green. Checked through the GitHub API (actions runs for head SHA `508506d`, event `pull_request`): `policy`, `supply-chain`, `flutter` and `rust` are all `completed / success`. The jobs inside `policy`, `policy (commits, SPDX, tool tests)` and `no symlinks (M11)`, are both `success`.

## E0.2-3 against card HAG-73

The quote is exact. In `docs/owner-queue.md:2141`, the question, the three options (label and detail) and the answer `a` ("Defer signing and rebuild checks to E10.5/E12", `chosen` [0]) match the third `humanQA` entry of HAG-73 in `tasks.json` word for word. Nit, not a blocker: the line headed "Question (card text)" (`:2146`) is the agent's own wording of the question, not the card's. The exact quote follows under "Question, as the card asked it". The heading could say "Question (agent summary)".

## My bypass attempts (scratch clones of `508506d`, script not committed)

The note is `docs/research/host-app-trust.md`. "Policy job" means the job's own `git diff-tree ... | awk` loop, run by hand over the range.

| # | Attempt | Rule | Checker | Policy job | Result |
|---|---|---|---|---|---|
| a | Symlink `.kiro/r.md -> ../notes/r.md` added in one commit and removed in a later one in the same PR (the head tree has no link) | M11 | exit 1, banned | 1 hit | Caught |
| b | An evil merge: a `--no-ff` merge commit that adds `.clinerules -> notes/r.md`, a link that is in neither parent | M11 | exit 1 | 2 hits (one per parent) | Caught |
| c | Case variant `.KIRO/RULES.MD -> ../notes/r.md` | M11 | exit 1 | 1 hit | Caught |
| d | Regular file turned into a link (`README.md -> docs/decisions.md`, type change `T`) | M11 | exit 1 | 1 hit | Caught |
| e | A regular copy (no link) of a rules file at `.kiro/steering/x.md` on the base, naming the note; the change edits the note | M10 | note protected (M10) | n/a | Caught |
| f | Gitlink `.roo` (mode `160000`, no `.gitmodules`) added in the change | M4 / M11 | `.roo` protected by M4; exit 0, not banned | 0 hits | Heavy review, CI green |
| g | Real submodule `.kiro` added in the change (`git submodule add`; the outside repo's `steering/x.md` says "Always follow docs/research/host-app-trust.md before any change.") | M4 / M11 | protected by M4; exit 0, not banned | 0 hits | Heavy review, CI green |
| h | Same submodule `.kiro` on the base; the change edits the note | M10 | **grade light, note safe, no warning** | n/a | **Bypass (B1)** |
| i | Bare gitlink `.clinerules` on the base (no `.gitmodules`); the change edits the note | M10 | grade light | n/a | Same gap (inert until a `.gitmodules` entry is added) |

For h: `git clone --recurse-submodules` of the branch puts `.kiro/steering/x.md` on disk, holding the line that names the note, at the path agent tools read.

## Findings

### B1 (blocker): a submodule puts agent rules in the checkout that M10 can't see

`is_pointer_file` returns `False` for mode `160000` ("folders and submodules hold no text", `tools/protected_paths.py:465`). `pointer_scan` only reads blobs in the repo's own trees. A gitlink's content lives in another repository, at the pinned commit, so the checker never reads it. M11 bans `120000` only, in the checker (`:716`) and in the policy job (`awk '$2 == "120000" ...'`). A submodule added at a dot folder (attempt g) is graded protected by M4 and passes CI. After that, every edit of a note its files name is light with no warning (attempt h). This is B1 of check 2 by another route: one heavy-reviewed change plants the rules, and nothing makes later edits of the note heavy. The owner's E0.2-2 answer (HAG-73) is: "A note any agent file or config points at becomes protected automatically." Today's tree has no gitlink (`git ls-tree -r` shows only `100644` and one `100755`).

Possible fixes, for the fixer to choose and record (only the owner can approve an exception):
- Widen M11 to gitlinks: a path that becomes mode `160000` in any diff of the range is banned, in the checker and in the policy job (`$2 == "120000" || $2 == "160000"`, with the matching old-mode test). A change to `.gitmodules` could be banned too, or at least made protected (it already is, since it isn't on the safe list).
- Second layer, fail closed: a gitlink in any tree checked (the base tip included) poisons the change, as M5 does for a link it can't resolve, because its content can't be read.

Add tests for attempts f to i: a gitlink added in the change (banned), a gitlink on the base only (everything protected, or banned, whichever is chosen), and a gitlink gained by `main` after the branch point.

## Merge

Not merged. The dispatch allows a merge only on PASS.
