# Plan review 1: fix report

2026-12-09 · Fix temp (`worker-zaru-plan-fix1`) · Branch `plan-review-1`: red team at `9471f6f` merged with the second review at `a794f1e`, both on `1ec0eb4`; fixes in `ab5cf24` · Decides nothing the owner has not decided.

Answers to [1-redteam.md](1-redteam.md) (RT) and [1-review.md](1-review.md) (SR). Line numbers are for this branch after the fix. Plan = `docs/implementation-plan.md`; research = `docs/research/plan-simplification.md`; queue = `docs/owner-queue.md`.

## Findings → lines

| Finding | Fix | Line(s) |
|---|---|---|
| RT B1 (issuer shown as decided) | E5.8, out-of-scope list and risk row now say "issuer per the owner's answer to Q4 (open; owner-queue PLAN-6)". Research: condition 2 no longer states the issuer; Q4 option 1 gains the con that the issuer is also the verifier; section 4.1 lists the linking attacks and what E0.9 must set | plan 28, 144, 315; research 117, 142, 215; queue 254 (PLAN-6 recommendation) |
| RT B2 (E15.2 drops "keys never leave KMS") | E15.2 deliverable: "private signing keys never leave the custody boundary (KMS per D-020, or what the owner's H2-1 answer sets), with no plaintext export"; "otherwise an ADR" restored; research P2 row says so | plan 258; research 188 |
| RT should-fix 1 (web release gaps) | E8.10: the package declares no web platform, or its web implementation refuses to start, until E12.11. E12.4 depends on E12.11 (E12.5 follows E12.4) | plan 181, 223; research 67 |
| RT should-fix 2 (E0.9 part 4; issuer entry) | E0.9 part 4 carries leaf binding (F-08), challenge and nullifier rule (F-09), root publication and which root (F-10), minimum anonymity set. Issuer asset and the F-08/F-09/F-10 carry-over added to the docs-sync list in fix report 2, not to `threat-model.md`; research P3 points there | plan 83; `docs/reviews/e0.6-threat-model/4-fix-report-2.md` 99–104; research 189 |
| RT should-fix 3 (HAG-51 answer not recorded) | New ADR-0078: the question, all three options, the answer and `chosen` [1, 2], word for word from `tasks.json`. App-delivery question on the H4 consultant list | `docs/adr/0078-no-web-release-until-signed-bundles.md`; `docs/adr/README.md` 9, 117; `docs/owner/H4-crypto-consultants.md` 91 |
| RT should-fix 4 (questions not in the queue) | PLAN-3 to PLAN-8 added as Open entries, question and options copied from card HAG-67's six humanQA entries by script (checked character for character); each names every row it touches | queue 17, 173, 200, 227, 254, 281, 308; research 200 |
| RT should-fix 5 (M3 placement an agent reading) | Labelled "agent reading of ADR-0077, pending the owner's confirmation on hive card HAG-70, last question" | plan 5, 16, 144, 315; research 42, 104, 189 |
| RT note: replay protection | E12.3 enforces single-use challenges in the E0.9 challenge format (F-09) | plan 222 |
| RT nit: critical path | Rewritten from the Depends on columns (each arrow checked by script) | plan 44 |
| RT nit: ★ marking | E8.12 and E12.3 marked ★ (adds review, removes none) | plan 183, 222; research 42, 63, 67 |
| RT nit: definition of done | Formal-model line names the strict-mode channel | plan 23 |
| RT note on Q2 → instruction (e) | Q2 gated on the strict channel authenticating the backend by KEM decapsulation (ADR-0074, research); E10.1 must prove implicit authentication, KCI resistance, forward secrecy | research 46, 162, 207; queue 200 (PLAN-4 recommendation) |
| SR B1 (M1 gate without enrollment; loose arrow) | E8.4 depends on E5.1; critical path redone (E5.1 and E5.3 join at E8.4) | plan 175, 44 |
| SR B2 (HAG-51 answer unrecorded; second option ignored) | ADR-0078 as above; it says D-032 as approved is changed and D-031 stays. Plan cites ADR-0078 in place of "owner answer on HAG-51"; research HAG-51 row points to it | plan 5, 13, 28, 181, 230, 316; research 23, 43, 190; H4 91 |
| SR S1 (E12.3 promises attribute verification in M1) | "attribute verification added once E2.7 lands (E8.12), issuance hooks in E5.8" | plan 222 |
| SR S2 (schedule claim) | E2.7 follows E2.3; the audit waits on E2.2 → E2.3 → E2.7 → E5.8; M3 may slip (estimate) | research 136; plan 44 |
| SR S3 (header omits D-032, D-008) | Both added | plan 5 |
| SR S4 (E9.4 console scope) | "projects, usage, ciphertext-only request view"; choices wait for Q6 (PLAN-8) | plan 192; research 64 |
| SR S5 (unlabelled estimates; Q4 cost) | Labelled "estimate"; Q4 gives 8–12 for the new tasks, 15–22 in all, plus a quarter to a third more audit scope | research 42, 215 |
| SR S6 (D-019 misquoted) | "D-019 (server keys in the log; the OIDC key is named in `architecture.md`)" | research 187 |
| SR note: web label | Pre-release web builds keep the lower-assurance statement (ADR-0068) | plan 13, 316; ADR-0078 |
| SR note: H2-1 | Named as owner-queue entry H2-1 | plan 258 |
| SR note: Q1 con | "always … with no later path (in the MVP this holds under both options)" | research 204 |
| SR note: CLAUDE.md ES256 line | Already item 3 of the `CLAUDE.md` list in fix report 2; not edited (boundary) | — |

## Instructions from the dispatch

- (a) No line states the issuer as decided: plan 28, 144, 315.
- (b) M3 placement labelled as above. The dispatch named the card "HAG-67 / 'Zaru E0.6-37/38/39'"; the card with that title is **HAG-70**, whose last question (unanswered) asks the owner to confirm M3. The docs cite HAG-70.
- (c) ADR-0078; consultant list; plan cites ADR-0078.
- (d) PLAN-3 to PLAN-8: HAG-67 has exactly six humanQA entries; all six were copied.
- (e) Research 46, 162, 207; PLAN-4.
- (f) Fix report 2, new section "threat-model.md (from plan review 1)".

## Choices made here (agent, reversible, recorded for review)

- ★ on E8.12 and E12.3 (RT nit). It adds the red-team and consultant steps to two tasks and changes no promise.
- Each PLAN entry's "Rows touched", "Blocks" and "Recommendation" lines are agent text taken from the research doc; the question and options are card text.

Not edited: `CLAUDE.md`, `decisions.md`, `architecture.md`, `product.md`, `threat-model.md`. Nothing deleted, nothing pushed, no outside contact.
