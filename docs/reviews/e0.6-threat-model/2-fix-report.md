# E0.6 threat model: Fix report 1

_Copied from the `body` of the report message that agent `worker-zaru-e06-fix` sent to the orchestrator at 2026-12-09T14:20:13Z, about branch `e0.6-threat-model` at `5e45d19`. Below the line the text is byte for byte the same, except that 1 absolute local path (a copy of the report on the author's machine) is replaced by `[local path removed]`._

---

E0.6 FIX — branch e0.6-threat-model, new tip 5e45d19 (was bfb6661). Two commits: 59e27d0 docs(adr), 5e45d19 docs(threat-model). Not pushed.

CHECKED
- Every review item confirmed against its cited source line before changing it.
- By script after the edits: 29 findings defined, 31 queue entries, no reference to a missing finding or entry, no broken link, every [A:n] and [PR:n] points at a non-empty line.
- `git diff main...HEAD` is empty for CLAUDE.md, decisions.md, architecture.md, product.md and implementation-plan.md.
- Not checked: markdown rendering; whether each task in a "Blocks" list is truly blocked (only that the task exists).

REVIEW ITEMS (paths under docs/)
B1 fixed. adr/0004:25 now quotes architecture.md:46 with "as a sole protection" and points to F-01 / E0.6-1 as unsettled.
B2 fixed. adr/0032:45: the break rule is gone; the line now lists what E13.4 covers and says no doc makes the table its break rule.
S1 fixed. adr/0034:36: OP-7 directions are called candidates; says the developer warning appears only as a candidate.
S2 fixed by applying the E0.6-18 answer (see STATUSES). adr/0039:27, adr/README.md:56, owner-queue.md:459.
S3 fixed. owner-queue.md:121-127 (E0.6-14) and threat-model.md:526 (F-14): add the CLAUDE.md non-negotiable, stop condition is now 10 and 1, option B's cons say it contradicts that rule.
S4 fixed. owner-queue.md:169 (E0.6-17 item 7), threat-model.md:529, adr/0005:29: cite D-005 and [A:36] side by side; the wording difference is raised as E0.6-26 (b).
S5 fixed. threat-model.md:208 (T-6): defence is "None stated"; "k_id never rotates" moved into the attack.
S6 fixed. threat-model.md:228 (C-10): "None stated"; the tag is called a candidate under OP-1 and said not to stop a holder of the account keys; points to F-21.
S7 fixed. threat-model.md:159 (R-4): replay protection cited for sign-ins only ([A:109], [A:116]); writes "none stated", added to F-15 and E0.6-15.
S8 fixed. owner-queue.md:384 (E0.6-2) and threat-model.md:504 (F-02): "no doc says they are hidden; D-014 covers client traffic".
S9 fixed. owner-queue.md:42 (E0.6-4 option A): cons now say it departs from [A:81] and architecture.md would change.
S10 fixed. owner-queue.md:437 (E0.6-8), threat-model.md:520 (F-08), adr/0040: cite OP-2 [A:187] "for an existing pseudonym".
N1 fixed. threat-model.md:512 and :523: the two paraphrases lost their quote marks.
N2 not touched, as instructed (yours to judge).
N3 fixed. adr/0001:27: "Known risk", as D-001 says.
N4 fixed. adr/0029:20 names the three sections with no record; adr/0030:15 restores the third sentence of architecture.md:7; adr/0031:17 restores the "Number-theory free?" column.
N5 fixed. threat-model.md:50, :60, :362, :527 are each marked as an inference or reworded; the same sentence in owner-queue.md:136 (E0.6-15).
N6 fixed. threat-model.md:105 (TB-3) cites [A:44], [A:61].

MISSED THREATS (finding in threat-model.md, entry in owner-queue.md)
M1 F-19 (:543), E0.6-19 (:183): unlimited memory against the Argon2id kit passphrase.
M2 F-20 (:544), E0.6-20 (:197): classical or quantum security levels. threat-model.md:52 no longer says "by definition".
M3 F-21 (:545), E0.6-21 (:211): revocation by whoever holds the account keys. Rows T-6, T-7, C-10 point to it.
M4 F-22 (:546), E0.6-22 (:225): nothing binds app_id to the app that asks. New attack row B-9 (:178).
M5 F-23 (:547), E0.6-23 (:239): devices that re-enroll together after a revocation. New row S-18.
M6 F-24 / E0.6-24 (:252) private reads on lattices alone; F-25 / E0.6-25 (:266) deceptive pairing QR code. E0.6-17 now has ten items; items 8 and 12 are marked as moved and the other numbers are kept.
M7 F-26 (:550), E0.6-26 (:279): one entry, four parts (append-only against deletes; D-005 against [A:36]; [A:17] drops the ban; plan's protected-path list).
M8 F-27 / E0.6-27 (:299) build pipeline, dependencies, release key, with a new actor section 5.7 (threat-model.md:233, rows X-1 to X-4); F-28 / E0.6-28 (:313) colluding witnesses, row S-17; F-29 / E0.6-29 (:327) split view aimed at a strict-mode backend, row S-16.
None of these is settled by the docs, so each has an entry with options, pros and cons and a recommendation. No entry is answered by me.

OWNER ANSWERS RECORDED (all moved to "Answered" in owner-queue.md:375 onward, word for word, dated 2026-12-09; table at threat-model.md:555)
E0.6-18 -> ADR-0039. Options 1A and 2A.
E0.6-8 -> ADR-0040. Option A. Requirement on E0.9.
E0.6-2 -> ADR-0041. Option A. Requirement on E0.9.
E0.6-3 -> ADR-0042. Option A.
E0.6-6 -> ADR-0043. Option B.
E0.6-7 -> ADR-0044. Option A.
E0.6-9 -> ADR-0045. The answer names none of options A, B, C. Recorded as given; it fixes no construction.

TWO NEW ENTRIES FROM THE ANSWERS (I did not fill these gaps)
E0.6-30 (:341). What "handled like Zcash" selects for nullifiers, and whether it is a standing rule. The repo docs do not describe Zcash. E0.9, E2.2, E5.2, E5.3, E8.5 stay blocked on the nullifier until it is answered. One caution I put in the entry, labelled as general knowledge and not checked: Zcash's own proof systems are built on elliptic curves, which D-004 and D-006 ban, so "use what Zcash uses" would conflict with binding decisions.
E0.6-31 (:358). Three points the answers to E0.6-3 and E0.6-7 leave open, because the owner chose the option and the recommendation carried more: (1) who redesigns the meters and under what rule; (2) how the WebAuthn PRF sealing key meets D-011; (3) what is claimed for the web after signed bundles.

STATUSES (E0.6-18 answer applied)
0001-0028 Accepted: each restates an owner decision in decisions.md.
0029 Proposed until this branch's pull request merges (implementation mechanics).
0030-0038 changed from Accepted to Proposed. The rule does not name a record that restates architecture.md. Reading used, the most cautious: not an owner-answer record, so Proposed until the pull request has merged AND the consultants have reviewed it (D-023 has consultants review protocol ADRs). architecture.md binds meanwhile, so nothing rests on these statuses. The owner may want to confirm or relax this.
0039-0045 Accepted when written (owner answers).
template.md and README.md carry the three status values; README next number is 0046.

PROPOSED decisions.md ENTRIES (not applied; for the owner to approve, H7)
| D-029 | **ADRs are accepted by kind.** An ADR recording an owner answer or decision is accepted when written. An ADR of implementation mechanics is accepted when its pull request merges under the merge policy. A ★ ADR also needs consultant review. A replaced ADR is marked "Superseded by NNNN". `docs/threat-model.md` is read after `architecture.md` and never outranks it. | Owner answer 2026-12-09 to owner-queue entry E0.6-18 (ADR-0039). `CLAUDE.md` counts accepted ADRs among the docs that settle a question, so who accepts one has to be stated. |
| D-030 | **Zaru attributes no read, write or sign-in to a tenant.** The meters in `product.md` are redesigned to fit. | Owner answer 2026-12-09 to E0.6-3 (ADR-0042): "The architecture stands". A tenant-visible read or write would shrink a user's anonymity set to one tenant's users. |
| D-031 | **Non-goal: client-code delivery.** Zaru claims nothing about the integrity of client code as delivered by app stores, package registries and operating systems. A required check goes with it: the developer's build verifies SDK artifacts against the release log. | Owner answer 2026-12-09 to E0.6-6 (ADR-0043). Stores and registries rest on classical signatures and TLS; the check closes the path from Zaru to the developer. |
| D-032 | **Web until signed bundles (E12.11).** On the web, D-002 holds only if the code server and TLS are honest. The SDK label and the docs say so. | Owner answer 2026-12-09 to E0.6-7 (ADR-0044). Web code is served by a server over TLS, which D-010 says never to trust. Refines "lower assurance" in D-016. |
No entry proposed for E0.6-8 and E0.6-2 (a requirement on one task; D-012 already binds) or for E0.6-9 (waits on E0.6-30).

EXACT EDITS THE ANSWERS CALL FOR IN PROTECTED DOCS (none made)
CLAUDE.md, "Read first" (E0.6-18): insert a new item 4 after the architecture.md line and renumber the rest to 5, 6, 7:
  4. `docs/threat-model.md`: attackers, assets, trust boundaries and findings. Derived from the docs above; it never outranks `architecture.md`.
CLAUDE.md, "After the answer" bullet (E0.6-18): append: An ADR recording an owner answer is accepted when written; one of implementation mechanics when its PR merges; a ★ ADR also needs consultant review; a replaced ADR is marked "Superseded by NNNN".
decisions.md: the four rows above after D-028, if approved.
architecture.md:19 (E0.6-6): replace the Non-goals sentence with: **Non-goals:** protecting a device that is compromised while unlocked, hiding that Zaru is being used from a network observer, protecting compatibility-mode tokens against the D-004 attacker, and the integrity of client code as delivered by app stores, package registries and operating systems (the developer's build verifies SDK artifacts against the release log).
architecture.md:12 (E0.6-6): property 2 then carries a caveat. The owner gave no wording; it needs one from the owner.
architecture.md:200 (E0.6-7): replace with: - **Web clients.** Code is served by a server; signed bundles (E12.11) come at M4, and web is labelled lower assurance. Until E12.11, D-002 holds on the web only if the code server and TLS are honest.
architecture.md:97-102 (E0.6-8): no edit now. The proof statement is corrected when OP-1 is resolved.
architecture.md:112 (E0.6-2): no edit now. "beyond the client's PIR fetch of a fresh Merkle path" may need rewording once E0.9 says how fetches are separated from sign-ins.
product.md:87 (E0.6-3): replace "Ciphertext namespaces are per tenant, and keys exist only on users' devices." with "Zaru attributes no read, write or sign-in to a tenant, and keys exist only on users' devices."
product.md:93 Notes cell: replace "Counted from nullifier volume, never from identities." with "Meter to be redesigned: Zaru attributes no sign-in to a tenant and sees no nullifier in strict mode (ADR-0042)."
product.md:94 Notes cell: replace "Developers see padded sizes in the console" with "Meter to be redesigned: Zaru attributes no write to a tenant (ADR-0042)".
product.md:95 Notes cell: replace "Compute-heavy; metered separately, with a cost estimator" with "Compute-heavy. Meter to be redesigned: Zaru attributes no read to a tenant (ADR-0042)".
The new meters themselves have no design; that waits on E0.6-31 (1).

FOR YOU TO DECIDE (not protected, not edited by me)
implementation-plan.md: I left it untouched. The answers suggest these edits: the E0.9 row gains the two requirements (ADR-0040, ADR-0041); E10.5 or E9.3 gains the required check (ADR-0043); E8.10 and E9.5 gain the web statement (ADR-0044). Until then the requirements on E0.9 are stated in the ADRs and at threat-model.md:569.

Full report: [local path removed]
