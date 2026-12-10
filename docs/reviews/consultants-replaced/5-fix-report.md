# Consultants replaced (HAG-82): fix report 5

- **Fixes:** [check 4](4-check.md) blocker: `star_paths` compared escaped `show()` output, so `.claude/ſkills/crypto-redteam/SKILL.md` (U+017F) graded protected with no star gate and, on a case-insensitive checkout, could overwrite the real skill file.
- **Fix by class**, as the orchestrator directed:

| Part | Fix | Where |
|---|---|---|
| (1) Policy check refuses non-ASCII paths, repo-wide | M11 in the checker: any path in the change with a byte above 0x7F is banned, removals included. The plain-git M11 job does the same: with `core.quotePath=true` forced, git writes such a byte as an octal escape `\200` to `\377`, and the awk script fails on it before the delete skip | `tools/protected_paths.py` `m11_reason`; `.github/workflows/policy.yml` job "allowed tree entries (M11)"; rule text in `.github/protected-paths` M11 |
| (2) Star gates decided on raw bytes, fail closed | `star_paths()` now takes the raw path bytes. A path with any byte outside printable ASCII needs the star gates; otherwise the ASCII-lowered bytes are compared with `.claude/skills/crypto-redteam/` | `tools/protected_paths.py` `STAR_PATH_PREFIX`, `star_paths` |
| Tests | U+017F, U+212A (Kelvin K), fullwidth `ｓｋｉｌｌｓ` and a zero-width joiner: each is banned by the checker and by the plain-git job, and needs the star gates. An unrelated non-ASCII path (`docs/café.md`) is banned and starred. Removing a non-ASCII path is refused by both | `tools/test_protected_paths.py` (`test_lookalike_skill_paths_fail_closed`, `test_any_non_ascii_path_refused_and_starred`, `test_removing_non_ascii_path_refused`, `test_non_ascii_paths_refused_by_both`, `test_non_ascii_delete_refused_by_job`) |

## Checks

- `python3 -m unittest test_protected_paths test_spdx_headers test_pre_commit` (from `tools/`): Ran 166 tests, OK.

## One consequence to decide

The repo already holds one non-ASCII path: `docs/archive/Umbra — Implementation Plan (v0, 2026-12-08).md` (an em dash, U+2014). Under this rule no PR may edit, rename or remove it without an owner exception. Options: (a) leave it frozen; (b) allow removals of non-ASCII paths (a removal cannot write look-alike content) so it can be renamed to ASCII once; (c) a one-time owner exception for a rename PR.
