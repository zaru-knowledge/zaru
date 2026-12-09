# Fix report 4: E0.2 CI (branch `e0.2-ci`)

By worker-zaru-e02-fix4 (temp), 2026-12-09. Answers [8-check.md](8-check.md) (check 3 of fix 3). `main` had not moved (`ec5b64c` is already in the branch), so no merge was needed. Fix commits: `1441a07` (checker, tests, list, workflows), `3c77dc5` (owner queue).

## Agent decision the owner may reverse

**Widening M11 to an allow-list, and banning `.gitmodules` and `.gitattributes`, is an agent decision, not an owner answer**, like the symlink ban it replaces. It only makes the check stricter. Today's tree has none of these: `git ls-tree -r` shows 203 entries of mode `100644` and one of `100755`, and there is no `.gitmodules` or `.gitattributes`. A change that needs one has to ask the owner first. It is written into `.github/protected-paths` as M11, a protected path.

## Findings to lines

| Finding | Fix | Where |
|---|---|---|
| **B1** (blocker): a submodule (mode `160000`) puts agent rules in the checkout that M10 can't read | **Closed as a class: M11 is now an allow-list of tree entry types.** In every diff of the range, every entry the change writes (added, edited, or with a changed mode) must be `100644` or `100755`. Folders (`040000`) hold only such entries. Any other mode fails: a symlink (`120000`), a gitlink (`160000`, nested or not), or any mode git adds later. Removing an entry is allowed. | Allow-list `tools/protected_paths.py:88`; per-path rule `m11_reason` `:121`; the ban over the range `:784`; exit 1 `:888`; rule text `.github/protected-paths:169` |
| B1: `.gitmodules` | Writing a file whose last path part, folded to lower case, is `.gitmodules` fails, in any folder. The match also covers trailing dots or spaces (Windows drops them) and the Windows 8.3 short name (`gitmod~1`). | `M11_FILES` `:94`, `m11_file` `:112` |
| B1: the plain-git policy job | The job (renamed `allowed tree entries (M11)`) checks the same allow-list with `git diff-tree -r -m --root --no-renames` over every commit in the range, against each parent. Any line that isn't a deletion fails if its new mode isn't `100644` or `100755`, or if its file name is one of the banned names. It doesn't depend on the checker. | `.github/workflows/policy.yml:113`, `:135`, awk `:158` |
| B1: second layer, attempts h and i (gitlink already on the base) | In any tree checked (each new tree of the range, plus the base tip), an entry outside the allow-list that isn't a symlink, or a `.gitmodules` / `.gitattributes` file, makes every path protected (fail closed: its content can't be read). Symlinks already in a tree keep M5 and M10's second layer, as before. | `m11_foreign` `:133`, added to the poison list at `:742` |
| B1: review gate | Comment, step name and error text now describe the allow-list. Exit-code handling is unchanged: 1 means "banned". | `.github/workflows/review-gate.yml:35`, `:178` |
| B1 tests | Class `AllowedEntries` (21 tests), each run through **both** the checker (`check` and CLI exit 1) **and** the policy job's own `run:` script, which is pulled from `policy.yml` (`policy_job_script`, `:664`) and run under bash. Cases: submodule at `.kiro` with `.gitmodules` (attempt g, `:729`); bare gitlink `.roo` (attempt f, `:735`); nested gitlinks `core/vendor/.kiro` and `sdk/flutter/third_party/rules` (`:739`); `.gitmodules` added alone (`:747`), case variants and nested, edited, made executable, and Windows name variants (`:755`); `.gitattributes` added (`:769`); a moved submodule pin (`:774`); a retargeted symlink (`:779`); a symlink or a file turned into a gitlink; a gitlink added and removed inside the range; an evil merge adding a gitlink; an unknown mode (`:814`); removals allowed; regular and executable files pass; gitlink, submodule or `.gitattributes` on the base (attempts h and i, `:821`) and gained by `main` after the branch point (`:839`): all paths protected. The existing symlink tests (`NoSymlinks`, `:571`) all still pass, and the five check-2 symlink cases now also run through the job script (`:847`). | `tools/test_protected_paths.py:664` to the end of `AllowedEntries` |
| Nit: `owner-queue.md:2145` | Heading changed to "Question (agent summary, not the card text; the exact card text is quoted below)". | `docs/owner-queue.md:2145` |

Mutation checks, done by hand and reverted afterwards: with the base-tree layer switched off, 6 of the `AllowedEntries` tests fail. With the job's allow-list put back to `== "120000"`, 8 fail.

## Behaviour changes to note

- A **retargeted symlink** (`120000` to `120000` with a new target) and a **moved submodule pin** now fail. Before, only a link that was new or newly a link failed. Keeping or removing an existing link is still allowed.
- The CI job's display name changed from `no symlinks (M11)` to `allowed tree entries (M11)`. No required-check name needs updating: branch protection and rulesets aren't available on this repo's plan (the GitHub API returns 403 for both).

