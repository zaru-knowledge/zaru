# Plan review 1: second review

2026-12-09 · Reviewer: independent second-review agent · Branch `plan-review-1` at `1ec0eb4` (on `main` `4eafe2a`) · Brief: hive card HAG-67

**Verdict: FAIL.** Two blockers, six should-fix items. Most edits are sound: no MVP task depends on a deferred or later task, the owner quotes match the cards word for word, and PIR and the two-family KEM are rightly kept.

## What was checked

- Every changed line of `docs/implementation-plan.md` (`git diff 4eafe2a 1ec0eb4`) and all of `docs/research/plan-simplification.md`.
- The `decisions.md` rows D-002, D-003, D-004, D-006, D-008, D-010 to D-017, D-019 to D-026.
- ADR-0042, 0043, 0068, 0070, 0076, 0077. ADR-0069 to 0075 by title and by what the doc cites from them.
- Owner answers read straight from `tasks.json` (`q`, `a`, `chosen`, option text), not from anyone's summary: HAG-49, 51, 59, 61, 62, 67, 68, 69.
- A script that reads the plan's task tables and milestone gates. It looks for (a) any M0–M3 gate task whose dependencies, followed all the way down, reach an M4–M6 task or E5.2, E5.4, E5.5 or E16.1, and (b) what each gate pulls in. Result for (a): **none**.

## Blockers

**B1. The M1 sign-in gate no longer needs enrollment, and the critical path names a link that is not a dependency.**
- `docs/implementation-plan.md:175` (E8.4). E8.4 used to reach enrollment (E5.1) through E5.2. With E5.2 gone, its dependencies (E8.3, E8.2b, E5.3, E2.6, E3.2) never reach E5.1, and E5.3 depends only on E2.5 and E4.2. The script confirms that nothing in the M1 gate (line 37) reaches E5.1. So by the table, M1 "real STARK sign-in" can be met with no way to enroll a user.
- `docs/implementation-plan.md:44`. The new arrow "E5.1 → E5.3" is not a dependency. (The arrows E2.6 → E5.1 and E8.7 → E10.2 were already loose before this branch.)
- *Smallest fix:* add E5.1 to E8.4's **Depends on**. Then redo the critical-path line from the dependency columns, for example "… E2.2 → E2.6 → E8.4 → E8.7 …, with E5.1 and E5.3 joining at E8.4". Also see S2: E10.2 now waits on E2.7.

**B2. The web edits rest on an owner answer the repo does not record, and the second option the owner chose is not acted on.**
- The P4 edits rest on HAG-51 ask 2 alone: `docs/implementation-plan.md:7, 13, 28, 182, 229, 316`. The doc admits that answer is "Not yet recorded in the repo" and needs ADR-0078 (`plan-simplification.md:23`). That answer also changes D-032, whose approval exists in the repo only in the fix reports. So a protected doc now cites a hive card as its only basis. CLAUDE.md, "After the answer", says to record the answer first.
- The owner chose **two** options on HAG-51 ask 2 (`chosen: [1, 2]`). The second reads: "Ask the consultants what more can be done for app delivery — D-031 stays for now; the question of hardening app delivery beyond the build check is added to the consultant list." Neither the plan nor the doc adds that question anywhere: not to the H4 or E0.9 consultant scope, and not to the owner queue. The doc only quotes the answer.
- *Smallest fix:* on this branch, add `docs/adr/0078-…` recording HAG-51 ask 2: the question, the answer and both chosen options, word for word. In it, say that D-032 as approved is changed and that D-031 stays. Put the app-delivery question on the consultant list (the H4 row or the E0.9 consultant brief). Cite ADR-0078 in place of "owner answer on HAG-51" at the plan lines above.

## Should-fix

**S1. The E12.3 row now promises attribute verification in M1.** `docs/implementation-plan.md:223`. E12.3 is an M1 gate task. It now carries "attribute verification and issuance hooks for E5.8 and E8.12", which need E2.7 (M3), yet it does not depend on E2.7. And E5.8 depends on E12.3 (line 144) while E12.3 supplies hooks for E5.8. *Fix:* word it as E2.5 does: "…; attribute verification added once E2.7 lands (E8.12)". Or leave E12.3 as it was and keep the hooks in E8.12 and E5.8.

