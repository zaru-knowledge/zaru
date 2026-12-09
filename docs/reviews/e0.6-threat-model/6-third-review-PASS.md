# E0.6 threat model: Third review

_Copied from the `body` of the report message that agent `worker-zaru-e06-review3` sent to the orchestrator at 2026-12-09T14:50:42.617Z, about branch `e0.6-threat-model` at `1c166fb`. Below the line the text is byte for byte the same, plus a final newline._

---

E0.6 THIRD REVIEW — branch e0.6-threat-model at 1c166fb (detached checkout), against main ea0b3f9

VERDICT: PASS (no blocker). Five should-fix items, best done before merge; seven notes. Owner words are on the branch character for character for every answered card. All 14 re-review findings are resolved.

SHOULD-FIX
S1. ADR-0057 contradicts itself, and the owner, on D-009. docs/adr/0057-pairing-key-exchange-plus-qr-secret.md:49 (under the "agent reading" heading) ends "until the owner approves that wording, D-009 reads as before". The chosen option says "D-009 is read as 'never through a key exchange alone'; I bring you the exact wording", and :55 of the same ADR says that. Only the decisions.md text waits for approval, not the reading. Read literally, :49 makes the design the owner chose break D-009 until then. So it is not a fair minimal reading. Fix: say the decisions.md text is unchanged until the owner approves the wording, and the reading the owner chose applies now. No owner question is needed. Confirmed by reading the lines against the HAG-33 ask 2 chosen option.
S2. The E0.6-30 entry and the card the owner sees (HAG-60) disagree. docs/owner-queue.md:57-60 offers part (2) as A "standing rule" or B "this question only", and recommends 2A, the standing rule. The card has three options: "A design reference, not a rule" (recommended), "Only for the nullifier" and "A standing rule". The recommendations point opposite ways. This is the same label-to-entry mismatch as R2: when the owner answers, the record will not match. Fix: give the entry the card's options and recommendation. Confirmed by tasks.json HAG-60 against owner-queue:45-61.
S3. Proposed decisions.md text says more than the owner approved (4-fix-report-2.md). All of it is labelled "for the owner to approve", so none of it is binding yet. But:
  - :39 D-030 builds the agent reading "beyond what D-003(1) already allows in compatibility mode" into the rule. The card says "Zaru attributes nothing to a tenant".
  - :47 D-037 makes "integrity" a non-goal, then says "Content cannot be forged". The owner chose a non-goal for records "withheld, rolled back or lost", plus "ask E0.9 about detection", and the E0.9 part is dropped.
  - :38 D-029 keeps "Superseded by NNNN", which is entry text, not card text.
  - :45 D-009 adds "pairing adds a secret that never crosses the network". The option says "travels only in the QR code", and the owner said the agent brings the exact wording.
  Fix: mark each added clause as agent text in the proposal, or drop it.
