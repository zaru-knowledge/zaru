# Plan review 1: check 3 (combined second review and red-team re-check)

2026-12-09 · Check temp (`worker-zaru-plan-check2`) · Branch `plan-review-1`, fix diff `1ec0eb4..92fe0b9` (merge of [1-redteam.md](1-redteam.md) and [1-review.md](1-review.md), fixes in `ab5cf24`, [2-fix-report.md](2-fix-report.md)) · Main at `de9646d` · Decides nothing.

**Verdict: PASS.** Every blocker and should-fix of both checks is fixed at the lines the fix report names. No open owner question is written as decided. All owner and card quotes match `tasks.json` character for character. Every dependency arrow holds. No security promise is lowered. The branch merges cleanly with `main` `de9646d`.

## What was checked

Owner words were read only from `tasks.json`: HAG-51 ask 2 (`q`, `a`, `chosen` [1, 2], option label and detail), HAG-67 humanQA Q1 to Q6 (all unanswered, `recommended` 0), and HAG-70 last question (unanswered).

1. **Fixes.** Each row of the fix report was opened at its lines in the plan, the research doc, `owner-queue.md`, ADR-0078, `docs/adr/README.md`, H4 and fix report 2 of E0.6.
   - RT B1: plan lines 28, 144 and 315 say "issuer per the owner's answer to Q4 (open; owner-queue PLAN-6)". Research 117, 142 and 215 add the linking attacks and the con for Q4 option 1. The card's Q4 option 1 now carries that cost too.
   - RT B2: the E15.2 deliverable (plan 258) keeps "private signing keys never leave the custody boundary (KMS per D-020, or what the owner's H2-1 answer sets), with no plaintext export". "Otherwise an ADR" is restored.
   - SR B1: E8.4 depends on E5.1, so the M1 gate reaches enrollment (script below).
   - SR B2 and RT should-fix 3: ADR-0078 records the answer and both chosen options. The app-delivery question is on the H4 list (line 91), and the plan cites ADR-0078.
   - SR S1 to S6 and RT should-fix 1, 2, 4 and 5: fixed as listed in the fix report.
2. **Open items stated as decided.**
   - Issuer: open everywhere.
   - ZK authorization in M3: labelled "agent reading of ADR-0077, pending … HAG-70" at plan 5, 16, 144 and 315 and in research 42.
   - One signature scheme: E1.3 and E15.2 still name both schemes. Q2 is gated in research 162 and in PLAN-4.
   - Web timing: web is out of M3, as the owner's chosen option says ("This moves web out of the first release"). E12.11 stays at M4, where it already was. PLAN-5 asks whether to pull it into M3.
   - Developer floor: E9.4 offers no choices until Q6 is answered. Research 77 names Q6.
3. **Quotes (script).** Blockquote markers were stripped, then each string was searched for as an exact substring: every card `q`, every option label and detail, and the HAG-51 `a`.
   - PLAN-3 to PLAN-8: 6 questions and 12 options, all found.
   - ADR-0078: the question, 3 options and the answer, all found.
   - The "card recommended it" labels match `recommended` 0. The "owner chose it" labels match `chosen` [1, 2].
4. **Dependencies (script).** The script parsed all 104 task rows and the milestone gates from the plan's **Depends on** columns.
   - No dependency is unknown.
   - No M0 to M3 gate task reaches an M4 to M6 gate task, a deferred, merged or post-MVP task (E5.2, E5.4, E5.5, E5.7, E8.11, E16.1 and others), or a gate task of a later early milestone.
   - E5.1 is reached from the M1 gate.
   - All 14 arrows of the critical-path line are **Depends on** links.
5. **Security promises.**
   - E15.2 custody wording is as above.
   - Web gating: E8.10 says the package declares no web platform, or its web implementation refuses to start, until E12.11. E12.4 depends on E12.11, and E12.5 to E12.8 follow E12.4. Pre-release web builds keep the ADR-0068 statement (plan 13, 316).
   - M1's "on iOS, Android and Web" is about testing, not release.
6. **The ★ marks on E8.12 and E12.3.** The `CLAUDE.md` merge policy marks high-risk tasks in the plan, and the plan defines ★ as high-risk.
   - E12.3 is now the only verifier of a sign-in. It enforces single-use challenges (F-09).
   - E8.12 carries `verifyAttribute` and the proof with or without the pseudonym, a linking surface.
   - Both match the ★ tasks beside them (E5.3, E2.7, E5.8). The marks add the red-team and consultant steps and remove nothing.
   - E12.3 is an M1 gate task. Its consultant sign-off needs H4, which E0.9 in the same gate already needs.
   - Justified.
7. **Merge.** `git merge-tree main plan-review-1` was clean before this record was added. `main` gained only research docs and review records since `4eafe2a`, and no ADR number or queue entry collides.

## Notes (no change needed to pass)

- `docs/research/plan-simplification.md:29` still says the strict-channel and host-app research are "under review" on their branches. Both are now merged on `main` (`63b5eba`, `de9646d`). Fix this at the next docs-sync pass.
- `docs/research/plan-simplification.md:43` says the web release moves to M4 "as the chosen option said". The option said "web support waits for E12.11", and the plan puts E12.11 at M4. The M4 placement is what PLAN-5 asks about. Suggested wording: "with E12.11 (M4 in the plan; PLAN-5 asks whether to pull it into M3)".

Nothing deleted, nothing pushed, no outside contact.
