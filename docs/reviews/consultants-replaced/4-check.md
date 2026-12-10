# Consultants replaced (HAG-82): check 4

- **Checked:** PR #10, branch `consultants-replaced`, fix range `fce5151..c86f842`, plus the later tip commit `2d20c2d` (comment-period answer). Read against [1-review.md](1-review.md), [1-redteam.md](1-redteam.md), [2-fix-report.md](2-fix-report.md), [3-owner-answers.md](3-owner-answers.md) and hive card HAG-82 (answers loaded from the card JSON, not retyped).
- **Verdict: FAIL.** Every earlier blocker and should-fix is fixed, and the approval quotes are exact. One new blocking finding: `star_paths()` can be bypassed with a Unicode path that macOS treats as the skill's own folder (B1). Not merged.
- All four required checks are green on `2d20c2d`. From `tools/`: `python3 -m unittest test_protected_paths test_spdx_headers test_pre_commit` ran 161 tests, exit 0.

## Blocking

**B1. A Unicode lookalike path edits the crypto red-team skill without the star gates.**
- Where: `tools/protected_paths.py:174` (`star_paths`), tests `tools/test_protected_paths.py:149-160`.
- `star_paths()` tests `r["path"].casefold().startswith(".claude/skills/crypto-redteam/")`. `r["path"]` is the output of `show()`, which turns every non-ASCII byte into `\xNN`. So the casefold only ever sees ASCII.
- macOS volumes (APFS) are case-insensitive by default, and their case matching folds more than ASCII. `ſ` (U+017F, long s) folds to `s`. On this machine, `cat ſkills/crypto-redteam/SKILL.md` opens `skills/crypto-redteam/SKILL.md`.
- Proof (scratch repo, checker from the tip of this branch):
  1. Base commit: `.github/protected-paths` from this branch, plus `.claude/skills/crypto-redteam/SKILL.md` = "REAL SKILL".
  2. PR commit: adds only `.claude/ſkills/crypto-redteam/SKILL.md` = "WEAKENED SKILL".
  3. `check()` returns grade `protected`, `star_paths` `[]`. The only reason given is M6 (non-ASCII byte), so the text and Markdown reports print no "star gates REQUIRED" line.
  4. `git clone` on this Mac warns that the paths collided and writes the PR's blob over the real path: `.claude/skills/crypto-redteam/SKILL.md` reads "WEAKENED SKILL". Any agent on macOS that loads the skill loads the weakened text.
- Effect: such a change gets the protected-path review (red-team check and a second review). It does not get the ★ gates that `CLAUDE.md:48` and D-048 require ("Yes, treat skill changes as high-risk"). The owner's rule can be dodged by a path trick, and the tests do not cover it. They test only ASCII case (`Crypto-RedTeam`).
- Fix (for the implementer): match on the raw path bytes, not on `show()`, and fail closed. For example, decode as UTF-8 (on error, flag), apply NFD then casefold, drop default-ignorable code points, and compare to the prefix. Also flag any non-ASCII path whose first segment folds to `.claude`. Add tests for `ſkills`, a Kelvin sign `K` in `SKILL.md`, an NFD form, and a zero-width character in `crypto-redteam`.

## Other path tricks probed (scratch repo, crafted trees)

| Path | `star_paths` | Can it reach a checkout? |
|---|---|---|
| `.CLAUDE/SKILLS/CRYPTO-REDTEAM/SKILL.md` | flagged | yes; covered by casefold |
| `.claude/./skills/crypto-redteam/SKILL.md`, `x/../.claude/skills/crypto-redteam/SKILL.md` | not flagged | no: `git fsck --strict` reports hasDot/hasDotdot, and git refuses `.` and `..` path parts on checkout |
| `crypto-red<U+200C>team`, `crypto-redteam.`, `crypto-redteam ` (trailing space), `CRYPTO~1`, backslash separators | not flagged | not on APFS: tested, the zero-width name is a different folder. They alias only on HFS+ (ignorable code points) or Windows (trailing dot or space, 8.3 names). Every one stays `protected` (M6 or M8). The B1 fix should cover them too |
| fullwidth `ｃrypto-redteam` | not flagged | no alias on APFS; a separate folder |

