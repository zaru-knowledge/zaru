# Marker pass: fix report 2

- **Pull request:** #5, branch `marker-pass`. Fixes [review 1](1-review.md) and [red team 1](1-redteam.md), both FAIL on the same line, run on `0a48507`.
- **Base of this fix:** both review commits merged (`chore(merge): mp-review`, `chore(merge): mp-redteam`), then one fix commit.
- **Decision on review F-1 / red team B-1:** close (c), red team option 1, as the orchestrator directed. The entry itself said approving the D-003 row would settle (c), and the owner approved D-003 on HAG-79.

| Finding | Fix | Line |
|---|---|---|
| Review F-1, red team B-1: `owner-queue.md:130` says the row is approved and that (c) stays open | Now says the entry's condition is met: the owner approved D-003 on HAG-79 ("Approve all 27"), so (c) is settled and the app may ban by per-app pseudonym. (c) is dropped from "Still open" | `docs/owner-queue.md:130`, `:131` |
| Same finding, knock-on | Two other lines still called (c) open: the "Most urgent" line and the note under the HAG-29 answer. Both now say (c) was settled on HAG-79 | `docs/owner-queue.md:19`, `:1063` |
| Review "not in scope" / orchestrator item 2: plan still says "Web is built and tested on the same schedule" | Phrase dropped, as it was dropped from D-016 on HAG-79. The line keeps "released only with signed bundles (E12.11, M4; ADR-0078)" | `docs/implementation-plan.md:15` |
| Red team N-1: research note still says "proposed D-016" | Now "D-016 is in the `decisions.md` table, approved on HAG-79." | `docs/research/plan-simplification.md:43` |
| Red team N-2: "not yet in the file" for D-016, D-032, D-030 | Each now says "now in the table"; the dated record is otherwise kept | `docs/owner-queue.md:470`, `:509` |
| Red team N-3: D-009 could read as approved in batch 1 | Now "approved on HAG-58; entered in the `decisions.md` table with approval batch 1" | `docs/owner-queue.md:1204` |
| Red team N-4: change record claims every ADR line matches | Claim now names the one exception, the linking line ADR-0032:39, already there at `21b1845` | `docs/reviews/marker-pass/0-change.md:6` |
| Red team N-5: TLS hygiene cited to D-012 | Now cites D-010, whose row says "TLS stays only as hygiene" | `CLAUDE.md:18` |

## Checks

- `tools/spdx_headers.py` passes.
- No absolute local path in the diff.
- Every changed line keeps its line count; no owner quote was edited.
