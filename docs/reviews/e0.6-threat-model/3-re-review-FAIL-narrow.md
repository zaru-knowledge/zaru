# E0.6 threat model: Re-review

_Copied from the `body` of the report message that agent `worker-zaru-e06-review2` sent to the orchestrator at 2026-12-09T14:28:20Z, about branch `e0.6-threat-model` at `5e45d19`. Below the line the text is byte for byte the same, except that 1 absolute local path (a copy of the report on the author's machine) is replaced by `[local path removed]`._

---

E0.6 RE-REVIEW — branch e0.6-threat-model at 5e45d19 (detached), fix diff bfb6661..5e45d19, whole branch against main

VERDICT: FAIL, narrowly. One blocker (R1): the owner's second answer on E0.6-9 is missing, so ADR-0045, the E0.6-9 record and E0.6-30 are out of date and partly wrong. The cause is upstream: the fix dispatch did not carry that answer. Everything else from the first review is resolved. Six should-fix items and seven notes follow.

EARLIER ITEMS (all 17 resolved)
- B1 resolved. adr/0004:25 now quotes architecture.md:46 in full, with "as a sole protection", and points to F-01 / E0.6-1 as unsettled.
- B2 resolved. adr/0032:45 no longer sets a break rule; it lists the E13.4 attacks from the plan and says no doc makes the table the test.
- S1 resolved. adr/0034:36 calls the three OP-7 items candidates; the plan (Key risks) citation is correct.
- S2 resolved. adr/0030 to 0038 line 3 are Proposed; adr/0029:3 and :19, README:10 and :56, owner-queue:459-473 follow the E0.6-18 answer. See R2 and R3 for the reading.
- S3 resolved. owner-queue:121, :123, :127 cite the CLAUDE.md non-negotiable, add stop condition 10 and the cost of option B; threat-model:526 matches.
- S4 resolved. owner-queue:169, threat-model:529, adr/0005:29 quote D-005 and architecture.md:36 side by side; the wording difference is now E0.6-26(b), owner-queue:287.
- S5 resolved. threat-model:208 (T-6): defence is "None stated".
- S6 resolved. threat-model:228 (C-10): "None stated", tag named as an OP-1 candidate, and it says the tag does not stop a holder of the account keys.
- S7 resolved. threat-model:159 (R-4): sign-ins cite [A:109] and [A:116]; writes "none stated". A trace remains at :84 (note R8).
- S8 resolved. owner-queue:384 and threat-model:504: "No doc says ... hidden by OHTTP; D-014 covers client traffic".
- S9 resolved. owner-queue:42: option A now carries the departure from [A:81].
- S10 resolved. owner-queue:437, threat-model:520, adr/0040:9 cite OP-2 [A:187] "for an existing pseudonym".
- N1 resolved. threat-model:512, :523 and owner-queue:53, :81 no longer put the joined header and cell in quote marks.
- N3 resolved. adr/0001:27 says "Known risk", as D-001 does.
- N4 resolved. adr/0029:20 lists the sections recorded and the three without a record; adr/0030:15 has the third sentence of architecture.md:7; adr/0031:17 has the "Number-theory free?" column.
- N5 resolved. threat-model:50, :60, :362, :527 mark each inference or drop the overstatement.
- N6 resolved. threat-model:105 cites [A:44] and [A:61].
- M1 to M8 are all raised: F-19 to F-29, entries E0.6-19 to E0.6-29.

NEW FINDINGS

Blocker
R1. The second owner answer to E0.6-9 is not on the branch. tasks.json card HAG-26 holds two answers. The first (14:05:59Z) is recorded word for word at adr/0045:15, owner-queue:457 and threat-model:566. The second (14:08:18Z, ten minutes before the commit at 14:18:56Z) is absent: "If we can do what ZCash does but with the better encryption algorithm, then do so. Otherwise, go with the option that is always the most secure from all ends." Because of that: adr/0045:3 and :24 and owner-queue:457 say the tasks stay blocked until E0.6-30 is answered; owner-queue:341-356 (E0.6-30) asks as open a question the owner has answered at least in part; adr/0034:38 and threat-model:566 repeat it. Confirmed by comparing humanQA[].a with the three files, and by checking that the fix dispatch (spawn-requests/.done/zaru-e06-fix.json) does not contain the second answer. For the fix: record the second answer word for word beside the first. It also names no lettered option, so the record must not present the orchestrator's "how it is applied" text as the owner's words. Part (2) of E0.6-30 (is Zcash a standing rule) is not covered by either answer and should stay open.

Should-fix
R2. Two "not answered" statements contradict the option the owner picked on the card. adr/0042:28 and owner-queue:403 say the answer "did not mention" who redesigns the meters; the chosen card option (HAG-23) reads "billing meters are redesigned in E0.9". adr/0044:27 and owner-queue:430 say the answer did not mention WebAuthn PRF; the chosen card option (HAG-25) reads "E3.1 records what WebAuthn PRF rests on". So E0.6-31 (1) and (2), owner-queue:363-368, and threat-model:562, :564 re-ask points the owner already chose. Still truly open: the meter rule ("no meter may tell a component more than its row"), and E0.6-31 (3), the claim after signed bundles. The ADRs match the answer label (`a`) exactly; the gap is that they map the label to the entry's option text, while the owner saw the card's text, and the two differ. Confirmed by reading humanQA[].options[].detail.
R3. The status reading for adr/0030 to 0038 is safe but is an agent's reading that is not put to the owner. adr/0039:30 and README:56 set a fourth path (Proposed until the pull request merges and the consultants review), which the owner's rule does not contain, and close with "The owner can set a different reading". No queue entry asks. Under D-028 it should be a one-line question (E0.6-31 could carry it). The reading itself holds as a stopgap: the status claims no authority, architecture.md binds meanwhile, and consultant review of protocol ADRs is D-023. One inconsistency: the same D-023 argument would reach adr/0040, 0041 and 0045, which set protocol requirements and are Accepted when written. That follows the owner's rule literally, but it shows the reading is a choice, not a derivation.
R4. README:10 states "a record of an owner answer or decision is Accepted when written" as the owner's rule. The owner's card and the entry (owner-queue:467) both say "owner answer" only. "or decision" is the orchestrator's relay, which adr/0039:23 says openly (I confirmed the phrase is in the fix dispatch). Records 0001 to 0028 are Accepted on that extension (adr/0039:28). The substance is sound, since each restates a binding row of decisions.md, but README:10 should attribute the wording as adr/0039:23 does.
R5. Six lines cite "the E0.6 fix report", which is not in the repo: adr/0039:34, adr/0042:26, adr/0043:25 and :30, adr/0044:26 and :28. It is said to hold the proposed decisions.md entries (stop condition 3, H7) and the list of pending edits to CLAUDE.md, architecture.md and product.md. Neither is in owner-queue.md. D-027 makes the repo docs the source of truth, so these belong in the queue or in docs/reviews/. I could not check their content.
R6. adr/0039:19, :21, :32 and adr/0040:19, :26 treat as chosen three clauses the owner's card did not show: "A replaced ADR is marked Superseded by NNNN" (also README:10, template.md:3), "as a derived document that never outranks it", and "architecture.md is corrected when OP-1 is resolved". They are quoted correctly from the entry and are low risk, but they are entry text, not owner words. The card description pointed the owner to the full entry; whether that suffices is for god to judge.
R7. Merge conflict. main moved from edb7400 to 55fed50 during this review (owner pack merged). `git merge-tree` reports a content conflict in docs/owner-queue.md: both sides replace "_None._" under Open. The five protected docs are identical on both sides, so the [A:n] and [PR:n] references still hold.

Notes
R8. threat-model:84 (AS-9) still lists write-slot nullifiers under "Replay protection" with [A:129], which describes a quota proof. Left over from S7.
R9. threat-model:145, :207, :276 state as fact that the remaining devices re-enroll together; :547 (F-23) and owner-queue:244 rightly call it an inference.
R10. Unlabelled inferences: owner-queue:257 and threat-model:548 ("a later break of LWE would show ... which records were read"; how a PIR query hides the index is not in the docs); threat-model:144, :464, :552 ("organizational" defence).
R11. owner-queue:345 puts "handle it like Zcash" in quote marks; the owner wrote "handled like how ZCash handles their Zero Knowledge work".
R12. adr/0042 title and :19 say Zaru attributes no "sign-in to a tenant". In compat mode the issuer sees the app by D-003(1) and architecture.md:174. adr/0042:25 narrows it to strict mode without saying why.
R13. adr/0043:27 leaves open which task makes the developer's build run the required check; no queue entry asks.
R14. Owner answers on the board that the branch does not carry, outside the seven I was asked to check: E0.6-10 (14:06Z), E0.6-12 (14:17Z) and E0.6-11 (three answers, last 14:18:41Z) predate the commit; E0.6-13, -1, -4 and -5 came after it. The branch lists all seven as open.

THE FIVE CHECKS
(1) Earlier items: all resolved, above.
(2) F-19 to F-29 and E0.6-19 to E0.6-31. I read every cited line of architecture.md, product.md, decisions.md and the plan for each: all say what is claimed. By script, every quoted phrase in threat-model.md and owner-queue.md is verbatim in its source, apart from the owner's answers, the entry's own option text and R11. All eleven findings are real and unsettled. Borderline but fair, and each entry says so: F-24 (D-013 already chose lattice PIR), F-26(c) and (d) (the higher-ranked doc already wins), F-23 (inside OP-1). Options are fair, each with pros and cons; every open entry ends "Answer: _open_". General knowledge is labelled at owner-queue:188 (Argon2id) and :346 (Zcash); R10 lists what is not.
(3) Owner answers. By script, the answer quoted in adr/0039 to 0045 equals humanQA[].a character for character, and every quoted option equals the entry text at bfb6661. Options of the answered entries are unchanged since they were asked; only "Why it is open" (S8, S10) and "Answer" changed. Failures: R1; additions: R2, R6.
(4) Statuses: 0039 to 0045 Accepted when written, 0029 Proposed until merge, both follow the answer. 0001 to 0028: R4. 0030 to 0038: R3.
(5) No decision, mechanism or parameter is invented in the threat model or the queue. In the ADRs, the only agent-made rule is R3. `git diff main...5e45d19` is empty for CLAUDE.md, decisions.md, architecture.md, product.md and implementation-plan.md; the branch adds docs/adr/ (47 files) and docs/threat-model.md and edits docs/owner-queue.md only.

NOT CHECKED
- The "E0.6 fix report" the ADRs cite (R5), and the fixer's notes, as instructed. I opened the orchestrator's fix dispatch for two phrase searches only ("answer or decision"; the second Zcash answer).
- No outside lookups: Argon2id, LWE-based PIR, WebAuthn PRF, Zcash and the standards cited are unverified beyond what the repo says.
- Whether each task in a "Blocks" list is truly blocked; I confirmed the task IDs exist.
- Markdown rendering and link targets, which I read but did not render.
- adr/0001 to 0028 beyond the three lines the fix changed; the first review verified them and the diff shows no other change.

Nothing committed, changed or pushed. My worktree was put on a detached checkout of 5e45d19 and returned to its branch.

This report is also at [local path removed]
