# Marker pass: check 3 (fix 2 against review 1 and red team 1)

- **Pull request:** #5, branch `marker-pass`, tip `2f4fb49`. Diff checked: `0a48507..2f4fb49`, against [1-review.md](1-review.md) and [1-redteam.md](1-redteam.md) as mapped in [2-fix-report.md](2-fix-report.md).
- **Verdict: FAIL.** One required fix: `docs/owner-queue.md:17` still says E0.6-26 "stays open for (c) and (d)", which contradicts the fixed lines 19, 130, 131 and 1063. Every other item passes. The PR is not merged.

## Closing (c) rests on D-003

| Check | Result | Evidence |
|---|---|---|
| The entry said beforehand that approving D-003 (3) settles (c) | PASS | The sentence "Approving that row would settle (c); until then it stays open." was added in `4c5370c` (2026-12-09T23:42:22Z) and reached `main` with merge `4634761` (2026-12-10T00:11:28Z). It is at `docs/owner-queue.md:130` on `main` `21b1845`. |
| The owner approved D-003 on HAG-79 | PASS | Hive tasks.json, card HAG-79, third question: answer "Approve all 27", `chosen` [0], answered 2026-12-10T01:34:43Z, after the merge above. The fourth question ("server blind, phone app shows the data", 01:35:47Z) adds plain-words sentences and does not touch limit (3). |
| Binding D-003 (3) at `main` says it | PASS | `docs/decisions.md:11` at `21b1845`: "(3) Abuse can only be rate-limited anonymously or banned per pseudonym by the app, never blocked by identity", with the source "Limit 3 "by the app": HAG-29 (ADR-0051)" and "Approved on HAG-79 ("Approve all 27", 2026-12-10T01:34:43Z)". |

So closing (c) follows the entry's own stated condition, which was written before the approval; it is not a new agent reading.

## Fix items

| Finding | Result | Where |
|---|---|---|
| Review F-1 / red team B-1 | PASS | `docs/owner-queue.md:130` now says the condition is met and (c) is settled; `:131` lists only (d) under "Still open". |
| Knock-on lines | PASS for the two named, FAIL overall | `:19` and `:1063` now say (c) was settled on HAG-79. `:17` was missed (finding C-1). |
| Review "not in scope": plan line 15 | PASS | `docs/implementation-plan.md:15` drops "built and tested on the same schedule"; the rest of the line is kept. |
| N-1 | PASS | `docs/research/plan-simplification.md:43`: "D-016 is in the `decisions.md` table, approved on HAG-79." |
| N-2 | PASS | `docs/owner-queue.md:470` and `:509` say "now in the table"; the dated record is kept. |
| N-3 | PASS | `docs/owner-queue.md:1204`: "approved on HAG-58; entered in the `decisions.md` table with approval batch 1". |
| N-4 | PASS | `docs/reviews/marker-pass/0-change.md:6` names the ADR-0032:39 exception. |
| N-5 | PASS | `CLAUDE.md:18` cites D-010; `docs/decisions.md:18` (D-010) says "TLS stays only as hygiene". |
| Hygiene | PASS | No absolute local path or account name on any line changed in `0a48507..2f4fb49`. No owner quote changed. |

## Findings

**C-1 (required): `docs/owner-queue.md:17` still calls (c) open.** The intro paragraph says: "E0.6-26 has answers for parts (a) and (b) and stays open for (c) and (d)." Two lines below, `:19` says "(part (c) was settled when D-003 was approved on HAG-79)", and `:130`/`:131` say (c) is settled and only (d) is open. This is the same contradiction F-1 and B-1 failed on, moved to the summary line. The fix report's "two other lines still called (c) open" missed it.

Suggested fix: "E0.6-26 has answers for parts (a) and (b), part (c) was settled when D-003 was approved on HAG-79, and it stays open for (d)." Add the line to `2-fix-report.md` or the next fix report.

## Notes (non-blocking)

- `docs/adr/0051-bans-belong-to-the-app-only.md:33` ("Entry E0.6-26 (c) … stays open") and `docs/adr/0071-delete-levels-chosen-by-the-developer.md:65` ("Parts (c) and (d) of E0.6-26 stay open") are Accepted ADRs, records of an owner answer at a date, so they can stand as history. ADR-0051:33 reads as a present-tense status, though; the fixer may add "(settled later when D-003 was approved on HAG-79)" in the same pass.
