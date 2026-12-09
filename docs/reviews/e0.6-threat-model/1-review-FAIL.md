# E0.6 threat model: Review 1

_Copied from the `body` of the report message that agent `worker-zaru-e06-review` sent to the orchestrator at 2026-12-09T14:05:31Z, about branch `e0.6-threat-model` at `bfb6661`. Below the line the text is byte for byte the same, except that 1 absolute local path (a copy of the report on the author's machine) is replaced by `[local path removed]`._

---

E0.6 REVIEW — branch e0.6-threat-model (bfb6661) vs main (edb7400)

VERDICT: FAIL, narrowly. Two one-line ADR statements change the meaning of their source inside records marked Accepted (B1, B2). Everything else holds. Fix those two lines and the branch passes; the should-fix items can ride in the same commit.

WHAT I CHECKED
- Untouched files: `git diff main...e0.6-threat-model` is empty for CLAUDE.md, decisions.md, architecture.md, product.md, implementation-plan.md. The branch only adds docs/adr/ (40 files), docs/threat-model.md, and entries under "Open" in docs/owner-queue.md (its header is unchanged).
- ADR-0001 to 0028: by script, each record's Decision and Context quotes equal the D-0NN decision and reason cells of decisions.md character for character. 28 of 28 match. I read every Consequences line (113 lines) against its cited doc.
- ADR-0030 to 0038: by script, every table row is verbatim from architecture.md (ADR-0031's 3-row table is a trimmed copy). I read all prose against the source sections.
- Threat model: 311 `[A:n]` citations to 94 distinct architecture lines, 7 `[PR:n]` citations to 5 product lines, 39 distinct task IDs, 20 distinct decisions. I read every table row in sections 2 to 8 against the cited lines. All 94 lines exist and say what is claimed, except the items below. 26 quoted phrases: 23 verbatim, 2 are paraphrases in quote marks (N1), 1 is the document's own term.
- Owner queue: 58 `[A:n]` citations (38 distinct lines), all read; 21 quoted phrases, 20 verbatim, 1 is the entry's own proposal. All 18 entries have date, stop condition, question, blocks, options with pros and cons, recommendation, answer left open.

BLOCKERS
B1. docs/adr/0004-threat-model-number-theory-breaker.md:25. Says architecture.md "bans RSA, finite-field and elliptic-curve DH/DSA, pairings, ...". architecture.md:46 says "RSA, finite-field and elliptic-curve DH/DSA as a sole protection, pairings, ...". The qualifier is dropped. That qualifier is the whole subject of finding F-01 / E0.6-1, so an Accepted record now states option A as fact. ADR-0031:23 quotes the same line correctly, so the log contradicts itself. Confirmed by reading both lines.
B2. docs/adr/0032-components-and-what-each-learns.md:45. "The table is the baseline for the anonymity red team (E13.4): anything a component learns beyond its row is a break." No doc says this. It sets a red-team break rule (a break blocks merges) in an Accepted record, while E0.6-2 lists "E13.4 (what counts as a break)" as still open. Confirmed: searched architecture.md, the plan (E13 section) and CLAUDE.md; the sentence has no source.

SHOULD-FIX
S1. docs/adr/0034-sign-in-design.md:36. Says OP-7 is "met by the single global tree, published set-size metrics and a developer warning below a threshold". architecture.md:192 lists these under "Notes and candidate directions". The developer warning appears nowhere else. Candidate stated as settled.
S2. docs/adr/0029-adr-log-format.md:19, README.md:16-65, owner-queue.md:263-277. 37 records are marked Accepted under a rule that ADR-0029 (itself Proposed) invents, while E0.6-18 asks the owner who accepts an ADR. CLAUDE.md counts "accepted ADRs" among docs that settle questions. E0.6-18 does not tell the owner that 37 records already carry that status, and its option 1B ("the owner accepts every ADR") would be contradicted by them. Either say so in E0.6-18 or use a neutral status until answered.
S3. owner-queue.md:198-209 (E0.6-14), threat-model.md:499 (F-14). The entry omits the CLAUDE.md non-negotiable "Never rely on TLS for confidentiality or authentication (D-010)", which has no scope limit. Option B ("D-010 covers client traffic only") would contradict it as written; the cons do not say so. This reads as a conflict (stop condition 10, D-010 against D-020 in practice), not a plain clarification. The finding is real; it is understated.
S4. owner-queue.md:249 (E0.6-17 item 7), threat-model.md:502, adr/0005-hashing.md:28. States that 512 bits is given "for long-lived commitments and Merkle trees only", citing D-005. architecture.md:36 says "512-bit outputs for long-lived values" for hash, commitments, Merkle trees and KDF. `P` never rotates, so it is arguably covered. Overstated; cite [A:36] and narrow the item. The D-005 / [A:36] wording difference is itself unreported.
S5. threat-model.md:204 (T-6). "`k_id` never rotates" sits in the "Stated defence" column. It is not a defence; it makes the attack worse. Should read "None stated".
S6. threat-model.md:224 (C-10). Gives the revocation tag `SHAKE256("rev" ‖ s_d)` as a stated defence. architecture.md:186 lists it as a candidate direction under OP-1. It also fails against anyone holding the account keys, since `s_d` is derived from them (architecture.md:83, :153). See M3.
S7. threat-model.md:156 (R-4). Cites [A:129] for nullifiers stopping replay of writes. Line 129 describes the slot nullifier as a quota proof only. Replay protection is stated for sign-ins only ([A:109]).
S8. owner-queue.md:39 (E0.6-2). "the backend's requests are not hidden by OHTTP" is stated as fact. No doc says either way; D-014 covers "client traffic". Should read "no doc says they are".
S9. owner-queue.md:68 (E0.6-4 option A). The cons omit that one account per app install departs from architecture.md:81 ("changes every app's `sub`") and would need that doc changed. The recommended option should carry that cost.
S10. owner-queue.md:115-126 (E0.6-8), threat-model.md:493. Real and important, but it should cite OP-2 (architecture.md:187, "for an existing pseudonym"), which shows the docs expect a leaf-to-account tie that the statement lacks.

THE 18 FINDINGS
All 18 are real: for each I confirmed the cited lines and found no doc that settles it. None is wrong. Overstated in part: F-14 (S3, understated in fact), F-17 item 7 (S4), F-02 one sentence (S8). Borderline but fair: F-16 (the pairing design is explicit in architecture.md:145 and the residual risk is listed at :196; the entry says both, and option A covers "accept"), F-03 (the entry itself notes architecture.md outranks product.md, so the ranking settles which wins; the missing meter design is still a real gap). Wording is neutral; every entry has at least two options with pros and cons. No entry acts on its own recommendation.

NOTES
N1. threat-model.md:485 and :496 put "must not get sessions" and "must not get unbounded writes or sign-ins" in quote marks. Both are a table header joined to a cell (architecture.md:23, :27, :30), not quotes.
N2. "Seeded only from decisions.md and architecture.md" does not hold literally. Both deliverables also draw on the plan, product.md and CLAUDE.md, always labelled. F-03 rests on product.md, and F-05 and F-13 cite it. Many "stated defences" come from plan tasks (E14.3, E3.4, E15.6, E0.4, E15.3). The plan's own wording has no "only"; god to judge.
N3. adr/0001:27 says the colander reading is "a known and accepted risk". D-001 says "Known risk".
N4. ADR-0029:20 says 0030-0038 cover architecture.md "section by section". Three sections have no record: Threat model, Open protocol problems, Residual risks. ADR-0030 drops the third sentence of architecture.md:7; ADR-0031 drops the "Number-theory free?" column.
N5. Inferences in the threat model that no doc states (all reasonable, none marked as inference): line 50 (record now, decrypt later), line 60 (ML-DSA "Lattices"), line 346 ("in two ways only"), line 500 ("so a client cannot tell": the clock is not the reason; the address sequence is).
N6. threat-model.md:105 cites [A:60] for HPKE; "(PQ HPKE)" is on line 61 and the primitive on line 44.

THREATS AND CONFLICTS THE MODEL MISSED (notes)
M1. D-004 gives the attacker "unlimited memory". The kit passphrase's only hardening is Argon2id (architecture.md:42, :86), whose strength is memory cost. Not discussed (threat-model.md:62, :205).
M2. threat-model.md:52 says the attacker has factoring and discrete log only "by definition". D-004 says it "covers quantum computers", and D-009 budgets for Grover. No doc says whether the 128-bit proven soundness (D-006), the 32-byte QR commitment (architecture.md:143) or the unstated output lengths are classical or quantum figures. Not raised.
M3. Hostile revocation. Whoever holds the account keys (stolen kit, extracted keys) can derive every device secret and publish their revocation tags (architecture.md:153), locking the owner out. Falls under OP-3 but is not named, and C-10 implies the opposite.
M4. Nothing binds `app_id` in a proof to the app or web page that asked for it. A hostile host app or page could request a proof for another app's `app_id` and challenge. Adjacent to F-04 and F-05; not named.
M5. architecture.md:83 rotates `s_d` "when any device is revoked", so the remaining devices re-enroll together. That burst can link them. F-17 item 4 covers recovery only.
M6. Two of the "twelve smaller threats" are not small. Item 12: private reads against a malicious operator rest on lattices alone, against D-007's two-family reasoning. Item 8: a deceptive pairing QR code hands the attacker `k_id` and `k_data`. Each may deserve its own entry.
M7. Doc conflicts not raised: D-013 "append-only" against deletes (architecture.md:130); D-005 against architecture.md:36 (S4); architecture.md:17 drops "banned per pseudonym" from D-003(3); the plan's protected-path list (implementation-plan.md:283) omits CLAUDE.md and decisions.md, which CLAUDE.md lists.
M8. No attack row for the build pipeline, third-party dependencies or the release-signing key (F-06 covers store and registry delivery only). Also absent: witnesses colluding after M4, and a split view shown to a strict-mode backend, which is not anonymous and can be targeted.

DECIDING FOR THE OWNER
Apart from B1, B2, S1 and S2, nothing decides for the owner. ADR-0029 is the one agent decision; it is marked Proposed and argued as implementation mechanics.

NOT CHECKED
- No outside lookups: I did not verify platform or cryptography facts (WebAuthn PRF, KMS request signing, FIPS and RFC numbers) beyond what the repo docs say.
- Each entry's "Blocks" list: I confirmed every task ID exists in the plan, not that each task is truly blocked.
- Markdown rendering and link targets were not rendered, only read.
- Builder notes: not looked at, as instructed.

Nothing committed, changed or pushed. This report is also at [local path removed]