S4. product.md edits disagree with D-030. 4-fix-report-2.md:69 keeps fix report 1's product.md:87 and :93 text, "Zaru attributes no read, write or sign-in to a tenant". That contradicts the compat-mode narrowing in the corrected D-030 (:39) and in ADR-0042:35. Pick one wording.
S5. Scope: `git diff main...1c166fb --name-only` touches a fifth path outside the four allowed: docs/reviews/README.md (+1 row indexing this branch's reviews). The path is not protected and the change is harmless, but it is outside the dispatch's list. Either god accepts it or it is dropped. Confirmed by script.

NOTES
N1. ADR-0042:35 holds an agent reading (it narrows "attributes nothing to a tenant" to what D-003(1) does not allow) inline under Consequences, not under an "agent reading" heading. It is labelled inline and is a fair minimal reading (D-003 outranks the ADR), but it breaks the heading convention the other ADRs use. The same goes for owner-queue:821 (E0.6-24), which states "E11.1, the PIR spike" outside a heading. The plan row confirms it (implementation-plan:204).
N2. ADR-0045:37 reads the second answer as "the verifier supplies nothing to the nullifier". Taken literally, that gives one device a nullifier that never changes, which links all of its sign-ins: the opposite of the goal at :41. The owner's own fallback ("Otherwise ... the most secure from all ends") and the hand-off to E0.9 and the consultants cover this, so no owner question now. E0.9 should be told the condition may fail.
N3. The owner-queue:45 title puts "handled like Zcash" in quote marks. The owner wrote "handled like how ZCash handles" (leftover from R11).
N4. ADR-0046:40, "E1.1 may pin no library for these algorithms": correct, because E1.1 lists post-quantum libraries only (plan:88). The ES256 library for the compat token is not covered by any ADR line.
N5. 4-fix-report-2.md:32 proposes adding the ADR acceptance rule to CLAUDE.md "After the answer". The owner's E0.6-18 option detail mentions the CLAUDE.md reading order only. Defensible, but it adds CLAUDE.md text the card did not mention.
N6. The 0046-0068 records that set requirements on ★ tasks (E0.9) are Accepted as owner-answer records. That follows the E0.6-18 rule literally. Whether a record about ★ work is itself a "★ ADR" that needs consultant review is not settled, and the earlier review raised the same point (R3).
N7. ADR-0050:61 reading (the second answer replaces the first answer's "they can do that as well" for one device, applied per app by ADR-0047): fair and minimal. ADR-0053 and ADR-0063 readings: fair and minimal. ADR-0046 reading: fair; the exceptions are the chosen option's own text. None needs the owner.

CHECKS
(1) R1-R14, read in the files: R1 (adr/0045 both asks and answers, in order; owner-queue:355-392; threat-model:569; adr/0034 no longer says the tasks wait on E0.6-30). R2 (no "did not mention" left; card text quoted in 0039-0044). R3/R4 (adr/README:10 attributes the owner's words, the relay's "or decision" and the entry text; adr/0054). R5 (copies in docs/reviews/e0.6-threat-model/; no unlinked "E0.6 fix report" left). R6 (0039:29,:43,:44, 0040:27,:36, 0029:19, template:3). R7 (trial merge clean). R8 (threat-model:84). R9 (:145, :207, :276). R10 (threat-model:548, owner-queue:804; :144/:464/:552 marked as inferences). R11 (partly: N3). R12 (0042 retitled; :35, N1). R13 (E0.6-33). R14 (30 answered entries). All resolved.
(2) My own script ran over all 31 answered cards (tasks.json, Zaru E0.6-*). For each card, every `a` and the chosen option's label and detail are in the owner-queue entry and in its ADR, character for character. Matching ignores blockquote markers only; every label and every one-line answer also matches raw. On multi-answer cards (E0.6-9 x2, E0.6-11 x3, E0.6-16 x2), every ask and every answer is present, in order. E0.6-26 (no option chosen) is in the queue word for word and has no ADR. Prose outside the quotes: S1, S3, N1.
(3) ADRs 0046-0068 (23): every one is "Accepted. Records the owner's answer…", which follows the HAG-20 rule. 0054 records "Keep the split"; 0001-0028 Accepted, 0030-0038 Proposed. Decision sections hold only the quotes plus "matches option X", and the Consequences match the options (exceptions: S1, N2). Every task ID cited in ADRs 0039-0068 and in 4-fix-report-2 is in implementation-plan.md (checked by script).
(4) Readings: 0045 fair (N2); 0046, 0050, 0053, 0063 fair; 0057 not fair (S1); 0042 fair, but not under a heading (N1). None needs the owner.
(5) Open entries: E0.6-26 is open for a real reason (the owner asked for a review, now under way, quoted word for word); E0.6-30 part 2 is real, and its caution is labelled general knowledge, but its options differ from the card (S2); E0.6-33 is real, and its options and recommendation match the card.
(6) Every edit in 4-fix-report-2 traces to a quoted answer or option. The ones that go further are in S3, S4 and N5. The architecture.md :81 edit says it needs the owner's wording. The 18 E0.9 requirements (threat-model section 9) each map to an ADR.
(7) Diff paths: S5. `git merge-tree --write-tree main 1c166fb`: clean. CLAUDE.md, decisions.md, architecture.md, product.md and implementation-plan.md: no diff main..1c166fb and none edb7400..main, so the [A:n] and [PR:n] references hold. All relative links in docs/adr, owner-queue, threat-model and docs/reviews/e0.6-threat-model resolve.

NOT CHECKED
- docs/threat-model.md beyond the R8-R10 lines and the section 9 list. I did not re-verify the first review's citations.
- ADRs 0001-0038 beyond their statuses, and 0039-0044 beyond the script and the R-finding lines.
- Single-answer card questions (`q`) appear in the ADRs (the script confirmed this), but not in their queue entries, which keep the entry's own question. The dispatch did not require them there.
- Nothing outside the repo (Zcash, LWE PIR, WebAuthn PRF); no rendering; whether each "Blocks" list is truly blocked.
- The fixers' notes and the spawn dispatches: not opened.

Nothing changed, committed or pushed. The worktree is left on a detached checkout of 1c166fb.
