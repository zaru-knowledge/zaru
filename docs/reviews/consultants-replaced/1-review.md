# Consultants replaced (HAG-82): second review

- **Reviewed:** PR #10, branch `consultants-replaced`, tip `fce5151` (base `b9f8e79`), against the change record `0-change.md` and hive card HAG-82.
- **Verdict: FAIL.** One blocking finding (B1). Quotes are exact, the D-023 and D-029 edits match the owner's answer, and tests pass. Five should-fix items and one older nit follow.

## What was checked

1. **Quotes, by script.** The card's two answers, the chosen option, the note, the second question's heading and items 1 to 4 were loaded from the card JSON. Each was then looked up as a substring of `docs/decisions.md`, `0-change.md` and `docs/owner-queue.md`. All eight quotes in D-048 (`docs/decisions.md:56`) match the card byte for byte. The owner-queue fragment (`docs/owner-queue.md:185`) also matches. Item 4 in `0-change.md:7` drops "openly", but it is not set out as a quote.
2. **Consultant references.** I ran `git grep -i consultant` at the tip, leaving out `docs/reviews/` and `docs/research/`, and sorted each hit into one of four groups: changed by this PR, a dated or quoted record of history, covered by a note, or still live and not covered. The live, uncovered hits are S1 to S3.
3. **D-023 and D-029.** I compared both to the answer.
   - D-023 (`docs/decisions.md:31`) swaps retained consultants for the D-048 review. That follows "We don't need to hire other specialists right now". It keeps "External audits gate the MVP", which is at least as strict as the answer's "outside audit before production launch".
   - D-029 (`docs/decisions.md:37`) only changes who reviews, from "consultant review" to "the D-048 review", in its two places. No other word of either row changed (word diff).
   - Both rows cite HAG-82 in their Why column. Nothing beyond the answer was found in either row.
4. **Tests and scans at the tip.**
   - `sh tools/test-commit-msg.sh`: all passed.
   - `python3 tools/git-hooks/pre-commit --range main HEAD`: "checked 2 commit(s): clean", exit 0.
   - `python3 -m unittest test_protected_paths test_spdx_headers test_pre_commit` (from `tools/`): 159 tests, OK, exit 0. The error lines in its output come from negative tests that expect them.
   - No test pins the `STAR_GATES` wording (`grep` in `tools/`). The changed string at `tools/protected_paths.py:159-164` is still a valid tuple-wrapped string.

## Blocking

**B1. A binding row picks one of the owner's two options and points to a folder that does not exist.**
- Where: `docs/decisions.md:56` (D-048, item 2), `CLAUDE.md:47`, `docs/implementation-plan.md:317`, `tools/protected_paths.py:162`.
- The owner's note: "find either a Claude Skill or spin up an agent specifically for Crypto expertise and red-hatting". The PR writes only the first option into binding text: "the red team loads the crypto red-team skill (`.claude/skills/crypto-redteam/`)".
- Three problems:
  1. **It is a choice between designs, which agents may not make** (`CLAUDE.md` "Always ask"; D-028). The row admits it by marking "Naming the skill's folder" as *agent text*. But `docs/decisions.md:66` shows that *agent text* enters the binding table only once the owner approves it (HAG-79). D-048 has no such approval, and `CLAUDE.md` "After the answer" says a lasting rule is *proposed* for `decisions.md`.
  2. **The folder is missing.** `.claude/skills/` is not on `main` or on this branch. It exists only on the unmerged remote branch `crypto-redteam-skill`. If PR #10 merges first, `CLAUDE.md:47` requires every ★ merge to load a skill that is not in the repo.
  3. **It narrows the answer.** A dedicated crypto agent, which the owner also allowed, would not meet the text as written.
- Fix: choose one.
  - (a) Reword item 2 in all four places to the owner's either/or, with no path. For example: "the red team brings crypto expertise from a Claude skill or a dedicated agent (owner's note)". The four items and the audit sentence then all come from the card, and the *agent text* label can go.
  - (b) Keep the skill and get the owner to approve D-048's wording first. Merge after the skill PR so the path resolves.

## Should fix

- **S1. Owner-queue H2-1 still recommends asking the H4 consultant** (`docs/owner-queue.md:154`). The entry is open, and that advice can no longer be followed. Add a dated status line, as H4-1 (`:166`) and H4-2 (`:185`) got.
- **S2. Accepted ADR-0080 still says consultant sign-off is unchanged** (`docs/adr/0080-stand-in-merge-gates.md:28`). It reads "The ★ requirements in `CLAUDE.md` (… and consultant sign-off) are unchanged." Add the same dated note that ADR-0023, 0039 and 0054 got. `0-change.md:18` does not list ADR-0080.
- **S3. The status lines of ADR-0030 to 0038 still say "the consultants have reviewed it"** (`docs/adr/0030-…md:3` to `0038-…md:3`). D-029 as changed and `docs/adr/README.md:56` already govern them, so nothing is wrong in substance. But someone reading only the record sees the old condition. Add a note to each, or point at them in `0-change.md:18`.
- **S4. `CLAUDE.md:100` adds a new stop trigger** ("outside comment on the published spec (D-048) disputes it") that no answer gave. It is a fair stand-in for the removed consultant trigger, and it errs toward stopping. Still, mark it as agent text in `0-change.md:38` so the owner sees it.
- **S5. H11's timing is left hanging.** `docs/implementation-plan.md:67` keeps "From H4 onward", while H4 (`:60`) is now "None now". Reword it, for example to "As raised" or "From H5 onward".

## Nit, older than this PR

- `docs/adr/README.md:9` says "Next number: 0080", but ADR-0080 exists (`:119`). This was on `main` before this PR.