**S2. The doc's schedule claim does not match the plan.** `plan-simplification.md:134` says E2.7 "runs beside E2.3" and "the critical path does not lengthen". But the plan makes E2.7 depend on E2.3 (`implementation-plan.md:114`), and E10.2 now depends on E2.7 and E5.8 (line 201). So the audit waits on the chain E2.2 → E2.3 (M) → E2.7 (L) → E5.8 (M), which is likely longer than E2.2 → E2.5 → E5.3. *Fix:* say E2.7 follows E2.3, and say the audit now waits on that chain, so M3 may slip (estimate). Or drop E2.3 from E2.7's dependencies, if revocation can come in a later PR.

**S3. The plan's header leaves out D-032.** `docs/implementation-plan.md:5`. It lists the rows that "still say otherwise" as D-003(1), D-012, D-016 and D-025. D-032 is missing; it is approved and changed by HAG-51 ask 2. So is D-008, whose example "such as tokens" no longer has a use. *Fix:* add both, matching `plan-simplification.md:185, 188`.

**S4. The E9.4 row adds console scope that no owner answer covers.** `docs/implementation-plan.md:192`. "modes" became "algorithm and policy choices". That is a new console feature, and a UX choice, while Q6 (which choices exist) is open. *Fix:* "projects, usage, ciphertext-only request view" until Q6 is answered.

**S5. Some estimates are not labelled, and the doc's Q4 gives less cost than the card.** `plan-simplification.md:42` ("roughly 8 to 12 agent-weeks") and `:213` (Q4, "about 8 to 12 agent-weeks") do not say "estimate". Q4 also leaves out the 15–22 total that card HAG-67 Q4 gives the owner. *Fix:* "estimate: 8–12 agent-weeks for the new tasks, 15–22 in all, plus about a quarter to a third more circuit-audit scope".

**S6. D-019 is quoted wrongly.** `plan-simplification.md:185` says "D-019 (OIDC key in the log)". D-019 says "server keys"; it is `architecture.md` that names the OIDC key. *Fix:* "D-019 (server keys in the log; the OIDC key is named in `architecture.md`)".

## Notes (no change required to pass)

- **Decisions rows.** Apart from S3 and S6, section 7 lists every row each edit touches. For P2, P5, P6, P7 and P8, no plan edit contradicts a row.
- **Plan text that contradicts a row.** For P1 and P4, the plan now contradicts the text of D-012, D-003(1), D-016 and D-025. These conflicts come from later owner answers (HAG-68, HAG-51 ask 2), and the rows are queued for the owner (Q1, Q3). That is acceptable only once B2 is fixed.
- **CLAUDE.md.** Its non-negotiables still name "the labelled compat-mode ES256 token" as allowed. ADR-0076 ends that exception. CLAUDE.md is outside this branch's scope; it belongs on the docs-sync list.
- **Web label.** `docs/implementation-plan.md:13, 316` drop the "lower assurance" label. Web is still built and tested before M4, and ADR-0068 keeps the lower-assurance statement until E12.11 shows the reliance is gone. Keep the label on pre-release web builds.
- **H2-1** (`implementation-plan.md:258`) reads like a plan H-task. It is an owner-queue entry, so name it as one.
- **Owner questions Q1–Q6** are plain. Each has the recommended option first, says which rows it touches, and gives the cons. Q2 and Q5 honestly state their conditions: backend authentication by its KEM key, and H2-1. The card's Q3 matches what the owner already chose. Minor point on Q1: "every backend must add a server SDK" is true of both options in the MVP, not only of "drop for good".
- **Owner answers checked word for word:** HAG-49 ask 2, HAG-59, HAG-61, HAG-62, HAG-68 and HAG-69 ask 2 match `tasks.json`. HAG-59's flip does not touch the plan's edited text.
- **Figures checked.** FIPS 204 and FIPS 205 sizes are correct: ML-DSA-87 signature 4,627 B and public key 2,592 B; SLH-DSA-SHAKE-256s signature 29,792 B and public key 64 B. The S/M/L size scale matches `implementation-plan.md:30`.
