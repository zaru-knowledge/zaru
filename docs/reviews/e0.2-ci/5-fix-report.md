# Fix report 2: E0.2 CI (branch `e0.2-ci`)

By worker-zaru-e02-fix2 (temp), 2026-12-09. Answers [4-check.md](4-check.md) (check 1 of fix 1). `main` (`ec5b64c`) was merged first; the one conflict, in `docs/owner-queue.md`, kept both sides (main's E0.6-39 and E1.1 sentences, and this branch's E0.2 sentences). The fix is in commit `cc515e4`.

Owner words met (E0.2-2, card HAG-73): "A note any agent file or config points at becomes protected automatically."

## Findings to lines

| Finding | Fix | Where |
|---|---|---|
| **B1** (blocker): agent rule folders M8 does not list are not pointer files | Fixed for the whole class, not by name. Any file under a folder whose name starts with `.`, at any depth, is now a pointer file for M10, whatever its extension. M8 files and non-Markdown files still count, as before. No list of tool folders is kept, so a new tool's folder is covered the day it appears. | `tools/protected_paths.py:432` (`is_pointer_file`), the new test at `:447`; rule text `.github/protected-paths:131` |
| B1 tests | One subtest each for `.clinerules/rules.md`, `.kiro/steering/x.md`, `.roo/rules/x.md`, `.amazonq/rules/x.md`, `.continue/rules/x.md` and `.junie/guidelines.md`, plus two invented folders, `.newagent/rules/x.md` and the nested `core/.newagent/x.md`. Also a README named from a dot folder, and a negative: a dotted Markdown file name outside a dot folder (`docs/.notes.md`) is not a pointer (dotted names are M8 (c)'s job). | `tools/test_protected_paths.py:514`, `:522`, `:526` |
| **S1** (should fix): a path built from joined parts is missed, with no warning | Fixed: M10 now recognises it. A pointer names `core/README.md` if the file name `README.md` is a whole run and the folder (`core`), or each of its parts (`sdk`, `flutter`), is a whole run within 80 bytes of it. Leading `./` and `/`, and trailing `/` and `.`, are removed from each run first. The same runs farther apart give a warning (shown, does not change the grade). Positions are counted per reading (as written, and unescaped), so the end of one reading is never "near" the start of the other. | `tools/protected_paths.py:495` (window), `:506` (`_joined_names`), `:575` (positions per reading), `:585` and `:590` (grade or warn); rule text `.github/protected-paths:152` |
| S1 tests | `Path("core") / "README.md"`, `os.path.join("core", "README.md")`, `Path("./core/") / "README.md"`; deep: `os.path.join("sdk", "flutter", "README.md")` and `Path("sdk/flutter") / "README.md"`; far apart (200 bytes) warns and stays light; another folder (`Path("circuits") / "README.md"` while `core/README.md` is edited) stays light. | `tools/test_protected_paths.py:532`, `:539`, `:545`, `:551` |
| Nit: comment in `review-gate.yml` next to the label step | Not done: `review-gate.yml` is outside this fix's boundary (checker, its tests, the list, this report). Left for the next change to that file. | — |

## What the fix protects on today's tree

Run on the tree of the merged branch (same safe files as `main` `ec5b64c`): 16 paths pass M1 to M9 (the nine READMEs and seven research notes).

- **Protected by M10:** `README.md` only, named by `tools/git-hooks/commit-msg` and `tools/spdx_headers.py`. This is the same as before the fix.
- **No research note is protected.** Nothing points at any of them, and that stays so.
- **B1 adds no pointer file today.** The only dot folder in the tree is `.github/`, which M8 (b) already counted.
- **S1 adds one warning, no grade change:** an edit to `services/README.md` would show a warning naming `tools/spdx_headers.py`, whose docstring says `README.md` (line 3) and `services/` (line 6) about 180 bytes apart. Both mean other things there, which is why the 80-byte window grades only close runs.

## Tests

- `python3 tools/test_protected_paths.py`: 71 tests, OK (64 before, plus 7 new).
- `python3 tools/test_spdx_headers.py`: OK.

## Threat note

An attacker who wants an agent to read a note they can later edit under light review has to plant a pointer first. Before this fix, they could put the pointer in a rules folder of a tool M8 does not name, or build the path in code from parts. Now both count as pointers. Planting either takes a protected change, which gets heavy review. Deliberate obfuscation (percent-escaped letters, a name split inside a word, runs far apart) still defeats a text scan, as check 1 accepted. Runs far apart give a warning, and the pointer itself sits on a protected path.
