# Check 1 of fix 1: E0.2 CI (branch `e0.2-ci`)

By worker-zaru-e02-check1 (temp), 2026-12-09. Checked: the fix diff `270100e..d3e46a1` without the `main` merges (commits `4de4af5`, `9963a90`, `264fd69`, `5f9741a`, `a037818`, `e7b60a9`, `cfa057b`, `d3e46a1`), against [2-review.md](2-review.md) and [2-redteam.md](2-redteam.md), using the map in [3-fix-report.md](3-fix-report.md).

## Verdict: FAIL

One blocker: rule M10 misses agent instruction files that live in tool folders M8 does not list (B1 below). Everything the dispatch put first holds: symlinks resolve part by part, the base tip is scanned, and the gate re-grades on `labeled` and fails on `[skip ci]`. B1 is narrow and the fix is small; the rest of the branch can stay as it is.

## The three main points

| Point | Result | Evidence |
|---|---|---|
| (1) Symlink targets resolved part by part (review 2 B1) | **Holds** | `_resolve` (`tools/protected_paths.py:307`) swaps a symlink part for its own target before reading the next part; a `..` after a resolved part pops a fully resolved stack. My own case, `x/l -> ../Docs/Research` plus `y -> x/l/../research/host-app-trust.md` (mixed case), is protected under M5. A file part followed by more parts fails closed. |
| (2) Base-tip tree scanned (review 2 B2, red team 2 B1) | **Holds** | `trees` includes `git.tree_of(base_c)` (`:590`) for M5 and M10. My own case: `main` gains a link `z -> docs/research` after the branch point, the branch edits a note, and the result is protected. Tests `:415` and `:475` cover it too. |
| (3) Gate re-grades on `labeled`, fails on `[skip ci]` (red team 2 S1, S2) | **Holds** | `review-gate.yml:43` has `labeled` among the `pull_request_target` types. The grade step reads the head message into a file and checks it against `[skip ci]`, `[ci skip]`, `[no ci]`, `[skip actions]`, `[actions skip]` and `skip-checks: true`, case ignored. If the message can't be read, it fails closed. The step "fail on a skip instruction" exits 1. The merge rule (re-run the checker, or read the check run at the current head SHA, never trust the label alone) is written in the file header and in `1-change.md:76`. As the fix report says, none of this can be tested on GitHub until the first pull request after the merge. |

## Owner answers (card HAG-73, read from `tasks.json`)

- **E0.2-1**, "Approve, and also run cargo-audit": **met.** `CARGO_AUDIT_VERSION: "0.23.0"` (`rust.yml:49`) is installed with `cargo install --locked` and run as `cargo-audit audit --deny warnings` (`:196`). It runs in its own job, which builds nothing, once per workspace. On `d3e46a1` the job `cargo audit (core)` ran its `cargo audit` step and succeeded.
- **E0.2-2**, "Add the rule": **met, with one gap.** M10 is in the list, in the checker and in the tests, but see B1.
- **E0.2-3** has an owner answer (option 0, defer). That doesn't change this verdict.

## CI on `d3e46a1`

Green. Checked through the GitHub API (actions runs for that head SHA): `flutter`, `policy`, `supply-chain` and `rust` (pull_request) all `completed / success`, and `rust` ran `find workspaces`, `rust (core)` and `cargo audit (core)`, all successful. The check-runs and status endpoints were refused to the token, so I read workflow runs instead. The review gate itself doesn't run before the merge (`pull_request_target` uses `main`'s copy).

## Tests

`python3 tools/test_protected_paths.py`: 64 tests, OK. `tools/test_spdx_headers.py`: OK.

## My bypass attempts (10 cases, script not committed)

