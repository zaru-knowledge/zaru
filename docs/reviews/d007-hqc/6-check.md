# Check 6: PR #16 (d007-hqc-2), fix for check 5

**Verdict: PASS.** Every line check 5 failed now cites HAG-18 only for the owner's words and marks the mechanics as "agent reading of the HAG-18 answer, pending review". No other HAG-18 cite outside `docs/reviews` and `docs/research` puts agent text in the owner's mouth. Nothing else changed.

Range: `0fd549f..89eb7a5` (one commit, `89eb7a5`). Files: `docs/adr/0079-crypto-library-selection.md`, `docs/implementation-plan.md`, `docs/owner-queue.md`, `docs/reviews/d007-hqc/3-owner-approval.md`; 6 insertions, 6 deletions.

## Lines check 5 named

| Where | Result | Evidence |
|---|---|---|
| `docs/implementation-plan.md:97` (E1.2) | PASS | "dev and beta builds may use ML-KEM-1024 alone, clearly marked; production refuses it (HAG-18, "Yes, test builds only")", which is the owner's option and detail. Then "How (agent reading of the HAG-18 answer, pending review): an own test suite id, excluded from production builds by the stub build flag and refused by production gateways, clients and the signed policy list (E1.5)". |
| `docs/implementation-plan.md:100` (E1.5) | PASS | "The ML-KEM-only test suite id (agent reading of the HAG-18 answer, pending review; see E1.2)". The D-007/HAG-18 cite is gone. |
| `docs/implementation-plan.md:263` (E14.2) | PASS | "dev and beta may use ML-KEM-1024 alone (D-007, HAG-18)", the owner's words, "through the ML-KEM-only test suite of E1.2 (agent reading of the HAG-18 answer, pending review)". |
| `docs/reviews/d007-hqc/3-owner-approval.md:30` | PASS | Now says the mechanics are "agent reading of the HAG-18 answer, pending review, and is marked so in the plan (E1.2, E1.5, E14.2)" and "HAG-18 is cited only for the owner's words". |
| `docs/adr/0079-crypto-library-selection.md:428` | PASS | "The ML-KEM half and the combiner proceed (agent reading of the HAG-18 answer, pending review)". |
| `docs/owner-queue.md:226` | PASS | Same reading, same marker. `:225` records the answer verbatim ("Yes, test builds only", detail "dev/beta use ML-KEM alone, clearly marked; production refuses it") and lists where it was applied. |

## Every other HAG-18 cite on the branch

`git grep HAG-18` outside `docs/reviews` and `docs/research`: 42 lines. Apart from the lines above, every cite is one of these:

- "D-007 as changed on HAG-18; wording approved on HAG-18", attached to text that restates the approved D-007 row (pair, combiner, one hybrid id, McEliece registered and not built, sizes): `CLAUDE.md:19`, ADR-0007, -0026, -0031, -0034, -0036, `architecture.md`, `decisions.md:49`, `threat-model.md`, `product.md`, `docs/owner/H5`, `H6`, plan E1.1.
- A dated record that H4-2 was answered on HAG-18, or a history note that McEliece is no longer built: ADR-0079 `:3`, `:37`, `:45`, `:47`, `:111`, `:249`, `:266`, `:283`, `:311`; `adr/README.md`; owner-queue `:223` to `:225`.

None states a mechanic or a reading as the owner's words. The ML-KEM pin date in ADR-0079 `:3` and `:45` comes from E1.1-9 (the 14-day rule), not from HAG-18.

Note, not blocking: plan E1.2 (`:97`) marks "the ML-KEM half and the combiner proceed now" as "agent reading of the HAG-18 answer" without the words "pending review", unlike the same reading in ADR-0079 `:428` and owner-queue `:226`. Check 5 named this E1.2 marker as the model to follow, and the text is still marked as agent reading, so this check does not fail on it. It can be aligned in a later docs pass.

## Nothing else changed

PASS. `git diff --stat 0fd549f 89eb7a5` lists only the four files above, each with the lines in the tables. `docs/decisions.md` and `CLAUDE.md` are unchanged since check 5, which passed them.