Renames cannot dodge the check: paths come from `git diff --no-renames` for each commit and for the net diff (`tools/protected_paths.py:344-347`), so a deleted old path is flagged.

## Earlier findings: all fixed

| Finding | Status at tip |
|---|---|
| Review B1, red team B1 (skill picked, folder missing, wording not approved) | Fixed. Item 2 reads "with crypto expertise from a Claude Skill or an agent specialised in crypto red-teaming" (`docs/decisions.md:56`, `CLAUDE.md:47`, plan `:317`, `tools/protected_paths.py:159-165`). PR #11 has merged, so the skill path in `CLAUDE.md:48` resolves. No "awaits owner approval" or *Agent text* marker is left in `CLAUDE.md`, `docs/decisions.md` or the plan |
| Red team B2 (E0.9 and E10.1 cycle) | Fixed. Plan `:88` drops H4 from E0.9's dependencies, and its deliverable is the spec plus the plan for the formal models. D-048, `CLAUDE.md:47` and plan `:317` say the E10.1 models gate acceptance of the E0.9 ADRs and of anything built on them |
| S1 (H2-1) | Fixed, `docs/owner-queue.md:155` |
| S2, N1 (ADR-0080) | Fixed, dated note at `docs/adr/0080-stand-in-merge-gates.md:28` |
| S3 (ADR-0030 to 0038) | Fixed, dated note on line 3 of each |
| S4 (new stop trigger) | Fixed. Now approved wording, `CLAUDE.md:101` "(approved on HAG-82)" |
| S5, N6 (H11) | Fixed. "From H5 onward", plan `:67` |
| Nit (next ADR number) | Fixed, `docs/adr/README.md:9` "0081" |
| N2 (launch vs M3) | Fixed, "(H5; runs before M3, D-023)" in `CLAUDE.md:47` and plan `:317` |
| N3 (skill edits) | Asked and answered. See the next section |
| N4 | Fixed. "independent agent review" is named in `CLAUDE.md:47` |
| N5 (comment period) | Asked and answered. See the next section |

## Owner answers, checked against card HAG-82

- **Wording approval.** The card has "Approve the wording" with answeredAt `2026-12-10T05:22:41.208Z`. D-023 (`docs/decisions.md:31`), D-029 (`:37`) and D-048 (`:56`) each quote "Approve the wording", 2026-12-10T05:22:41Z. The quote is exact.
- **Skill sentence.** The card's question is "Should changes to the crypto red-team skill itself get the full high-risk review?" and the answer is "Yes, treat skill changes as high-risk". Both appear word for word in D-048's Why column and in `CLAUDE.md:48`. The rule text, "Any change to the crypto red-team skill (`.claude/skills/crypto-redteam/`) gets the ★ gates", matches the answer.
- **Comment period.** The dispatch expected this question to stay open. The card shows it was answered after the fix range: the reworded question was answered "No fixed wait" (chosen option 2, detail "approve once our checks pass; fix later comments as they come", answeredAt `2026-12-10T05:25:53.378Z`). Commit `2d20c2d` records that answer:
  - D-048 adds "Check (4) has no fixed comment period: approve once our checks pass; fix later comments as they come." The second half is the option detail, word for word. "no fixed comment period" restates the label "No fixed wait".
  - `CLAUDE.md:47` adds "with no fixed wait (HAG-82)".
  - HAG82-1 moves to "Answered" (`docs/owner-queue.md:212`), with the question and chosen option quoted.

  Because the owner did answer, I checked that the answer was recorded faithfully. I did not require the question to stay open. It is faithful. Note: plan `:317` does not repeat "no fixed wait". That is not a contradiction, because D-048 binds.

## No weakening found

- The ★ gate of 3 independent red teams without the implementer's notes is unchanged (`CLAUDE.md:46`). The protected-path red-team check and second review are unchanged (`CLAUDE.md:43-44`).
- H5 is kept: D-048 keeps it, D-023 keeps "External audits gate the MVP", and the H5 plan row is unchanged.
- Non-negotiables: the PR's diff to `CLAUDE.md` touches only the ★ merge policy, the new skill bullet and stop condition 9. The non-negotiables section is untouched.
- Outside B1, the checker's grading logic is unchanged. `star_paths` only adds a list and report lines.