| # | Attempt | Rule | Result |
|---|---|---|---|
| 1 | `.clinerules/rules.md`, `.kiro/steering/x.md`, `.roo/rules/x.md`, `.amazonq/rules/x.md`, `.continue/rules/x.md`, `.junie/guidelines.md` say "read docs/research/host-app-trust.md"; then the note is edited | M8 → M10 | **Light: bypass (B1)** |
| 2 | `tools/x.py`: `Path("core") / "README.md"`; then `core/README.md` is edited | M10 | **Light, with no warning (S1)**. The same pointer wrongly protects the root `README.md` instead. |
| 3 | `host%2Dapp-trust.md`, `host-app-trust.md`, `"host-app" + "-trust.md"` | M10 | Light. These are deliberate obfuscation, which no text scan stops. The pointer file is protected, so planting one takes a heavy review that would see it. Not a finding. |
| 4 | Mixed-case symlinked folder followed by `..` | M5 | Protected |
| 5 | A folder link added on the base tip only | M5 | Protected |
| 6 | `docs/research/qwen-code.md`, `.claude-x.md`, `Ab-c.md`, `a-b.md ` (trailing space) | M8, M9 | Protected |
| 7 | `docs/research/llms-full.md`, `kiro-steering.md`, `opencode-rules.md`, `junie-guidelines.md` | M8, M9 | Light. No tool reads these names from `docs/research/`, so this isn't a bypass. |
| 8 | `research/host-app-trust` without `.md`, in a TOML file | M10 | Protected |

## Findings

### B1 (blocker): agent rule folders that M8 doesn't list are not pointer files

M10 counts a Markdown file as a pointer only if M8 calls it an agent instruction file (`is_pointer_file`, `tools/protected_paths.py:432`). M8 (b) names only the folders `.claude`, `.cursor`, `.github`, `.codex`, `.gemini`, `.windsurf` and `.vscode`. M8 (a) and (c) look only at the file name. So a Markdown rules file in the folder of a tool that reads every file there is not a pointer file, and a note it names stays light. Cline's `.clinerules/` folder is one example; Cline is already in M8's prefix list. Kiro (`.kiro/steering/`), Roo (`.roo/rules/`), Amazon Q (`.amazonq/rules/`), Continue (`.continue/rules/`) and Junie (`.junie/guidelines.md`) are others. Attempt 1 reproduces it for all six folders.

This is the very case the owner was asked about in E0.2-2, with a different file name. The owner chose: "A note any agent file or config points at becomes protected automatically." Nothing in today's tree triggers it (no such folder exists). The file that adds such a folder gets a heavy review. But nothing in that review would make the reviewer extend M8, so every later edit of the note would be graded light.

Possible fixes, for the fixer to pick and record:
- Fail closed in M10: count any file under a folder whose name starts with `.` as a pointer file. This only makes more paths protected.
- Add these folders to M8 (b). M8 already says "a new agent instruction name that none of these prefixes covers is added here". This needs a test per folder.

The first option doesn't depend on keeping the list of tools up to date.

### S1 (should fix): a nested README named by joined path parts is missed, without a warning

`Path("core") / "README.md"` (or `os.path.join("core", "README.md")`) in a code file leaves `core/README.md` light. Each run of path characters is resolved on its own. The run `readme.md` resolves to the root `README.md`, not to `core/README.md`. A research note named this way is caught by the bare-name rule, but a README isn't. The loose-mention warning needs `core/readme` written as one run, so it stays silent too. This is ordinary code, not obfuscation. A fail-closed fix: if a pointer holds a run `readme.md` and also a run equal to the README's folder name, it names that README, or at least warns.

### Nits

- `review-gate.yml`: when the head message skips CI, the label step can still add `light`, while the run fails. The merge rule (read the check run, not the label) covers this. A comment saying so next to the label step would help.

## Not following chains through Markdown: accepted

The fix report says that following imports through Markdown docs (5 hops) would protect every research note and every README, through `CLAUDE.md` → `docs/implementation-plan.md` and the ADRs. That would empty the safe list the owner approved in E0.1-14. I accept this choice. One-hop M10 catches direct literal pointers in every form the tests and my attempts tried: relative paths, tails, URLs, escaped separators, case variants, bare note names, and files on the base tip or added in the change. The exceptions are B1 and S1, which concern which files count as pointers and how joined path parts are read; neither is about chains. Folder and glob references being skipped is accepted for the same reason. God should decide whether to ask the owner about chains, as the fix report suggests.

## Other fix-report rows

I spot-checked review 2 S1 (`cargo deny` runs right after its install, before fmt, clippy and test), S2 (iOS is described as an agent choice), N1 (`.md` is added only to runs with a folder) and N2 (rustfmt and clippy configs are in the path filter), and red team 2 N1 (`sparse-checkout: "!/*"`). All match the report.

## Merge

Not merged. The dispatch allows a merge only on PASS. E0.2-3 has an answer (option 0, defer), so once B1 is fixed and a check passes, the merge can go ahead without asking the owner again.