## Red team: other ways content could reach the checkout from outside the tree

| # | Route | Real bypass? | Status |
|---|---|---|---|
| 1 | Submodule or gitlink, at any depth | Yes (B1) | **Closed**: allow-list (above) |
| 2 | `.gitmodules` (`git clone --recurse-submodules`, `git submodule update`) | Yes, with 1 | **Closed**: banned name |
| 3 | `.gitattributes` with `filter=lfs` or another filter. Git LFS is installed on GitHub runners and on most dev machines. A rules file stored as an LFS pointer shows the checker only the pointer text ("version https://git-lfs..."), but the checkout holds the LFS object, which can name a note. | **Yes** | **Closed**: writing any `.gitattributes`, in any folder, is banned, and one already in a tree protects everything. The whole file is banned, not just `filter=`, because macros (`[attr]`) can hide an attribute. |
| 4 | Other `.gitattributes` effects (`working-tree-encoding`, `eol`, `ident`, `export-subst`) | No (the blob already holds the text, or the effect only applies to archives), and moot under 3 | Closed by 3 |
| 5 | `.lfsconfig` | No: it only acts through a `filter` attribute, which needs a `.gitattributes` (3) | Not banned; covered by 3 |
| 6 | Attributes outside the repo (`~/.config/git/attributes`, `.git/info/attributes`) | No: a change can't write them | Out of reach of a change |
| 7 | Workflows checking out other repos | No. `flutter.yml:101` clones the Flutter SDK into `$RUNNER_TEMP`, checks the pinned commit, and only runs on the CI runner, never in a clone an agent tool reads. No `actions/checkout` sets `repository:`, `submodules:` or `lfs:` (defaults: none, false, false). `review-gate.yml` checks out only this repo's base, plus the head as git objects (`sparse-checkout: "!/*"`). Workflow files are protected paths, so adding such a step gets the heavy review. | Not a bypass |
| 8 | Dependencies (pub, cargo) | No: they're fetched into caches outside the tree. Lock files and manifests are protected paths. A vendored copy would be in the tree, and the checker scans it. | Not a bypass |
| 9 | Unknown or odd modes (`100664`, future types) | Would be one under a deny-list | **Closed**: allow-list (test `:814`) |
| 10 | Retargeting an existing link, or moving a submodule pin | A link: no (the second layer reads the new target). A pin: yes, if a gitlink were ever allowed | **Closed**: both banned |
| 11 | Windows name variants (`.gitmodules.`, `GITMOD~1`) | Possible on Windows checkouts | **Closed**: matched by the checker and the job |
| 12 | `.git` path parts, tracked git config, `.gitignore`, hooks | No. Git and GitHub's push check refuse `.git` path parts. Git never reads a tracked config file. `.gitignore` only hides untracked files. `tools/git-hooks` only run once a user sets `core.hooksPath`, and they are protected. | Not a bypass |
| 13 | `.gitmodules` spelled with characters HFS+ ignores (for example U+200C) | Only on legacy HFS+ volumes (APFS doesn't ignore them) | **Open, low**: not banned. M6 makes any non-ASCII path protected (heavy review), so it can't land light. |
| 14 | A rules file that tells a tool to fetch rules from a URL, where the outside page names a note | **Same class, not closed mechanically.** The outside page can change with no repo change. Adding the instruction needs a protected-path edit of a rules file (heavy review and red team), the same bar a submodule had. Banning URLs in pointer files would hit every workflow and config (`flutter.yml` included). | **Open**: for god to route to the owner if a rule is wanted (for example: heavy reviewers must reject remote-rule imports). |

## Tests

- `python3 tools/test_protected_paths.py`: 100 tests, OK (79 before, plus 21 new; one existing test now carries the new error text).
- `python3 tools/test_spdx_headers.py`: OK. `sh tools/test-commit-msg.sh`: all passed. `python3 tools/spdx_headers.py`: passed.
- `python3 tools/protected_paths.py --base main --head HEAD`: exit 0 (no banned entry; grade protected).

## Threat note

Before this fix, an attacker with one heavy-reviewed change merged (a submodule at a dot folder, or a `.gitattributes` that routes a rules file through LFS) could put text on disk that the checker never reads, then steer agent tools through light-reviewed edits of a note that text names. Now the checker and the plain-git job both fail any change that writes an entry other than a regular file, or writes `.gitmodules` or `.gitattributes`. If one exists anyway (an owner exception, or a push that skipped CI), every change is graded protected. What remains: route 14 (remote rules named by a rules file) and route 13 (legacy HFS+ name variants, already heavy under M6). The review gate's own copy of the ban only runs once this branch is on `main`.
