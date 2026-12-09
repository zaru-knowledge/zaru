# Fix report 3: E0.2 CI (branch `e0.2-ci`)

By worker-zaru-e02-fix3 (temp), 2026-12-09. Answers [6-check.md](6-check.md) (check 2 of fix 2). `main` had not moved (`ec5b64c` is already in the branch), so no merge was needed. Fix commits: `e02fffa` (checker, tests, list, workflows), `96ba6fe` (owner queue), and a follow-up that corrects the label comment.

## Agent decision the owner may reverse

**The symlink ban (rule M11) is an agent decision, not an owner answer.** It only makes the check stricter: no symlink exists in the tree today, and a change that needs one now has to ask the owner first. The owner may reverse or narrow it (for example, allow links outside dot folders). It is written into `.github/protected-paths` as M11, which is a protected path, so changing it takes the heavy review.

## Findings to lines

| Finding | Fix | Where |
|---|---|---|
| **B1** (blocker): a symlink lets a plain Markdown file act as a rules file, so M10 misses it | **Closed as a class: no symlink may be added.** Any commit in the range that adds a path with git mode `120000` (a new link, or a file turned into a link), anywhere in the repo, fails. The checker marks the path protected (reason `M11`), lists it under `banned`, and exits 1 with an error that says to replace the link or ask the owner for an exception. | Rule text `.github/protected-paths:169`; checker `tools/protected_paths.py:78` (reason and error text), `:710` (the ban), `:822` (exit 1); summary lines `render_text` / `render_markdown` |
| B1, CI job | A new job `no symlinks (M11)` in the policy workflow, in plain git (`git diff-tree -r -m --root --no-renames` over every commit in the range, against each parent). It fails with the same message. It does not depend on the checker, so a change cannot loosen it by editing the checker. | `.github/workflows/policy.yml:109`, `:124` |
| B1, review gate | `review-gate.yml` reads exit 1 as "graded, protected, banned" (not as a checker error) and fails the run in its own step. It runs the base branch's checker, so this step takes effect once this branch is on `main`; until then the policy job above enforces the ban. | `.github/workflows/review-gate.yml:122`, `:174` |
| B1, second layer | Kept M4 and M5 as they are, and added the check's "simpler and wider" fix for links already in a tree (on the base tip, or after an owner exception): a file that any symlink in a tree checked resolves to, or that sits under a folder a link resolves to, is an M10 pointer file, whatever its name. It reuses M5's resolution (`_resolve`). It only makes more paths protected. | `tools/protected_paths.py:445` (`is_link_target`), `:556` and `:592` (`pointer_scan`); rule text `.github/protected-paths:165` |
| B1 tests | Class `NoSymlinks`, the five cases asked for, in `B1_CASES` (`:560`): a symlinked dot folder (`.kiro -> kirorules`), a symlinked file in a dot folder (`.clinerules/rules.md -> ../notes/rules.md`), a nested `core/.roo -> ../agentcfg`, `.github/instructions -> ../agentdocs`, and a plain link in `src/` (`core/zaru/src/notes.md`). Each is tested with the link **added in the change** (banned, protected, CLI exit 1, error text checked; `:585`) and with the link **only on the base** (not banned; the note is protected by M10 through the second layer; `:603`), plus the link gained by `main` after the branch point (`:616`). Also: a file turned into a link (`:625`), a link added and removed inside the range (`:629`), keeping or removing an existing link is not banned (`:637`), exit 0 without links, and the summary text. The five base-only cases fail if the second layer is switched off (checked by hand). | `tools/test_protected_paths.py:560` to the end of `NoSymlinks` |
| E0.2-3 not recorded | Recorded as **Answered**, moved under "Answered", quoting card HAG-73's third question, its options and the answer word for word from `tasks.json` (`a`: "Defer signing and rebuild checks to E10.5/E12", `chosen`: [0]). The summary line at the top of the queue is updated. | `docs/owner-queue.md:17`, `:2141` |
| Nit: comment in `review-gate.yml` next to the label step | Done: the label follows the grade only; a run that fails for another reason (a skip instruction) can leave `light` on a red run; a banned symlink always labels `protected`, and the merge rule reads the check run, never the label alone. | `.github/workflows/review-gate.yml:142` to `:148` |

## Tests

- `python3 tools/test_protected_paths.py`: 79 tests, OK (71 before, plus 8 new).
- `python3 tools/test_spdx_headers.py`: OK. `sh tools/test-commit-msg.sh`: all passed. `python3 tools/spdx_headers.py`: passed.
- The policy job's shell loop was run by hand on a scratch repo with a symlinked dot folder and a link added in a later commit: it printed both.
- `python3 tools/protected_paths.py --base main --head HEAD`: exit 0 (this branch adds no symlink).

## Threat note

Before this fix, an attacker who got one heavy-reviewed change merged (a symlink from a dot folder to a plain Markdown file that names a research note or README) could then steer agent tools through light-reviewed edits of that note. Now the link itself cannot land: the policy job and the checker both fail on any added symlink, and only the owner can grant an exception. If a link does exist (an exception, or one gained by `main`), the file behind it is still treated as a rules file for M10, so the note it names stays protected. What remains: a hand-granted exception must be reviewed for where the link points, and the review gate's own copy of the ban only runs once this branch is on `main`.
