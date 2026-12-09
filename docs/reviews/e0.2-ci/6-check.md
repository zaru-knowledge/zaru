# Check 2 of fix 2: E0.2 CI (branch `e0.2-ci`)

By worker-zaru-e02-check2 (temp), 2026-12-09. Checked: the fix diff `fd21865..bad0211` without the `main` merge `c873c7d` (so commits `cc515e4` and `bad0211`), against B1 and S1 of [4-check.md](4-check.md), using the map in [5-fix-report.md](5-fix-report.md).

## Verdict: FAIL

One blocker (B1 below): a symlink lets a plain Markdown file act as a file in a dot folder without being counted as a pointer file. This is the B1 of check 1 of fix 1, reached through a symlink. The fix for the B1 named in check 1 and the fix for S1 both hold. Not merged.

## B1 and S1 of check 1 of fix 1

| Finding | Result | Evidence |
|---|---|---|
| B1: rule folders that M8 doesn't list | **Fixed as stated** | `is_pointer_file` (`tools/protected_paths.py:447`) counts any regular or executable file with a parent folder that starts with `.`, at any depth. My cases: `.KIRO/Steering/X.MD` (case variant) and `.agents/rules` (no extension) are protected under M10. The tests at `tools/test_protected_paths.py:514` to `:526` cover the six folders named in check 1, two invented folders and a negative case. |
| S1: a path built from joined parts | **Fixed as stated** | `_joined_names` (`:506`) and positions per reading (`:575`). My cases, all protected under M10: `os.path.join("docs", "research", "host-app-trust.md")`, `Path("CORE") / "ReadMe.MD"`, `"core" + "\\" + "README.md"`, `Path(".", "core", "README.md")`, a YAML list `[sdk, flutter, README.md]`, `base="sdk"` followed by `Path(base, "flutter", "README.md")`, and `folder: core` / `file: README.md` in a dot-folder rules file. |
| Nit: comment in `review-gate.yml` | Not done; the fix report gives its reason. Still open. | — |

## Tests

`python3 tools/test_protected_paths.py`: 71 tests, OK. `python3 tools/test_spdx_headers.py`: OK.

## CI on `bad0211`

Green. Checked through the GitHub API (actions runs for head SHA `bad0211`): `flutter`, `policy`, `supply-chain` and `rust` (pull_request) are all `completed / success`.

## My bypass attempts (15 cases, script not committed)

Each case is built the way `Pointers.edit_note` in the tests builds it: the pointer is in the base tree, and the change edits the named safe file.

| # | Attempt | Rule | Result |
|---|---|---|---|
| 1 | Symlinked dot folder: `.kiro -> kirorules`, and `kirorules/steering/x.md` says "read docs/research/host-app-trust.md"; then the note is edited | M10 | **Light, no warning: bypass (B1)** |
| 2 | Symlinked file in a dot folder: `.clinerules/rules.md -> ../notes/rules.md`, and `notes/rules.md` names the note | M10 | **Light, no warning: bypass (B1)** |
| 3 | Nested dot-folder link: `core/.roo -> ../agentcfg`, and `agentcfg/rules/x.md` names the note | M10 | **Light, no warning: bypass (B1)** |
| 4 | Older M8 folder reached by a link: `.github/instructions -> ../agentdocs`, and `agentdocs/x.md` names the note | M8 → M10 | **Light, no warning.** This was there before this fix, since `.github` was already in M8 (b). It is the same gap. |
| 5 | Agent file name as a link: `CLAUDE.md -> docs/agent.md` naming the note | M8 → M10 | Protected (by some other rule; I didn't trace which) |
| 6 | Case variant `.KIRO/Steering/X.MD` | M10 | Protected |
| 7 | Dot-folder file without an extension, `.agents/rules` | M10 | Protected |
| 8 to 14 | Joined path parts in code and config, as listed under S1 above | M10 | Protected |
| 15 | README named by separate lines in a dot-folder rules file | M10 | Protected |

## Findings

### B1 (blocker): a symlink to a plain Markdown file is never followed for M10

`is_pointer_file` returns `False` for a symlink ("symlinks are M5", `tools/protected_paths.py:441`) and judges every other file by its own path in the tree. An agent tool reads its rules at the path it knows, like `.kiro/steering/x.md` or `.clinerules/rules.md`. The OS follows the link to a Markdown file, such as `kirorules/steering/x.md`. That file isn't in a dot folder, isn't an M8 file and ends in `.md`, so it isn't a pointer file. A note it names stays light, with no warning (attempts 1 to 4). M5 doesn't help here, because the link points at a protected path, not at a safe one.

Check 1 graded the same situation a blocker. Planting the link and the file takes a heavy review, but nothing in that review makes later edits of the note heavy. The owner's E0.2-2 answer (card HAG-73) is: "A note any agent file or config points at becomes protected automatically." Today's tree has no such link.

Possible fixes, for the fixer to pick and record:
- Fail closed: for every symlink whose own path would make it a pointer file (in a dot folder, a dot folder itself, or an M8 name or folder), resolve its target with the existing `_resolve`. Count the target file, or every file under a target folder, as a pointer file. Do this in every tree checked, as M5 does.
- Simpler and wider: any file that any symlink in a tree checked resolves to, or sits under, is a pointer file. This only makes more paths protected.

Add a test for each of attempts 1 to 4, with the link on the base tip only and with the link added in the change.

## Merge

Not merged. The dispatch allows a merge only on PASS. E0.2-3 isn't recorded and the `review-gate.yml` nit isn't fixed: both wait for a PASS.
