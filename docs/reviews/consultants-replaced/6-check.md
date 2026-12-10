# Consultants replaced (HAG-82): check 6

- **Checked:** PR #10, branch `consultants-replaced`, fix range `2d20c2d..08655fe` (`479fca9` check 4 report, `61b23cd` fix, `08655fe` merge of PR #14). Read against [4-check.md](4-check.md) and [5-fix-report.md](5-fix-report.md).
- **Before this:** PR #14 (`5ffd387`) was a pure rename (one rename at 100% similarity, em dash to hyphen, nothing else) with all 4 required checks green. It merged as `cd49f78`, "chore(merge): archive file renamed to ASCII (#14)".
- **Verdict: FAIL.** The fix itself is sound: check 4's B1 is closed, and I found no bypass. But two of the 4 required checks fail on the tip, and they cannot pass while `08655fe` is in the branch (B1 below). Not merged.

## Blocking

**B1. The branch's own new rule refuses its merge of PR #14, so PR #10 can never go green as it stands.**
- Where: `.github/workflows/policy.yml:167-177` (job "allowed tree entries (M11)") and `tools/protected_paths.py:123-128` (`m11_reason`), applied to merge commit `08655fe`.
- Both checks look at every commit in `merge-base..head`, and diff each merge against each of its parents (`-m`). Diffed against its first parent `61b23cd`, `08655fe` removes `docs/archive/Umbra \342\200\224 Implementation Plan (v0, 2026-12-08).md`. The fix refuses non-ASCII paths, removals included, so both checks fail.
- CI: I edited the PR body to rerun the checks. Both checks fail again (runs 148939365682 and 148939365210, started 2026-12-10T06:03:58Z). Their logs name the em dash path at `08655fe` and at `5ffd387`. Those runs still used the old base `1561bc3`, because GitHub did not update the PR's base after the edit.
- Locally, against the new main `cd49f78`: `merge-base` is `5ffd387`, so `5ffd387` leaves the range. `08655fe` is still in the range, and both the job's script and `protected_paths.py --base cd49f78 --head 08655fe` still refuse it. The checker reports "Banned: docs/archive/Umbra \xe2\x80\x94 ...".
- Pushing more commits does not help, because `08655fe` stays in the range. The fix is for the implementer or the orchestrator to choose (I made no change to the work):
  1. Rebuild the branch from `61b23cd` and merge `origin/main` (`cd49f78`) into it. **This does not work.** I built that merge locally without pushing it (`git merge-tree` and `commit-tree`). The job's script refuses it in the same way: diffed against `61b23cd`, it removes the em dash path.
  2. Rebase the branch's own commits onto `cd49f78`, so that no commit in the range touches the em dash path. This needs a force push to `consultants-replaced`. That branch is not protected, but the push rewrites a shared branch. Ask before doing it.
  3. Allow the removal of non-ASCII paths, option (b) in [5-fix-report.md](5-fix-report.md). A removal cannot write look-alike content to disk. It changes the rule that the fix just set, so it needs the owner's answer or a review of its own.
  4. Have the checks skip the diff of a merge commit against a parent that is already in the base. That changes a protected check and needs its own review.

  Recommendation: option 2. It changes no rule.

## The fix range against check 4 and fix report 5

| Item | Status |
|---|---|
| Non-ASCII paths refused by the checker, for adds, renames and removals | Met. `tools/protected_paths.py:123` checks for any byte above 0x7F before the `new is None` early return, so removals are refused too. A rename is a removal plus an add (`--no-renames`), so both paths are seen |
| The same refusal in the plain-git job | Met. `policy.yml:168` forces `core.quotePath=true`, and `:176` refuses an octal escape `\2xx` or `\3xx` before the delete skip on `:177`. With quotePath on, git quotes every byte above 0x7F as `\200`-`\377` |
| `star_paths()` fails closed for any byte outside printable ASCII | Met. `tools/protected_paths.py:187` checks the raw bytes (`0x20 <= b <= 0x7E`), then compares the ASCII-lowered bytes to `b".claude/skills/crypto-redteam/"`. `check()` passes `sorted(seen)`, the raw paths, not `show()` output |
| Tests for U+017F, U+212A, fullwidth letters and ZWJ (zero-width joiner) | Met. `tools/test_protected_paths.py` `test_lookalike_skill_paths_fail_closed` (checker: grade, star, banned) and `test_non_ascii_paths_refused_by_both` (checker, command line, job). Removals: `test_removing_non_ascii_path_refused` and `test_non_ascii_delete_refused_by_job`. CI on `08655fe`: 10 + 107 + 49 = 166 tests, OK |
| Nothing else weakened since check 4 | Met. `git diff 2d20c2d..08655fe` touches only `.github/protected-paths` (M11 text), `policy.yml` (the M11 job), `tools/protected_paths.py` (`m11_reason`, `star_paths`), its tests, the two review files and the PR #14 rename. No rule was relaxed; the only change in behaviour is more refusals |

## My own bypass attempts (scratch repo, checker and job script from `08655fe`)

| Path | Checker | Job | Result |
|---|---|---|---|
| `docs_a\303\251.md`: real backslashes and digits, all ASCII, written to look like git's octal escape | not banned; not starred (printable ASCII); protected | **refused**: git quotes `\` as `\\`, and the regex still matches `\303` | No bypass. It fails closed. N1 |
| `.claude/skills/crypto-redteam/<TAB>SKILL.md` | starred (control byte); M6; protected | passes (tab is ASCII, quoted as `\t`) | No bypass. It is a different file on every file system, and the star gates still apply |
| `.claude/skills/crypto-redteam<0x01>/SKILL.md`, `ctl<0x01>name.md`, `docs_tab<0x7F>.md` | starred; M6; protected | passes (`\001`, `\177` are not in `\2xx`/`\3xx`) | No bypass. They name no protected file, and the checker fails closed |

A control byte cannot be used to alias the skill folder: neither APFS nor ext4 folds or drops it. The checker's star rule covers these paths anyway.

## Notes (not blocking)

- **N1.** The job and the checker disagree on an ASCII path that has a backslash followed by `2` or `3` and two octal digits. The job refuses it and the checker does not. The error is on the safe side (a false refusal). It could be closed by matching `(^|[^\\])(\\\\)*\\[23][0-7][0-7]` in the awk script. Optional.
- **N2.** The checker's headline `M11_ERROR` (`tools/protected_paths.py:98`) still lists only modes and `.gitmodules`/`.gitattributes`. The per-path reason does say "non-ASCII paths are refused", and the job's error message was updated (`policy.yml:186`). Adding the same clause to `M11_ERROR` would match them.
