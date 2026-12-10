# Marker pass: review 1 (second independent review)

- **Pull request:** #5, branch `marker-pass`, tip `0a48507`, from `main` `21b1845`.
- **Verdict: FAIL.** One required fix (F-1, one line in `docs/owner-queue.md`). Every other check passes.

## Checks

| # | Check | Result | How it was checked |
|---|---|---|---|
| 1 | Every removed marker names a row now in the binding table | PASS | At `21b1845`, `docs/decisions.md` has rows D-001 to D-047 in its one table, each approved, and the "Batch 1: approved" section (line 57 on) says all 27 batch rows are in it; no row is left as proposed. Every D-id that lost a marker in the diff is one of D-003, D-008, D-011, D-012, D-015, D-016, D-019, D-020, D-032 to D-034, D-036, D-037, D-039 to D-047. All are in the table. No file cites a row above D-047. |
| 2 | Change record is complete | PASS | The lines changed in `git diff -U0 21b1845 0a48507` (outside `docs/reviews/`) are exactly the 154 `file:line` entries in `0-change.md`. Every hunk keeps its line count. |
| 3 | No meaning changed beyond dropping the marker | FAIL, one line | Word diff read in full for all 14 files. Apart from F-1 below, each change removes "proposed", ", pending owner approval", the "*Agent text, following proposed D-044:*" label, or the "binds only once the owner approves" sentence, or says the row was approved on HAG-79. The label removals match D-008 in the table, which now says "ML-DSA-87 keeps a registered algorithm id and is not built". ADR-0031:46 used to say D-008 as the table stated it (ML-DSA-87 where size forces it) binds. It now says D-008 was approved on HAG-79, which matches the table. ADR-0034:13 now says "now removed", which matches the D-012 row (*Removed.*). |
| 4 | No marker left for a binding row | PASS | `git grep -i` at `0a48507` for `proposed D-`, `pending owner`, `D-0xx`, `proposed batch`, `proposed row`, `not yet approved` finds no row marker outside `docs/reviews/` and `docs/decisions.md`. Remaining "agent text" hits (ADR-0050:67, `owner-queue.md:414`, `threat-model.md:636`) label agent readings, not rows. The other "proposed" hits are ADR statuses, stop condition 3, or history in research notes and ADRs. |
| 5 | ADR-0030 to ADR-0037 still Proposed, Decision sections match `architecture.md` word for word | PASS | The Status lines (line 3) are not touched and all eight still say Proposed. A script took each Decision section and searched for it as one block in `architecture.md`, after rewriting links to the ADR folder's relative form (`research/` becomes `../research/`). All eight match. ADR-0032 joins two sections with the line "What each holds and learns:", and each part matches. The results are the same at `21b1845`. The only ADR line removed is line 7, which sits above `## Context`. |
| 6 | `CLAUDE.md` rules not weakened | PASS | Line 14 now says a row binds once it is in the table, and that a doc citing a row not in the table means stop and ask (stop condition 10). With no proposed rows left, the old "proposed row against table" case reduces to that, and stop condition 3 still covers any future proposed change. Lines 18, 19, 25 and 26 keep every rule and only lose the markers. |
| 7 | Owner-queue history kept | PASS, apart from F-1 | Questions, options and owner answers are not changed. Only "Effect" lines and the line-130 note change, adding "(approved on HAG-79)" or "approval batch 1". The quoted text is kept, including "Approve as proposed" (line 1202) and "ADR-0030 to ADR-0037 stay Proposed until…". |
| 8 | No absolute local paths or machine names added | PASS | No added line contains a home-directory path or an account name. |

## Findings

**F-1 (required): `docs/owner-queue.md:130` now contradicts itself.** The line now reads: "the batch in `decisions.md`, approved on HAG-79, words D-003 limit (3) as … Approving that row would settle (c); until then it stays open." Line 131 still lists "(c)" under "Still open". The pass reworded the first clause to say the row is approved but kept the conditional, so the entry now says the condition was met and that (c) is still open. That changes the meaning beyond dropping a marker. A marker pass should not decide that (c) is closed either: closing (c) means marking an owner-queue entry answered, and the owner has not confirmed it.

Suggested fix, following the way line 131 handles (d): keep the history and leave the decision to the owner. For example: "**Docs sync 1 on (c):** approval batch 1 (HAG-79) put D-003 limit (3) in the `decisions.md` table as "banned per pseudonym by the app", following HAG-29 (…, ADR-0051), and `architecture.md` names the app ban. Whether that settles (c) is for the owner to confirm; no answer is assumed here." Then update the `0-change.md` row for `owner-queue.md:130`.

## Not in scope (no action on this PR)

- `docs/implementation-plan.md:15` still says "Web is built and tested on the same schedule". The "Batch 1: approved" section of `decisions.md` says this phrase was dropped from D-016 because no owner answer gave it. The line carries no marker and was there before this PR. It is noted for a later docs pass.
