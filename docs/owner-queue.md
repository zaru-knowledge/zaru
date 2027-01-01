# Owner queue

Use this file for requests to the owner until the GitHub repo exists (H1). After that, use issues in `zaru-knowledge/zaru` labelled `owner-needed`, and move any open entries from here into issues.

Each entry needs:
- a number;
- the date;
- the stop condition (see `CLAUDE.md`);
- the question;
- what it blocks;
- options with pros and cons;
- a recommendation;
- once answered, the answer and its date.

## Open

Entries E0.6-1 to E0.6-18 come from the threat model (task E0.6). Each matches a finding, F-01 to F-18, in [threat-model.md](threat-model.md) section 9. Entries E0.6-19 to E0.6-29 were added on 2026-12-09 after an independent review of the threat model, and match findings F-19 to F-29. Entries E0.6-30 and E0.6-31 follow from owner answers and have no finding of their own. Entries E0.6-32 and E0.6-33 come from the independent re-review (findings R3, R4 and R13), copied in [docs/reviews/e0.6-threat-model/](reviews/e0.6-threat-model/3-re-review-FAIL-narrow.md). Entries E0.6-34 to E0.6-38 come from the E0.6 red team (B2, S4, S5, S8, B1) and E0.6-39 from the third review (N6). PLAN-1 and PLAN-2 come from the plan review the owner asked for; PLAN-3 to PLAN-8 are its questions Q1 to Q6 (card HAG-67), copied from the card word for word. Thirty-seven entries were answered on 2026-12-09, up to 15:16:26Z, and are under "Answered"; E0.6-34 to E0.6-36 were answered "research first" and the research runs separately. E0.6-26 has answers for parts (a) and (b); part (c) was settled on 2026-12-10 when D-003 was approved on HAG-79, and the entry stays open for (d). E0.6-37, E0.6-38 and PLAN-3 to PLAN-8 were answered on 2026-12-09 (cards HAG-67 and HAG-70) and are under "Answered"; so is H1-2 (card HAG-17, "Free for now"). E0.6-34 to E0.6-36, E0.6-16 and PLAN-2 carry the owner's follow-up answers (cards HAG-58, HAG-63, HAG-64, HAG-65, HAG-70). OTK-1 records card HAG-75 (one-time keys), which had no entry. All of these were recorded by docs sync 1 ([reviews/docs-sync-1/0-change.md](reviews/docs-sync-1/0-change.md)). E0.6-39 was answered "No" on 2026-12-09 (card HAG-70) and is under "Answered". E0.1-14 comes from applying the answer to E0.1-12 (card HAG-59) and was answered on 2026-12-09; it is under "Answered". E1.1-1 to E1.1-10 come from task E1.1 ([ADR-0079](adr/0079-crypto-library-selection.md)); the owner answered all ten on 2026-12-09 (card HAG-74, "Approve all 10"), and they are under "Answered". E1.1-11 records the owner's confirmation, on the same card, of how that answer's note is enforced; it is under "Answered" too. References like `[A:46]` mean line 46 of `architecture.md`, and `[PR:93]` line 93 of `product.md`, at commit `c53b4a0` (the planning-docs commit; `edb7400` was its SHA-1 id before the SHA-256 conversion, mapped in [reviews/sha256-conversion.md](reviews/sha256-conversion.md)). E0.2-1 and E0.2-2 come from task E0.2 (CI, branch `e0.2-ci`); both were answered on 2026-12-09 (card HAG-73) and are under "Answered". E0.2-3 comes from the second review of E0.2 (B3); it was answered on 2026-12-09 (card HAG-73, third question) and is under "Answered". E0.4-1 and E0.4-2 come from task E0.4 (service skeleton, branch `e0.4-service-skeleton`); E0.4-3 comes from its first review and red team (fix 1, [reviews/e0.4-service-skeleton/2-fix-report.md](reviews/e0.4-service-skeleton/2-fix-report.md)). The owner answered all three on 2026-12-10 (card HAG-80: "Approve, with both exceptions", "Approve all four", "Approve"), and they are under "Answered".

E1.4-1 to E1.4-3 come from task E1.4 (branch `e1.4-aead-kdf-pad`, `zaru::aead`, `zaru::kdf`, `zaru::pad`). The branch implements each recommendation so the reviews can run, and does not merge before the answers. E1.4-4 and E1.4-5, and the additions to E1.4-2 and E1.4-3 marked "Added 2026-12-10", come from the E1.4 second review and red-team check 1 ([reviews/e1.4-aead-kdf-pad/](reviews/e1.4-aead-kdf-pad/2-fix-report.md)). E1.4-4 blocks E0.9 and E1.6, not the E1.4 merge. The owner answered E1.4-1 to E1.4-5 on 2026-12-10 (card HAG-81: "Approve all three", "Approve both", "Add the key fingerprint"), and they are under "Answered"; E1.4-4 is recorded as D-049. The domain-separation sub-question of E1.4-2 was not on the card and stays open as "E1.4-2 (sub-question)".

**Most urgent:** E0.6-26 part (d) bears on E0.9 (part (c) was settled when D-003 was approved on HAG-79). E0.1 and E0.2 (the protected-path list and the required checks) merged on 2026-12-09 without them; whether (d) is now moot under "protected by default" is for the owner.

### E0.6-26 — Four places where the docs disagree: which wording is right?

- **Date:** 2026-12-09
- **Stop condition:** 10, conflict between docs. Finding F-26.
- **Question:** For each of the four conflicts below, which wording does the owner intend, and which doc is corrected? In (a) to (c) `decisions.md` outranks `architecture.md`, so the decision wins as written until the owner says otherwise.
- **(a) Append-only against deletes.** D-013 says writes are "append-only", and the vault store is "append-only" [A:73]. But "A delete reveals a per-record delete preimage" [A:130], and E6.1 builds "deletes by preimage reveal". No doc says whether a delete removes ciphertext. *Blocks:* E6.1 ★, E2.4 ★, E0.9 (OP-5).
  - **a1. Deletes stay.** E0.9 states under OP-5 what "append-only" allows, and both docs are worded to match. *Pros:* keeps deletion, which OP-5 already plans for. *Cons:* D-013 may need rewording.
  - **a2. No deletes in the MVP.** *Pros:* D-013 holds as written. *Cons:* users cannot delete; [A:130], OP-5 and E6.1 change.
- **(b) Which outputs are 512 bits.** D-005 gives 512-bit outputs "for long-lived commitments and Merkle trees". `architecture.md` gives them "for long-lived values", in a row that covers the hash, commitments, Merkle trees and the KDF [A:36]. *Blocks:* E1.4, E2.2 ★, E0.9.
  - **b1. The wider wording is right:** every long-lived value, KDF outputs included, and E0.9 lists which values are long-lived. *Pros:* the stricter reading. *Cons:* D-005 is reworded; larger outputs bear on proving cost (OP-6).
  - **b2. D-005 is right as written:** commitments and Merkle trees only; [A:36] is narrowed. *Pros:* no change to `decisions.md`. *Cons:* the lengths of other long-lived values stay unstated (E0.6-17, item 7).
- **(c) The ban per pseudonym.** D-003(3) says abuse can only be "rate-limited anonymously or banned per pseudonym, never blocked by identity". `architecture.md` says "limited anonymously, never blocked by identity" [A:17] and leaves out the ban. *Blocks:* E0.9, E9.5; bears on E0.6-12.
  - **c1. D-003(3) is right;** [A:17] gains the ban. *Pros:* no change to `decisions.md`. *Cons:* none known; who applies the ban is still E0.6-12.
  - **c2. [A:17] is right;** D-003(3) loses the ban. *Pros:* Zaru never bans. *Cons:* changes `decisions.md`; apps lose a remedy D-003 gives them.
- **(d) The protected-path list.** `CLAUDE.md` (Merge policy) lists `CLAUDE.md` and `docs/decisions.md` as protected paths. The plan's list (Agent operating model) has neither. *Blocks:* E0.1 (CODEOWNERS and the protected-path list), E0.2 (required checks).
  - **d1. `CLAUDE.md` is right;** the plan's list gains both. *Pros:* the rules and the decisions stay under the stricter merge policy. *Cons:* none known.
  - **d2. The plan is right;** `CLAUDE.md` drops both. *Pros:* fewer protected paths. *Cons:* the operating rules and the binding decisions could change with one review.
- **Recommendation:** a1, b1, c1 and d1. In (c) and (d) the higher-ranked doc is simply the fuller one. In (a), deletion is already planned under OP-5. In (b), the wider wording is the safer one.
- **Answer (2026-12-09, card HAG-49, answered 2026-12-09T14:40:35Z):** The owner's answer, word for word:

  > Please do a review for what the best long-term solution would be as an SDK and a way for other companies/apps to integrate this easily into varying uses for secure data transfer, fetch, and uploads.

  The answer is free text and names no option. It asks for a review, so the entry stays open. A review is under way (branch `research-doc-conflicts`, `docs/research/doc-conflicts-sdk-review.md`); its options for each part come back to the owner on card HAG-49.

- **Answer to part (a) (2026-12-09, card HAG-49, its second question, answered 2026-12-09T14:53:02.289Z):** recorded in [ADR-0071](adr/0071-delete-levels-chosen-by-the-developer.md). The question as the card asked it:

  > **When an app deletes a user's record, what must Zaru guarantee?** This is conflict (a): D-013 says the vault is append-only, while the architecture and plan have deletes. The review you asked for is written; its independent check failed it on two points, both folded in below, and confirmed its sources.
  >
  > Why it matters to a company integrating the SDK: "delete" is part of create, read, update, delete, and a company may have legal duties to erase data. That legal side is a question for counsel, not something agents can advise on.
  >
  > What the check added:
  >
  > - If the server simply removes a record, other devices cannot tell "deleted" from "the server is hiding it". So removal must always leave a delete marker.
  > - Destroying a key means re-writing the surviving records in one burst, which can link them as one user's.
  >
  > The mechanism is designed in the protocol spec (E0.9) and reviewed by the consultants. Any option but the second changes the wording of D-013; I bring you that text to approve.

  The card's options:

  Option 1 (the card recommended it):

  > **Three kinds of delete, by purpose**
  >
  > A delete marker by default; removal of the stored ciphertext to free space, always with a marker; key destruction for erase-everything. Most useful to integrators. Most to design and audit.

  Option 2:

  > **Append-only, as D-013 says**
  >
  > A delete is only a marker. The encrypted data stays for good, storage grows, and a future key leak opens deleted records. Simplest and easiest to audit. An app with erasure duties may not be able to use it.

  Option 3:

  > **Marker plus removal, no key destruction**
  >
  > Covers ordinary deletes and storage. No erase-everything beyond deleting each record.

  Option 4:

  > **Ask counsel first**
  >
  > The erasure question joins the brief for counsel (H6); you choose after their answer. The API spec (E8.1) keeps delete open meanwhile.

  The owner's answer, word for word:

  > Determine the best solution such that the developer can determine what their definition of delete. Zaru as a system as a whole can attempt to securely delete at various levels.

  The answer is free text and names no option. Agent reading (in ADR-0071): the developer chooses which kind of delete an app uses, and Zaru offers secure deletion at several levels; E0.9 designs it under OP-5, and the D-013 wording comes to the owner to approve. Part (a) is settled as a direction.

- **Answer to part (b) (2026-12-09, card HAG-62, answered 2026-12-09T14:53:52.788Z):** recorded in [ADR-0072](adr/0072-hash-output-lengths-best-security-developer-choice.md). The question as the card asked it:

  > **Which values should use 512-bit hash outputs?** This is conflict (b): D-005 says long-lived commitments and Merkle trees; `architecture.md` says every long-lived value.
  >
  > Longer outputs give more margin against your D-004 attacker and cost size: bigger proofs, tokens and stored IDs. For an integrating company the one that matters most is the user ID an app stores for good.
  >
  > The reviewer corrected one claim in the research: a later change of length is hard but not impossible, because a shorter SHAKE256 output is the start of the longer one. Whatever you pick, the protocol spec (E0.9) confirms each length under your rule that every level counts against the D-004 attacker.

  The card's options:

  Option 1 (the card recommended it):

  > **Anything that binds or that others store**
  >
  > 512 bits for commitments, trees, user IDs, revocation tags and stored nullifiers. Keys stay 256 bits. D-005 wording is widened to say so; I bring you the text.

  Option 2:

  > **Commitments and Merkle trees only**
  >
  > D-005 as written. `architecture.md` is corrected to match. Smallest outputs.

  Option 3:

  > **Every long-lived value**
  >
  > The `architecture.md` wording. Largest sizes; D-005 is widened.

  Option 4:

  > **Let E0.9 set each length**
  >
  > No rule beyond HAG-40. The consultants propose a table and you approve it.

  The owner's answer, word for word:

  > Whichever answer has the best strong security and allows the end-user developer to decide.

  The answer is free text and names no option. Agent reading (in ADR-0072): it sets two tests, the strongest security and room for the developer to decide; E0.9 and the consultants propose a table of lengths with a floor, and the D-005 wording comes to the owner with it. Part (b) is settled as a direction.

- **Docs sync 1 on (c):** the batch in `decisions.md`, approved on HAG-79, words D-003 limit (3) as "banned per pseudonym by the app", following HAG-29 ("Bans belong to the app only", ADR-0051), and `architecture.md` now names the app ban. The entry said approving that row would settle (c), and the owner approved D-003 on HAG-79 ("Approve all 27"), so (c) is settled: the app may ban a user by their per-app pseudonym.
- **Still open:** part (d). Bearing on (d), since `main` was merged in: `CLAUDE.md`'s Merge policy now names `CLAUDE.md` and `docs/decisions.md` and points to `.github/protected-paths` as the full list, and the owner chose "Flip: protected by default" on E0.1-12 (under "Answered" below). Whether that settles (d), with the plan's list corrected to match, is for the owner to confirm; no answer to (d) is assumed here.

### H1-1 · How to hold the crates.io `zaru` and pub.dev `zaru_flutter` names
- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification) and 4 (public, irreversible action).
- **Question:** Both registries claim a name only by publishing, and both forbid publishing only to reserve a name (https://pub.dev/policy, https://rust-lang.github.io/rfcs/3463-crates-io-policy-update.html). Publishing is hard to undo: on crates.io a publish "is generally permanent" and the code "cannot be deleted" (https://doc.rust-lang.org/cargo/reference/publishing.html); on pub.dev a package "typically cannot be unpublished or deleted", with exceptions at the moderators' discretion, such as a package published by mistake and reported within 48 hours (https://pub.dev/policy). Should we wait for the first real release, publish a minimal genuine version early, or publish placeholders?
- **Blocks:** H1 completion for those two handles.
- **Options:**
  - Wait for E12.3 and E8.10. Pro: within policy, nothing public early. Con: a name could be taken.
  - Minimal genuine early release. Pro: holds the names sooner. Con: public before H6, and it may look like squatting.
  - Placeholders. Pro: immediate. Con: violates both policies, and it is a public stub.
- **Recommendation:** wait. Details in `docs/owner/H1-registrations.md`.

### H2-1 · No managed KMS supports SLH-DSA-SHAKE-256s
- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification); possibly 3 (binding decisions D-008 and D-020).
- **Question:** As of 2026-12-09, no provider's KMS documentation offers SLH-DSA-SHAKE-256s. Google Cloud offers only SLH-DSA-SHA2-128s, in software. AWS and Google offer ML-DSA-87. D-020 says keys live in KMS "where it supports" these algorithms, and E5.5 says "otherwise an ADR", but no doc says where SLH-DSA-SHAKE-256s keys (log heads, policy list, releases) live instead. Where should they live?
- **Blocks:** E15.2 (KMS adapters ADR), E4.1 (log head signing in production), H13 (key ceremony design).
- **Options:**
  - Cloud HSMs that customers program themselves, running a vetted SLH-DSA implementation. Pro: hardware protection, keeps D-008. Con: an HSM to operate, which D-020 tried to avoid; library vetting needed.
  - Offline or air-gapped signing machines for rarely signed items (policy list, releases), plus a separate solution for frequent log heads. Pro: strongest isolation for long-lived keys. Con: operational burden; log heads are signed often.
  - KMS-wrapped keys: the KMS encrypts the SLH-DSA key and signing runs in an isolated workload. Pro: managed key storage. Con: the private key leaves the KMS in use, which weakens "keys never leave KMS" (E5.5).
  - Wait for providers to add support. Pro: matches D-020 as written. Con: unknown timeline; blocks E4.1 in production.
- **Recommendation:** none yet. This is a security trade-off. Ask the PQ/protocol consultant (H4) for input, then decide; E15.2 records the result as an ADR. Details in `docs/owner/H2-cloud-accounts.md`.
- **Status, 2026-12-10:** no consultant is retained (HAG-82, D-048), so the input comes from a research note under the D-048 review instead; the decision stays with the owner.

### H4-1 · May one firm both consult (H4) and audit (H5)?
- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification).
- **Question:** CLAUDE.md and D-023 require independent review, but don't say whether a retained consultant's firm may also run the external audit. Seven firms appear on both the H4 and H5 shortlists: zkSecurity, Nethermind, Least Authority, Veridise, Trail of Bits, Quarkslab and Symbolic Software.
- **Blocks:** final choice of firms in H4 and H5.
- **Options:**
  - Strict separation. Pro: an independent audit of designs the consultant shaped. Con: shrinks an already small pool.
  - Allowed, with different teams inside the firm. Pro: larger pool. Con: weaker independence.
  - Allowed without conditions. Pro: simplest. Con: the auditor reviews its own advice.
- **Recommendation:** strict separation. The audit should test the design the consultants helped shape.
- **Status, 2026-12-10:** moot for now. On HAG-82 the owner chose no consultants (D-048), so no firm consults. If consultants are retained later, this question returns.

### H5-1 · Will external audit reports be published?
- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification).
- **Question:** D-022 says open source everything, but doesn't cover audit reports. Firms ask about publication when quoting. Publish every report in full, publish after fixes, or keep private?
- **Blocks:** the H5 first message and contracts.
- **Options:**
  - Publish in full after fixes. Pro: fits "verify, don't trust". Con: findings stay visible.
  - Publish a summary only. Pro: less exposure. Con: weaker public assurance.
  - Keep private. Pro: no exposure. Con: at odds with the product's promise.
- **Recommendation:** publish in full once high findings are fixed. It matches D-022's reasoning and product.md.

### H6-1 · Which entity publishes and operates Zaru, and in which jurisdiction?
- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification).
- **Question:** No doc names the legal entity (the owner personally or a company) or its jurisdiction. Counsel needs it for trademark ownership, the EAR notice, GDPR roles and lawful-access exposure.
- **Blocks:** the H6 engagement, and the trademark filings' owner field.
- **Options:**
  - Owner personally. Pro: fastest. Con: personal liability, and IP not held by an entity.
  - A new company, jurisdiction chosen with counsel. Pro: limited liability, clean IP ownership. Con: setup time and cost.
  - An existing entity. Pro: no setup. Con: unknown fit.
- **Recommendation:** ask counsel to advise on entity and jurisdiction as part of H6, before the trademark filing.

### E1.4-2 (sub-question) — KDF domain separation: label registry, fixed prefix, algorithm id

- **Date:** 2026-12-10
- **Stop condition:** 1 (clarification: a data format the docs do not settle). Split from E1.4-2 on 2026-12-10: the main question was answered on card HAG-81 ("Approve all three"), but this sub-question was added after the card was asked and was not on it. It blocks E0.9's derivations and the E1.8 vectors, not the E1.4 merge.
- **Added 2026-12-10: domain separation (review S4, red team S5).** The framing keeps KDF inputs apart from each other, but not from other SHAKE256 uses.
  - *Raw SHAKE256 against the KDF.* `zaru::kdf::shake256` (the raw function) is public, and a raw input that equals a KDF frame gives the KDF's output. A frame starts with a zero byte (the label length); the formulas in `architecture.md` start with ASCII tags, so no clash is known today. Proposed rule for E0.9: no raw SHAKE256 input in the spec may be able to equal a KDF frame, for example by never starting with a zero byte. The rule is now in the `zaru::kdf` module documentation.
  - *Labels.* Labels are free-form bytes. Two call sites that pick the same label and inputs get the same key, including for two different algorithms, because `derive_key` does not bind the algorithm the key is for.
  - **Sub-question:** should E0.9 (1) keep a registry of KDF labels, (2) add a fixed prefix to every KDF frame (for example the KDF's algorithm name and a version), and (3) bind the target algorithm id in `derive_key`? (2) and (3) change the frame, so they need this answer before E1.8 publishes vectors.
  - *Options:* all three. Pro: separation by construction, not by care. Con: a longer frame and a registry to keep. Or the registry alone. Pro: no format change. Con: separation rests on review of every label. Or none, relying on E0.9's formulas. Pro: simplest. Con: easy to get wrong later.
  - *Recommendation:* all three, with the registry in E0.9.

## Answered

### H4-2 · BSI advises against Classic McEliece in new designs (D-007)
- **Date:** 2026-12-09
- **Stop condition:** 3 (binding decision D-007).
- **Question:** BSI's notes dated 29 Sep 2026 say Classic McEliece "should currently no longer be used in new developments". Source: https://www.bsi.bund.de/SharedDocs/Downloads/EN/BSI/Crypto/Notes_Classic_McEliece.pdf?__blob=publicationFile&v=2. The same notes also say (exact quotes):
  - BSI reports that [Wei26] (https://eprint.iacr.org/2026/1984) stated key recovery at "between 2^99 and 2^102 operations" for the parameter sets TR-02102-1 recommends, below "the security level of at least 120 bits recommended in TR-02102"; "the most recent publications in particular have not yet completed a full peer-review process"; "So far, the results do not enable a practical attack".
  - Hybrid: McEliece combined "with a further key negotiated using a classical scheme" ... "At present, such a hybrid combination with Classic McEliece therefore still provides at least the security of the classical scheme."
  - "The recommendation on Classic McEliece will be revised in the next version of TR-02102-1 ... expected to be published in early 2027."

  Not from BSI: The cited paper was revised after those notes: its eprint page shows "2026-09-11: received" and "2026-10-06: last of 5 revisions" (read 2026-12-09, version 0.5). Its current abstract says (exact; exponents written as 2^n): "First, we lower the cost of a run to 2^89 to 2^98 bit operations. If every operation is charged for the memory that it addresses, at square-root cost, a run costs 2^107 to 2^117. This is our best estimate, and it is below the cost of generic decoding with free memory. The Classic McEliece security guide charges every operation for the whole memory. Under that rule a run costs 2^117 to 2^128, against 2^159 to 2^316 for generic decoding." On key recovery: "One rests on a theorem that we prove and needs 100 to 1400 runs. The other builds on the key recovery of GIJS26 and needs a single run." And: "None of this is close to practical, and a run at full size cannot be tested." Source: https://eprint.iacr.org/2026/1984

  This queue's own reading, not BSI's: D-007 pairs McEliece with ML-KEM-1024, not with a classical scheme, so BSI's hybrid sentence does not cover D-007 directly. Should D-007 be reviewed?
- **Blocks:** nothing yet. It affects E1.1, E1.2 and E3.3 (QR pairing is designed around McEliece key size) and the E0.9 spec.
- **Options:**
  - Keep D-007 unchanged. Pro: D-007's combiner is designed so that "both must break" (D-007 rationale); whether that holds for this combiner is for the PQ consultant to confirm, and BSI did not say it. Con: goes against a national agency's current advice; BSI will revise its guidance in early 2027.
  - Ask the H4 PQ consultant for an opinion before E1.1 pins libraries. Pro: expert input before any code depends on it. Con: needs H4 first.
  - Replace or add a second code-based KEM, such as HQC once standardized. Pro: follows BSI's preference. Con: changes a binding decision; HQC standard timing unverified.
- **Recommendation:** ask the PQ consultant (option 2) before E1.1 pins libraries, then decide under H7.
- **Answered, 2026-12-10T05:26:52Z (HAG-18):** "Which mature backup should sit next to ML-KEM in the key exchange?" Chosen: "ML-KEM + HQC" (option detail "different math family; wait for its standard (expected 2027)"). Applied: D-007 now reads ML-KEM-1024 + HQC-5, Classic McEliece registered and unbuilt (wording approved on HAG-18); ADR-0079 KEM pins; plan E1.2.
- **Wording approved, 2026-12-10T07:31:21Z (HAG-18):** "Approve the updated wording for your key-exchange decision (D-007)?" Chosen: "Approve the wording". The approved summary is quoted in D-007.
- **Answered, 2026-12-10T07:32:27Z (HAG-18):** "Until the HQC standard is final (expected 2027), may test builds use ML-KEM alone?" Chosen: "Yes, test builds only" (option detail "dev/beta use ML-KEM alone, clearly marked; production refuses it"). Applied: D-007; plan E1.2, E1.5, E14.2; `CLAUDE.md`.
- **Answered, 2027-01-01T20:41:41Z (HAG-18):** "Do public betas count as "test builds" that may use ML-KEM alone?" Chosen: "Betas allowed, contained" (option detail "betas may use ML-KEM alone, labelled to users, with separate keys from production, and their data is re-protected with the full pair when HQC ships"). Applied: D-007; `CLAUDE.md`; plan E1.2; crypto red-team checklist 11.4 (PR #21).
- **Status, 2026-12-10:** on HAG-82 the owner chose in-house research instead of consultants: "let's attempt to do our own research to determine the best way to go about this is". H4-2 now rests on agent research, `docs/research/mceliece-h4-2.md` (PR #6), and the owner's decision on it. No KEM code before then. *(Superseded 2026-12-10 by the HAG-18 answer above: the ML-KEM half and the combiner proceed (agent reading of the HAG-18 answer, pending review), ML-KEM pin on or after 2026-12-23; the HQC half waits for final FIPS 207.)*

### E0.4-1 — Approve the service skeleton's dependencies, one licence exception and one age exception?

- **Date:** 2026-12-10
- **Stop condition:** 1, clarification (adding dependencies, CLAUDE.md "Always ask"; E0.4 is the first Rust code in `services/`). From task E0.4, branch `e0.4-service-skeleton`.
- **Question:** The service skeleton needs dependencies that ADR-0079 (crypto only) does not cover. Approve these, or say what to change?
  1. **Direct dependencies**, exact pins, default features off: `axum =0.8.9` (HTTP router and server; features `http1`, `tokio`, `matched-path`), `tokio =1.54.1` (async runtime; `rt-multi-thread`, `net`, `macros`, `signal`, and since fix 1 `time` and `sync` for the idle timeout and connection cap of E0.4-3; features of the same crate, no new crate), `tracing =0.1.44` and `tracing-subscriber =0.3.23` (structured logging; `std`, `registry` only, no formatter, no env filter), and, for tests only, `tower =0.5.3` (`util`). Each is the newest of its line and at least 14 days old on 2026-12-09, the rule of ADR-0079 (E1.1-9). Since fix 1, only the workspace's own log crate `zaru-log` depends on `tracing` and `tracing-subscriber`; the skeleton does not. Since fix 2, `zaru-log` also depends directly on `libc =0.2.191` (default features off) for one call, `dup2`, which points stdin, stdout and stderr at `/dev/null` when a service starts (ADR-0081), and since fix 3 for two more, `setrlimit` and `prctl`, which turn off core dumps when a service starts (ADR-0081); that version was already in the graph through tokio and was approved with ADR-0079 (E1.1), and the lock file gains no crate. Metrics need no crate: the skeleton writes the Prometheus text format itself. The lock file holds 52 crates in all (`services/Cargo.lock`).
  2. **One licence exception:** `matchit 0.8.4`, axum's router, is "MIT AND BSD-3-Clause". BSD-3-Clause is not in the allow-list you chose with E1.1 (Apache-2.0, MIT, Unicode-3.0; E1.1-7). `services/deny.toml` allows it for `matchit` alone, pending this answer.
  3. **One age exception:** `pin-project-lite 0.2.19` (released 2026-12-02, under 14 days old). Every version from 0.2.7 to 0.2.18 is yanked and tokio needs at least 0.2.7, so no version meets the rule. The other young transitive versions were moved back with `cargo update --precise` (`http 1.5.0`, `hyper 1.13.0`, `hyper-util 0.1.21`, `memchr 2.8.3`, `serde_core` and `serde_derive 1.0.228`, `signal-hook-registry 1.4.8`, `sync_wrapper 1.0.2`).
- **Blocks:** merging E0.4, and with it E0.5 (emulator), E4.1, E6.1 and every service. Work on the branch can continue.
- **Options:**
  - **A. Approve all three as on the branch.** *Pros:* axum and tokio are the most used Rust server stack, permissively licensed and widely audited; the skeleton merges after review. *Cons:* about 50 third-party crates enter the services' build (D-038 puts dependencies in the threat model), and BSD-3-Clause joins the licences for one crate.
  - **B. Approve 1 and 3, refuse 2.** *Pros:* the licence list stays as chosen. *Cons:* axum cannot be used; a different router (or one written for Zaru) is needed, which is more code to review.
  - **C. Change named items.** *Pros:* your choice. *Cons:* another pass on the branch.
- **Recommendation:** A. BSD-3-Clause is a permissive licence with the same obligations as MIT plus a no-endorsement clause, and the exception names one crate; the age exception cannot be avoided while tokio needs pin-project-lite 0.2.7 or later.
- **Answered 2026-12-10T05:26:14Z (HAG-80):** the card asked "Approve the web-server libraries for Zaru`s servers (PR #8)?" Chosen:
  > Approve, with both exceptions

### E0.4-2 — Approve four privacy choices the service skeleton makes?

- **Date:** 2026-12-10
- **Stop condition:** 1, clarification (security and operations choices the docs do not settle). From task E0.4, branch `e0.4-service-skeleton`.
- **Question:** The docs say "never log identifiers, pseudonyms, nullifiers, IPs or per-user timing; a lint enforces the log schema; observability carries no identifiers" (threat model S-9). To meet that, the skeleton makes four choices the docs do not name. Approve them, or say which to change?
  1. **Metrics only on a separate admin listener**, never on the public one (default address loopback). A client that could poll request counters could time other users' requests.
  2. **No timestamp in log lines.** A time per event is per-request timing; the log collector's ingestion time is the only clock.
  3. **No latency metrics** (no histograms or per-request durations); request counts only, by route template and status class.
  4. **Library log events are dropped** (counted, not written): only events from Zaru code are written, because a library's messages may carry addresses this code cannot check.
  - *Note added by fix 1 (red team 1, N6):* "no timestamp" does not remove every clock. The collector times each line as it arrives, to within its flush interval, so a line written per request still times that request. The skeleton writes no line per request; the rule for services that follows is "never log per request", and each service's review checks it.
  - *Note added by fix 2 (red team 3, N2):* nothing in the code refuses a service that logs one line per request, so the collector's arrival stamps would give per-request timing for that service. The skeleton logs no request events. Fix 2 adds no code check for this: the rule "never log once per request" is written in `services/README.md` (starting a new service), and each service's review and red team check it. If you want a structural limit instead (for example, `zaru-log` refusing to emit from inside a request handler, or the collector stamping lines only to the minute), say so and it becomes a task.
- **Blocks:** merging E0.4. Work on the branch can continue.
- **Options:**
  - **A. Approve all four.** *Pros:* strictest reading of S-9. *Cons:* operators debug with less: no per-line time, no latency figures, no library messages.
  - **B. Allow coarse latency** (for example a histogram with wide buckets, served on the admin listener only). *Pros:* performance can be watched. *Cons:* an aggregate still leaks some timing when traffic is low.
  - **C. Change named items.**
- **Recommendation:** A for the MVP. Coarse latency can be added later as a reviewed schema change if E15.3 (observability) needs it.
- **Answered 2026-12-10T05:25:37Z (HAG-80):** the card asked "Approve four privacy defaults for every Zaru server?" Chosen:
  > Approve all four

### E0.4-3 — Approve the skeleton's connection limits: 30 s idle, 60 s per request, 1024 connections?

- **Date:** 2026-12-10
- **Stop condition:** 1, clarification (values the docs do not give). From the first review of E0.4 (should-fix 1, "no read or idle timeouts"), branch `e0.4-service-skeleton`, fix 1.
- **Question:** Every listener now closes a connection on which nothing is read or written for 30 seconds, closes it when a request goes 60 seconds from its first byte without a response (so trickling one byte at a time does not help), and holds at most 1024 connections at once (`services/skeleton/src/net.rs`, `Limits::default`). Approve these values, or give others?
- **Why:** without them one client can hold sockets open without limit (a slow or silent client, "slow-loris"). The review asked for the limit in the template and said the values are a choice for you.
- **What they do:** the idle timeout also bounds how long a handler may take before it answers (no bytes move meanwhile), and the request timeout bounds a whole request, upload included, until its response starts. The cap queues new connections once 1024 are open; it does not refuse them.
- **Blocks:** merging E0.4 (the values ship in the template every service copies). Work on the branch can continue.
- **Options:**
  - **A. Approve 30 s, 60 s and 1024.** *Pros:* common server defaults; a service can pass other `Limits`. *Cons:* a handler slower than 30 s, or an upload slower than 60 s, is cut off (proof generation is client-side, so none is planned).
  - **B. Other values,** or hyper's own header deadline in place of the request timeout. *Pros:* your choice. *Cons:* hyper's header deadline needs `hyper` and `hyper-util` as direct dependencies (both already in the lock file through axum).
- **Recommendation:** A. The OHTTP gateway (E14.2) sits in front and sets its own limits; these only stop one client holding the service's sockets.
- **Answered 2026-12-10T05:25:11Z (HAG-80):** the card asked "Approve the server connection limits?" Chosen:
  > Approve

### HAG82-1 · How long does the published spec stay open for outside comment?
- **Date:** 2026-12-10
- **Stop condition:** 1 (clarification). From the red team of PR #10 (N5): D-048 check (4), "the spec published openly in the public repo for outside comment", sets no comment window.
- **Question asked on HAG-82:** "How long should the published spec stay open for public comment before it is approved?" The owner replied: "What do you mean by this". A plain rewording went to the orchestrator: once the protocol spec is posted publicly, how long do we wait for outside comments before approving it and building on it?
- **Blocks:** nothing now; E0.9 drafting continues. It sets when an E0.9 part may be approved.
- **Options:**
  - No fixed wait: approve once the agent checks pass; fix later comments as they come. Pro: fastest. Con: outside readers may not have looked.
  - 2 weeks. Pro: a short window for outside readers. Con: small delay per part.
  - 30 days. Pro: common for public security reviews. Con: about a month per part.
- **Recommendation:** 2 weeks; the outside audit (H5) still comes before launch.
- **Answered 2026-12-10T05:25:53Z (HAG-82):** the reworded question: "When the protocol spec (the rulebook for how Zaru’s cryptography works) is posted publicly, how long do we wait for outside comments before approving it and building on it?" Chosen:
  > No fixed wait

  Option detail: "approve once our checks pass; fix later comments as they come". Applied in D-048 and `CLAUDE.md` (merge policy).


The owner gave these answers on the hive ASK board on 2026-12-09. Each is recorded word for word from the card, with the question as the card asked it where a card asked more than once, and with the ADR that records it. Where an answer chose an option, that option is quoted as the card showed it; text that comes from the entry and not from the card is labelled as entry text. Where an answer is free text, any reading of it is in the ADR under "How it is applied (agent reading, not owner words)".

### E0.6-37 — Does the MVP non-goal on withheld records also cover their secrecy effects?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (a security trade-off). From the E0.6 red team at `1c166fb`, finding S8. Follows [ADR-0056](adr/0056-integrity-rollback-availability-non-goal-for-mvp.md).
- **Question:** The owner made it a non-goal for the MVP that records may be "withheld, rolled back or lost" by a malicious server or relay. Withholding can also hurt secrecy: a server that withholds the record announcing a `k_data` rotation (E3.2), or revocation state, keeps honest devices writing new data under keys a thief already holds. Does the non-goal cover those secrecy effects too?
- **Why it is open:** The answer speaks of integrity, rollback and availability. It does not say whether withholding that lets a thief keep reading new data is waived with them. Read broadly, the non-goal could be cited to wave away a secrecy loss as "availability".
- **Blocks:** E3.2 (rotating `k_data` after a compromise), E7.2 (revocation), E0.9 (OP-3).
- **Options:**
  - **A. Availability only.** The non-goal covers lost, withheld or stale records as an availability matter. Their secrecy effects are not waived: E0.9 must show, under OP-3, how a device learns of a rotation or revocation it must not miss. *Pros:* keeps G5 honest after a compromise. *Cons:* more E0.9 design work; may need a part of rollback detection in the MVP.
  - **B. The non-goal covers them too, stated plainly.** The docs say that after a compromise, a malicious server can keep a thief reading new data until the user rotates from a device that sees the rotation. *Pros:* no new work. *Cons:* weakens what rotating `k_data` buys.
  - **C. Ask E0.9 and the consultants first,** together with the rollback-detection question already on E0.9. *Pros:* one study. *Cons:* E3.2 waits.
- **Recommendation:** A. The red team's fix is wording that keeps the secrecy effects out of the non-goal; nothing the owner said waives secrecy.
- **Meanwhile:** no task cites the ADR-0056 non-goal for these secrecy effects (ADR-0056, threat model S-13).
- **Answer (2026-12-09, recorded by docs sync 1):**

- **First answer** (card HAG-70, asked 2026-12-09T18:58:07.918Z, answered 2026-12-09T21:16:19.273Z). The question as the card asked it:

  > **Rogue or rolled-back records: is only availability excused?** The MVP (M3) does not promise to stop a server from withholding or rolling back records. Does that also excuse a *secrecy* loss, for example a hidden key rotation that lets a thief keep reading new data?

  The owner's answer, word for word:

  > Do some additional research to determine how to have higher availability with data while maintaining superior privacy and authentication.

  Free text; names no option.

- **Q1** (card HAG-70, asked 2026-12-09T21:32:25.484Z, answered 2026-12-09T21:36:33.487Z). The question as the card asked it:

  > **Q1. Rolled-back records: is only availability excused?** Research (`docs/research/availability-rollback.md`): each key change leaves an anonymous mark in Zaru`s public log, and a device uploads only after checking the log is recent.
  >
  > Caveats of option 1: after a key change, other devices hold new writes locally until re-paired (MVP); before outside checkers (M4) a server singling out one device could hide a key change from it for a while.

  Chosen option(s): "Availability only".

  The owner's answer, word for word:

  > Availability only

- **Q2** (card HAG-70, asked 2026-12-09T21:32:25.484Z, answered 2026-12-09T21:34:41.421Z). The question as the card asked it:

  > **Q2. May Zaru`s public log carry anonymous key-change marks, and later one fingerprint of the whole vault?** Each mark shows only that *some* account changed keys. Needs a change to D-019`s list.

  The owner's answer, word for word:

  > This seems complicated, break this down further

  Free text; names no option.

- **Q2a** (card HAG-70, asked 2026-12-09T21:34:58.043Z, answered 2026-12-09T21:36:16.669Z). The question as the card asked it:

  > **Q2a. Key-change marks (first release).** Example: a user removes a stolen phone; the app makes new keys and posts a random-looking number to Zaru`s public log. The user`s other devices look for it. If the server hides the key change so the thief`s phone keeps reading, the devices notice, because nobody can edit the public log.
  >
  > Outsiders see only "some account changed keys at 14:02". This is one of the three pieces behind "availability only" (Q1).

  Chosen option(s): "Yes, add key-change marks".

  The owner's answer, word for word:

  > Yes, add key-change marks

- **Q2b** (card HAG-70, asked 2026-12-09T21:34:58.043Z, answered 2026-12-09T21:35:53.552Z). The question as the card asked it:

  > **Q2b. Vault fingerprint (later, M4).** Each device can already spot changes to records it has seen. A fingerprint is one short number summing up all of a user`s records, posted to the log now and then. It lets a device prove the server deleted or rolled back records it never saw itself (e.g. written on another phone).
  >
  > Outsiders learn roughly how often some vault changes, never what is in it.

  Chosen option(s): "Yes, plan it for M4".

  The owner's answer, word for word:

  > Yes, plan it for M4
  >
  > Note: This can be implemented but this is also up to external app developer's desired implementation

- **Q3** (card HAG-70, asked 2026-12-09T21:32:25.484Z, answered 2026-12-09T21:33:43.526Z). The question as the card asked it:

  > **Q3. How old may a log check be before a device stops uploading?** Writes wait on the device meanwhile, not lost.

  Chosen option(s): "Developer chooses under a ceiling you set".

  The owner's answer, word for word:

  > Developer chooses under a ceiling you set

- **Q3 follow-up** (card HAG-70, asked 2026-12-09T21:33:52.724Z, answered 2026-12-09T21:34:08.895Z). The question as the card asked it:

  > **What ceiling should developers be held under for the log-check age, and what default if they set nothing?** The ceiling is the most a thief could read after a hidden key change. Shorter means more checks: more battery and data, and writes wait sooner while offline (they are not lost).

  Chosen option(s): "Ceiling 24 hours, default 15 minutes".

  The owner's answer, word for word:

  > Ceiling 24 hours, default 15 minutes

- **Q4** (card HAG-70, asked 2026-12-09T21:32:25.484Z, answered 2026-12-09T21:33:22.214Z). The question as the card asked it:

  > **Q4. May an app offer users an encrypted copy of their data stored where they choose (e.g. their own cloud drive)?** D-015 says the printed kit is the only MVP backup.

  Chosen option(s): "Not in the MVP".

  The owner's answer, word for word:

  > Not in the MVP

- **Q5** (card HAG-70, asked 2026-12-09T21:32:25.484Z, answered 2026-12-09T21:33:02.946Z). The question as the card asked it:

  > **Q5. Plan copies at independent storage operators after launch?** Protects against Zaru itself losing or hiding data; needs outside organizations and money, each approved by you separately.

  Chosen option(s): "Plan it for after M4".

  The owner's answer, word for word:

  > Plan it for after M4

- **Effect:** Reading for the docs: availability only, with the M3 set (research D1 to D5, D8(a)); W developer-set, default 15 minutes, ceiling 24 hours; key-change marks in M3 and a vault fingerprint planned for M4 as a developer option (both change D-019); no user-held export in the MVP; independent operators planned after M4. D-037, D-019, D-015, D-047 (approved on HAG-79) in `decisions.md` (docs sync 1).

### E0.6-38 — May a restating ADR become Accepted while an owner answer has changed its section?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (process). From the E0.6 red team at `1c166fb`, blocker B1.
- **Question:** Under the owner's answer "Keep the split" ([ADR-0054](adr/0054-status-of-restating-adrs.md)), records 0030 to 0038 become Accepted once their pull request merges and the consultants have reviewed them. Several now carry "Changed by" lines because later owner answers changed their sections, while `architecture.md`, which they restate, is not yet edited. May such a record become Accepted before `architecture.md` is edited?
- **Why it is open:** ADR-0054 does not cover the case. If accepted as they stand, they would be Accepted while still describing designs the owner overruled.
- **Blocks:** the status of ADR-0030, 0031, 0032, 0033, 0034, 0035, 0036 and 0037.
- **Options:**
  - **A. Not until `architecture.md` is edited and the record is updated to match.** *Pros:* no Accepted record describes an overruled design. *Cons:* those records wait on the protected-path edit.
  - **B. Accepted as the rule says, with the "Changed by" lines.** *Pros:* no new rule. *Cons:* an Accepted record and a later answer differ until the edit; stop condition 10 handles each case.
- **Recommendation:** A.
- **Answer (2026-12-09, recorded by docs sync 1):**

- **Question** (card HAG-70, asked 2026-12-09T18:58:07.918Z, answered 2026-12-09T21:15:31.623Z). The question as the card asked it:

  > **May ADRs 0030 to 0037 be marked Accepted before `docs/architecture.md` is updated?** These ADRs restate the architecture, and your later answers changed parts of them.

  Chosen option(s): "Not until architecture.md is edited".

  The owner's answer, word for word:

  > Not until architecture.md is edited

- **Effect:** ADR-0030 to ADR-0037 stay Proposed until this `architecture.md` edit (docs sync 1) is reviewed and merged.

### PLAN-3 — Compatibility mode: drop for good, or leave room for a later post-quantum path?

- **Date:** 2026-12-09
- **Stop condition:** 3, binding decisions (D-003, D-008, D-012, D-025). From plan review 1 (card HAG-67, Q1; asked 2026-12-09T19:06:14.704Z). Reasons and the pros and cons of each option: [research/plan-simplification.md](research/plan-simplification.md), section 8, Q1.
- **Question, as the card asked it:**

  > **Compatibility mode: drop for good, or leave room for a later quantum-safe version?** Plan review: `docs/research/plan-simplification.md` (branch `plan-review-1`). Your answer removed the elliptic-curve token. A standard-shaped token signed only with a post-quantum signature could come back later if verifier libraries support it. Decisions touched: D-003(1), D-008, D-012, D-025.

- **Options, as the card showed them:**

  Option 1 (the card recommended it):

  > **Strict only now, room for a later post-quantum compatibility path**
  >
  > D-012 is reworded; nothing is built for it in the MVP (M3).

  Option 2:

  > **Drop compatibility mode for good**
  >
  > D-012 is removed.

- **Rows touched (agent list):** D-003(1), D-008 ("such as tokens"), D-012, D-025; consistent with D-017 (the server SDK becomes mandatory) and D-019 (the OIDC key in the log goes; `architecture.md` names it).
- **Blocks:** the wording of D-012, D-003 limit (1) and D-025 ("both modes"; plan task E9.1 already says strict mode is the only mode in the MVP); whether deferred rows E5.2 and E5.4 stay or go.
- **Recommendation:** option 1. It keeps D-004 whole today and leaves room, behind the same interface, for a later path that uses only post-quantum signatures.
- **Answer (2026-12-09, recorded by docs sync 1):**

- **Question** (card HAG-67, asked 2026-12-09T19:06:14.704Z, answered 2026-12-09T20:19:56.709Z). The question as the card asked it:

  > **Compatibility mode: drop for good, or leave room for a later quantum-safe version?** Plan review: `docs/research/plan-simplification.md` (branch `plan-review-1`). Your answer removed the elliptic-curve token. A standard-shaped token signed only with a post-quantum signature could come back later if verifier libraries support it. Decisions touched: D-003(1), D-008, D-012, D-025.

  Chosen option(s): "Drop compatibility mode for good".

  The owner's answer, word for word:

  > Drop compatibility mode for good

- **Effect:** D-012 removed, D-003 limit (1) removed, D-025 strict only (docs sync 1; approved on HAG-79).

### PLAN-4 — One signature scheme (SLH-DSA only) instead of two?

- **Date:** 2026-12-09
- **Stop condition:** 3, binding decisions (D-008, D-020). From plan review 1 (card HAG-67, Q2; asked 2026-12-09T19:06:14.704Z). Reasons and the pros and cons of each option: [research/plan-simplification.md](research/plan-simplification.md), section 8, Q2.
- **Question, as the card asked it:**

  > **One signature scheme instead of two?** With the elliptic-curve token gone, nothing needs ML-DSA-87. Zaru could use SLH-DSA (hash-based, the most conservative) for every signature. ML-DSA would stay a registered option, not built. Needs the backend to prove itself with its certified key-exchange key, and a home for SLH-DSA keys (H2-1). Changes D-008, D-020.

- **Options, as the card showed them:**

  Option 1 (the card recommended it):

  > **SLH-DSA only; ML-DSA registered, not built**
  >
  > Simpler, one scheme to audit; SLH-DSA signatures are larger and slower.

  Option 2:

  > **Keep both**
  >
  > No change to D-008.

- **Rows touched (agent list):** D-008, D-020; tied to owner-queue entry H2-1 and to the strict-channel research ([ADR-0074](adr/0074-strict-mode-backend-key-research-first.md)).
- **Blocks:** whether E1.3 builds ML-DSA-87; E15.2 and H2-1 (key custody).
- **Recommendation:** option 1, applied only once its gate holds (agent text, red team of plan review 1): the strict-mode channel must authenticate the backend by decapsulating with its certified key-exchange (KEM) key, which is still a research candidate under ADR-0074. If that research settles on a per-handshake signature instead, this question comes back to you before anything changes. E10.1 must then prove implicit authentication, resistance to key-compromise impersonation and forward secrecy for that channel.
- **Answer (2026-12-09, recorded by docs sync 1):**

- **First answer** (card HAG-67, asked 2026-12-09T19:06:14.704Z, answered 2026-12-09T20:14:52.594Z). The question as the card asked it:

  > **One signature scheme instead of two?** With the elliptic-curve token gone, nothing needs ML-DSA-87. Zaru could use SLH-DSA (hash-based, the most conservative) for every signature. ML-DSA would stay a registered option, not built. Needs the backend to prove itself with its certified key-exchange key, and a home for SLH-DSA keys (H2-1). Changes D-008, D-020.

  The owner's answer, word for word:

  > what was the planned signature scheme and why would this be better than or worse than the one signature scheme?

  Free text; names no option.

- **Re-asked with the explanation** (card HAG-67, asked 2026-12-09T20:15:08.470Z, answered 2026-12-09T20:18:44.472Z). The question as the card asked it:

  > **One signature scheme or two? (answering your question)**
  >
  > **Planned today (D-008):** two schemes. **SLH-DSA** signs anything long-lived: the public log, the algorithm list, releases. **ML-DSA-87** signs only where size matters: it was for the login token, which is now gone with compatibility mode.
  >
  > - **SLH-DSA** rests only on hash functions, the most trusted building block. Signatures are big (about 30 KB) and slow to make.
  > - **ML-DSA-87** rests on lattice math (newer, also quantum-safe). Signatures are smaller (about 4.6 KB) and fast; cloud key vaults support it today.
  >
  > **SLH-DSA only:** better: one less thing to build, test and audit, and every signature rests on hashes alone. Worse: bigger, slower signatures, and no cloud key vault holds SLH-DSA keys yet (your key-storage question H2-1). It applies only once the backend-key research shows the backend can prove itself without a signature.
  >
  > **Keep both:** better: fast small signatures if a future use needs them, cloud vault support. Worse: a second scheme with nothing to sign today.

  The owner's answer, word for word:

  > if SLH-DSA is quantum resistant, then let's go with SLH-DSA as one signature

  Free text; names no option.

- **Effect:** The condition holds: SLH-DSA is a NIST post-quantum standard (FIPS 205) resting on hashes only. D-008, D-020 (docs sync 1; approved on HAG-79).

### PLAN-5 — Web release timing: M4 with signed bundles, or signed bundles pulled into M3?

- **Date:** 2026-12-09
- **Stop condition:** 3, binding decisions (D-016; D-032 as approved, changed by [ADR-0078](adr/0078-no-web-release-until-signed-bundles.md)). From plan review 1 (card HAG-67, Q3; asked 2026-12-09T19:06:14.704Z). Reasons and the pros and cons of each option: [research/plan-simplification.md](research/plan-simplification.md), section 8, Q3.
- **Question, as the card asked it:**

  > **Web release timing.** You chose no web release until signed bundles exist. The plan puts the web SDK release with signed bundles (E12.11) at launch (M4) and rewords D-016.

- **Options, as the card showed them:**

  Option 1 (the card recommended it):

  > **Web at M4 with signed bundles; reword D-016**
  >
  > MVP (M3) ships iOS and Android.

  Option 2:

  > **Pull signed bundles into M3**
  >
  > Web in the MVP; more work before M3.

- **Rows touched (agent list):** D-016, D-032 (approved on HAG-51; now in the table), D-010.
- **Blocks:** the wording of D-016 and D-032; the milestone of E12.11 and of the web release (E8.10, E12.4).
- **Recommendation:** option 1. It is what the owner's chosen option on HAG-51 described ("This moves web out of the first release").
- **Answer (2026-12-09, recorded by docs sync 1):**

- **Question** (card HAG-67, asked 2026-12-09T19:06:14.704Z, answered 2026-12-09T20:13:58.988Z). The question as the card asked it:

  > **Web release timing.** You chose no web release until signed bundles exist. The plan puts the web SDK release with signed bundles (E12.11) at launch (M4) and rewords D-016.

  Chosen option(s): "Web at M4 with signed bundles; reword D-016".

  The owner's answer, word for word:

  > Web at M4 with signed bundles; reword D-016

- **Effect:** D-016 and D-032 (docs sync 1; approved on HAG-79).

### PLAN-6 — Zero-knowledge authorization: who may issue attributes in the MVP?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (scope and a security trade-off). From plan review 1 (card HAG-67, Q4; asked 2026-12-09T19:06:14.704Z). Reasons and the pros and cons of each option: [research/plan-simplification.md](research/plan-simplification.md), section 8, Q4.
- **Question, as the card asked it:**

  > **Zero-knowledge authorization: who may issue the attributes a user proves (for example "is a paying member")?** The review found it fits the MVP (M3) if kept narrow. Estimated cost: 8-12 agent-weeks for the new tasks (15-22 including design, formal model and red team) and about a quarter to a third more audit scope for the circuits.

- **Options, as the card showed them:**

  Option 1 (the card recommended it):

  > **Only the app`s own backend, in the MVP**
  >
  > Narrow and fits M3; other issuers later. Cost the red team found: the backend that issues the attribute also checks the proof, so a weak design could let it link a proof to the user (few users per group, tiny attribute sets, the same session). E0.9 must design against that, with a minimum group size.

  Option 2:

  > **Any issuer**
  >
  > More flexible; larger design and audit; risks M3.

- **Rows touched (agent list):** D-002, D-003(2), D-006, D-030 (approved; now in the table); D-019 if E0.9 puts issuer roots in the log.
- **Blocks:** E0.9 part 4, E2.7, E5.8 and E8.12 (scope); the plan's issuer statements, which read "per the owner's answer to Q4 (open)" until answered.
- **Recommendation:** option 1, with the cost the card states: the backend that issues the attribute also checks the proof, so E0.9 must design against linking (published, rate-limited issuer roots, a minimum group size per attribute value, challenge and nullifier rules, and a transport that does not tie the proof to the signed-in session). Whether zero-knowledge authorization is built in M3 at all is asked separately on hive card HAG-70 (last question, open).
- **Answer (2026-12-09, recorded by docs sync 1):**

- **Question** (card HAG-67, asked 2026-12-09T19:06:14.704Z, answered 2026-12-09T20:13:47.168Z). The question as the card asked it:

  > **Zero-knowledge authorization: who may issue the attributes a user proves (for example "is a paying member")?** The review found it fits the MVP (M3) if kept narrow. Estimated cost: 8-12 agent-weeks for the new tasks (15-22 including design, formal model and red team) and about a quarter to a third more audit scope for the circuits.

  Chosen option(s): "Only the app`s own backend, in the MVP".

  The owner's answer, word for word:

  > Only the app`s own backend, in the MVP

- **Effect:** D-043 (docs sync 1; approved on HAG-79).

### PLAN-7 — May the PIR spike cost a whole-shard download option?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (scope of E11.1; D-013 only if the option later becomes the default). From plan review 1 (card HAG-67, Q5; asked 2026-12-09T19:06:14.704Z). Reasons and the pros and cons of each option: [research/plan-simplification.md](research/plan-simplification.md), section 8, Q5.
- **Question, as the card asked it:**

  > **May we cost a simpler private-read option?** Today private reads use PIR (private information retrieval, lattice-based). Without it Zaru would learn which records each user reads. A whole-shard download hides that with no lattice assumption, at a bandwidth cost. Costing only; you decide after.

- **Options, as the card showed them:**

  Option 1 (the card recommended it):

  > **Yes, cost it in E11.1, decide after**
  >
  > PIR stays the plan meanwhile.

  Option 2:

  > **No**
  >
  > Keep PIR only.

- **Rows touched (agent list):** D-013 ("lattice-based") only if the option later becomes the default; none now. Relates to [ADR-0063](adr/0063-pir-second-assumption-question.md).
- **Blocks:** the scope of E11.1.
- **Recommendation:** option 1. Costing changes nothing; PIR stays the plan.
- **Answer (2026-12-09, recorded by docs sync 1):**

- **First answer** (card HAG-67, asked 2026-12-09T19:06:14.704Z, answered 2026-12-09T20:12:38.206Z). The question as the card asked it:

  > **May we cost a simpler private-read option?** Today private reads use PIR (private information retrieval, lattice-based). Without it Zaru would learn which records each user reads. A whole-shard download hides that with no lattice assumption, at a bandwidth cost. Costing only; you decide after.

  The owner's answer, word for word:

  > reword the question, i dont understand

  Free text; names no option.

- **Reworded question** (card HAG-67, asked 2026-12-09T20:12:49.139Z, answered 2026-12-09T20:13:23.616Z). The question as the card asked it:

  > **Reworded: when a user opens their saved data, should we also price out a simpler way to hide *which* data they open?**
  >
  > Today the plan hides it with a special lookup method (PIR). The server answers without learning which item was asked for. It works well, but it is complex and rests on one family of math (lattices).
  >
  > The simpler way: the app downloads a whole batch of items and picks what it needs on the phone. The server cannot tell which one was wanted. It costs more data per read, but the protection rests on nothing beyond the encryption Zaru already uses.
  >
  > This only asks for a cost estimate (data use, speed, build time); you choose later.

  Chosen option(s): "Yes, estimate the simpler way too".

  The owner's answer, word for word:

  > Yes, estimate the simpler way too
  >
  > Note: it's essentially up to the developer, but both options sound good

- **Effect:** E11.1 costs the whole-batch download beside PIR; PIR stays the plan until the owner chooses.

### PLAN-8 — Developer choices: only options at or above the security floor?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (a security trade-off and developer experience). From plan review 1 (card HAG-67, Q6; asked 2026-12-09T19:06:14.704Z). Reasons and the pros and cons of each option: [research/plan-simplification.md](research/plan-simplification.md), section 8, Q6.
- **Question, as the card asked it:**

  > **Developer choices: only options at or above the security floor?** Developers choose per use case among options; may they pick ones below the floor E0.9 sets (for example "trust the first key you see"), clearly labelled?

- **Options, as the card showed them:**

  Option 1 (the card recommended it):

  > **Only at or above the floor**
  >
  > Every option meets the minimum; weaker ones are never offered.

  Option 2:

  > **Allow weaker options, labelled**
  >
  > More flexible; SDK shows a warning.

- **Rows touched (agent list):** none reworded. Bears on [ADR-0059](adr/0059-security-levels-count-against-d-004-attacker.md) and D-036 (approved on HAG-79) (fix report 2).
- **Blocks:** the floor E0.9 sets for every developer-selectable option; E1.5 (algorithm registry), E9.4 (console choices) and the research candidates `BackendTrust` and `KeyCustody`.
- **Recommendation:** option 1. One floor everywhere; the strict-channel research recommends the same (no trust on first use).
- **Answer (2026-12-09, recorded by docs sync 1):**

- **Question** (card HAG-67, asked 2026-12-09T19:06:14.704Z, answered 2026-12-09T20:11:48.231Z). The question as the card asked it:

  > **Developer choices: only options at or above the security floor?** Developers choose per use case among options; may they pick ones below the floor E0.9 sets (for example "trust the first key you see"), clearly labelled?

  Chosen option(s): "Only at or above the floor".

  The owner's answer, word for word:

  > Only at or above the floor

- **Effect:** D-045 (docs sync 1; approved on HAG-79). Same intent as HAG-64's "No" to a trust-first-key option.

### H1-2 · Paid plans for Docker Hub and GitHub
- **Date:** 2026-12-09
- **Stop condition:** 6 (money).
- **Question:** A Docker Hub organization needs at least the Team plan ($15 per user per month annual, $16 monthly; https://www.docker.com/pricing/; a minimum seat count is UNVERIFIED). GitHub rulesets and protected branches on private repos need GitHub Team ($4 per user per month; https://github.com/pricing). Approve both now, GitHub only now, or neither?
- **Blocks:** the Docker Hub namespace `zaruknowledge` (H1); merge-policy enforcement on the private repo (E0.2).
- **Options:**
  - Both now. Pro: all handles held in week 1. Con: Docker spend before any image exists.
  - GitHub now, Docker later. Pro: no early Docker spend. Con: the namespace is not held.
  - Neither. Pro: no spend. Con: E0.2 enforcement impossible while private; no Docker namespace.
- **Recommendation:** both now. Details in `docs/owner/H1-registrations.md`.
- **Answer (2026-12-09, recorded by docs sync 1):**

- **First answer** (card HAG-17, asked 2026-12-09T13:56:25Z, answered 2026-12-09T14:23:46.435Z). The question as the card asked it:

  > **Do you approve paid plans for GitHub and Docker Hub?** Checked at the source by an independent reviewer:
  >
  > - GitHub Team is $4 per user per month, and rulesets on a private repo need a paid plan (Pro, Team or Enterprise). Without it the merge policy cannot be enforced while the repo is private.
  > - A Docker Hub organization needs the Team plan or higher: $15 per user per month billed yearly, $16 monthly. The earlier "at least 2 seats" is not on the Docker pricing page and is unverified.

  The owner's answer, word for word:

  > How many users do we need for GitHub? I'm the only Human in the loop. How about for Docker Hub? Do we need these right now for development efficiency with agents?

  Free text; names no option.

- **Second ask** (card HAG-17, asked 2026-12-09T14:25:49.199Z, answered 2026-12-09T14:29:08.960Z). The question as the card asked it:

  > **Do you approve GitHub Team for one seat once the repo is pushed, and leave Docker Hub for later?** Answers to your questions:
  >
  > - **GitHub seats:** GitHub bills per organization member. You are the only member, and agents push with your token, so that is one seat: about `$4` a month. Not checked at the source: whether one seat is the minimum. The checkout page shows it before you pay.
  > - **Docker Hub seats:** `$15` per user per month, so one seat if you are the only member. A seat minimum is unverified.
  > - **Needed now?** Neither makes agents faster. GitHub Team lets GitHub itself refuse a merge that skips review on a private repo; until then only the agents' stand-in checks (HAG-7) hold the policy. It starts to matter when the repo is pushed and CI (E0.2) is set up. Docker Hub is needed only when the first container image is published (infra, E0.3 or later).

  The owner's answer, word for word:

  > Is it possible to do things for free for now? Would that just create some minor bottlenecks?

  Free text; names no option.

- **Third ask** (card HAG-17, asked 2026-12-09T14:29:51.950Z, answered 2026-12-09T14:30:09.799Z). The question as the card asked it:

  > **Shall we stay on the free plans for now?** Yes, it is possible, and it slows nothing down.
  >
  > - **What you lose on free GitHub with a private repo:** GitHub will not block a merge that skips review, and `CODEOWNERS` is not enforced. CI still runs and reports, but as information only. The merge policy then rests on the agents following it (HAG-7) and on me being the only one who merges.
  > - **How much the paid plan would add today:** little. Agents push with your token, and that token can change repo settings, so a ruleset would not stop whoever holds it. This is my understanding, not checked at the source.
  > - **When it starts to matter:** when a second person joins, or outside pull requests arrive. Once the repo is public (H12) rulesets are free.
  > - **Docker Hub:** nothing needs it until the first container image is published.

  Chosen option(s): "Free for now".

  The owner's answer, word for word:

  > Free for now

- **Effect:** Free plans for now. Card HAG-76 (GitHub does not enforce reviews on the private free repo) asked this again: on its second question the owner chose "Go public now, after a history scan for secrets" (2026-12-09T23:38:04Z). Going public is pending; its third question is unanswered.

### OTK-1 — One-time keys: four questions (research `docs/research/one-time-keys.md`)

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (security trade-offs). Card HAG-75; recorded here by docs sync 1 because no queue entry existed.
- **Answer (2026-12-09):**

- **Q1** (card HAG-75, asked 2026-12-09T21:27:16.662Z, answered 2026-12-09T21:38:08.460Z). The question as the card asked it:

  > **Q1. New keys vs the paper recovery kit.** If Zaru makes new data keys after a phone is lost or removed, the old printed kit no longer opens anything written afterwards (per app). What should happen?

  Chosen option(s): "Prompt a new kit after each re-key".

  The owner's answer, word for word:

  > Prompt a new kit after each re-key

- **Q2** (card HAG-75, asked 2026-12-09T21:27:16.662Z, answered 2026-12-09T21:37:31.140Z). The question as the card asked it:

  > **Q2. Old data after a re-key:** re-lock older records under the new keys?

  Chosen option(s): "Yes, slowly in the background".

  The owner's answer, word for word:

  > Yes, slowly in the background

- **Q3** (card HAG-75, asked 2026-12-09T21:27:16.662Z, answered 2026-12-09T21:36:58.209Z). The question as the card asked it:

  > **Q3. Delete that truly destroys.** For apps that chose "erase everything" deletes (HAG-49), give each record its own key that is destroyed on delete?

  Chosen option(s): "Yes".

  The owner's answer, word for word:

  > Yes

- **Q4** (card HAG-75, asked 2026-12-09T21:27:16.662Z, answered 2026-12-09T21:36:45.265Z). The question as the card asked it:

  > **Q4. Should an app`s user identifier change over time?** The app is meant to know its user; apps already cannot link users to each other; a changing id breaks bans.

  Chosen option(s): "No rotation".

  The owner's answer, word for word:

  > No rotation

- **Effect:** D-042 and D-015 (approved on HAG-79); plan rows E3.5, E6.7; E0.9 parts 1 and 2.

### E0.6-1 — Is the ban on RSA and elliptic curves absolute?

- **Date:** 2026-12-08
- **Stop condition:** 10, conflict between docs. Finding F-01.
- **Question:** May RSA or elliptic-curve crypto be used anywhere as an extra layer that nothing depends on, or is it banned outright apart from TLS and the compat ES256 token?
- **Why it is open:** `architecture.md` bans them "as a sole protection" [A:46], and D-011 says hardware P-256 keys are "never the only protection". Both read as allowing an extra layer. `CLAUDE.md` says "no RSA, no finite-field or elliptic-curve DH/DSA" and lists TLS and the compat ES256 token as the only classical pieces allowed. D-007 refuses an X25519 hybrid.
- **Blocks:** E1.1 (which libraries may be pinned), E3.1 (whether a Secure Enclave or StrongBox P-256 key may be used at all, for example as a second wrap or for attestation).
- **Options:**
  - **A. Banned outright,** except TLS and the compat token. *Pros:* one rule, easy to lint; nothing classical can become load-bearing by accident; matches D-007. *Cons:* no hardware P-256 key even as a second layer; the wording at [A:46] would need fixing.
  - **B. Allowed as an extra layer** when a number-theory-free layer already gives the full guarantee alone. *Pros:* platform features stay usable. *Cons:* each use must be shown not to be load-bearing; more red-team surface; the wording in `CLAUDE.md` would need fixing.
- **Recommendation:** A. It is the stricter reading, it matches D-007, and a lint can check it.
- **Answer (2026-12-09, card HAG-15, answered 2026-12-09T14:25:00Z):** recorded in [ADR-0046](adr/0046-rsa-and-elliptic-curves-banned-outright.md). The owner's answer, word for word:

  > Banned outright
  >
  > Note: We must assume that current day popular encryption methods are obsolete and have to rely on stronger encryption; thereby banning outright.

  The option the owner chose, as the card showed it, word for word:

  > **Banned outright**
  >
  > Except TLS and the compat token. One rule a lint can check, matches D-007. No hardware P-256 key even as a second layer; one line in `architecture.md` needs fixing.

  Entry text, not shown on the card: option A's clause "the wording at [A:46] would need fixing". The card said "one line in `architecture.md` needs fixing". The owner's note is applied as described under "How it is applied (agent reading, not owner words)" in the ADR.

  Later change: the exception for the compat token ended by the owner's answer to PLAN-1 ([ADR-0076](adr/0076-no-elliptic-curve-signatures-anywhere.md)); TLS remains the only exception.

### E0.6-2 — What may Zaru learn about a strict-mode sign-in?

- **Date:** 2026-12-08
- **Stop condition:** 10, conflict between docs. Finding F-02.
- **Question:** D-012 says that in strict mode Zaru "isn't contacted and learns nothing". Is that the requirement, or may Zaru see an anonymous Merkle-path fetch and the backend's requests for log roots?
- **Why it is open:** [A:13] says Zaru "doesn't learn that a sign-in happened at all". [A:112] says the client makes a PIR fetch of a fresh Merkle path. [A:109] has the backend verify against a log-consistent root, which it must get from Zaru's log. A fetch at sign-in time tells Zaru that some sign-in is happening. No doc says the backend's requests are hidden by OHTTP; D-014 covers "client traffic".
- **Blocks:** E0.9 (the strict protocol), E5.3, E12.3 (how the server SDK gets roots), E13.4 (what counts as a break), E9.5 (how the guarantee is worded).
- **Options:**
  - **A. Keep the wording and make it true.** The spec separates path and root fetches from sign-ins, for example by fetching on a schedule. *Pros:* D-012 holds as written. *Cons:* the spec needs rules for how stale a root may be, which delays revocation; ties in with E0.6-10.
  - **B. Reword the guarantee** to what the design gives: Zaru learns nothing about who signed in or to which app, but may see that an anonymous client fetched a path. *Pros:* simple and honest. *Cons:* weakens D-012 and [A:13]; changes `decisions.md`.
- **Recommendation:** A. D-012 is binding and is the product promise; the spec should say exactly how it is met.
- **Answer (2026-12-09, card HAG-22, answered 2026-12-09T14:02:32Z):** recorded in [ADR-0041](adr/0041-strict-mode-wording-stands.md). The owner's answer, word for word:

  > Keep the wording and make it true

  The option the owner chose, as the card showed it, word for word:

  > **Keep the wording and make it true**
  >
  > The spec separates fetches from sign-ins, for example on a schedule. D-012 holds. Needs rules on how stale a root may be, which delays revocation.

  It matches option A of this entry. D-012 stands as written; E0.9 must say how path and root fetches are separated from sign-ins. The example, fetching on a schedule, is not decided.

### E0.6-3 — How do metering and tenant namespaces work without telling Zaru more?

- **Date:** 2026-12-08
- **Stop condition:** 10, conflict between docs. Finding F-03.
- **Question:** May the vault and PIR services see which tenant a write or read belongs to, and how are strict-mode sign-ins counted?
- **Why it is open:** `product.md` counts monthly active pseudonyms "from nullifier volume" [PR:93], but in strict mode Zaru never sees a nullifier [A:109]. `product.md` says "ciphertext namespaces are per tenant" [PR:87] and meters storage and private reads per developer [PR:94], [PR:95]. `architecture.md` says the vault learns only write volume per epoch [A:175], the PIR service only query load per shard [A:176], and that reads need no authorization [A:132]. `architecture.md` ranks above `product.md`.
- **Blocks:** E5.6, E6.1, E11.2 (whether shards are per tenant), E9.4, E0.9, and the analysis of OP-4 and OP-7.
- **Options:**
  - **A. The architecture stands.** Zaru attributes no read, write or sign-in to a tenant; the meters in `product.md` are redesigned to fit. *Pros:* the anonymity set stays global. *Cons:* billing has no design yet; `product.md` must change.
  - **B. The tenant is visible** on vault and PIR traffic, and that is added to "What each component learns" as an accepted leak. *Pros:* billing works as written. *Cons:* a user hides only among one tenant's users, which worsens OP-4 and OP-7; needs a new accepted limit beside D-003.
- **Recommendation:** A, with the meter design given to E0.9 under the rule that no meter may tell a component more than its row in the table.
- **Answer (2026-12-09, card HAG-23, answered 2026-12-09T14:04:22Z):** recorded in [ADR-0042](adr/0042-architecture-stands-on-tenants-and-metering.md). The owner's answer, word for word:

  > The architecture stands

  The option the owner chose, as the card showed it, word for word:

  > **The architecture stands**
  >
  > Zaru attributes nothing to a tenant; billing meters are redesigned in E0.9. The anonymity set stays global. Billing has no design yet; `product.md` must change.

  It matches option A of this entry, which reads "Zaru attributes no read, write or sign-in to a tenant" (entry text). `product.md` has not been changed yet. The card's option says the meters are redesigned in E0.9; the rule for them was asked in E0.6-31 and answered with the recommended set ([ADR-0068](adr/0068-metering-rule-web-sealing-and-web-claim.md)).

### E0.6-4 — Is an account shared between apps, and is the host app trusted with its keys?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-04.
- **Question:** Does each app install have its own account (`k_id`, `k_data`), or does one account serve several apps on a device? In either case, what may the host app's own code see of the keys?
- **Why it is open:** [A:81] derives a pseudonym per app from one `k_id` and says rotating it "changes every app's `sub`", which reads as one account across apps. But the SDK is one package inside each app, so the keys are unsealed inside that app's process, and no doc draws a line between the app's code and the Zaru core. If one account serves many apps, any one app could read `k_id` and compute the user's pseudonym in every other app, against [A:178].
- **Blocks:** E8.1 (the API freeze at M0), E0.9, E3.1, E3.2, E3.3 (what pairs with what), E7.1 (one kit, or one per app).
- **Options:**
  - **A. One account per app install.** Keys never leave that app's sandbox. *Pros:* the boundary is the operating system's app sandbox; no new component; a hostile app exposes only its own users in its own app. *Cons:* a kit and a pairing per app; the `app_id` in the pseudonym adds nothing; it departs from [A:81], where rotating `k_id` "changes every app's `sub`", so `architecture.md` would need changing.
  - **B. One account across apps, keys held by each app.** *Pros:* one kit. *Cons:* every app a user installs is trusted with the whole account; a hostile app breaks [A:178].
  - **C. One account across apps, keys held by a separate Zaru component** (an authenticator app or system service) that gives apps proofs and data only. *Pros:* one kit; apps never hold the keys. *Cons:* a new component and new UX; no longer "add one package"; hard on the web.
- **Recommendation:** A for the MVP. It needs no new mechanism and no trust in app developers. Decide before E8.1 freezes the API.
- **Answer (2026-12-09, card HAG-13, answered 2026-12-09T14:25:42Z):** recorded in [ADR-0047](adr/0047-one-account-per-app-on-each-device.md). The owner's answer, word for word:

  > One account per app, on each device

  The option the owner chose, as the card showed it, word for word:

  > **One account per app, on each device**
  >
  > Keys never leave that app sandbox, and the device limit applies per app. No new component. A recovery kit and a pairing per app. `architecture.md` describes one account across apps and must be changed.

  It matches option A of this entry, which words it as "One account per app install" (entry text). `architecture.md` has not been changed yet.

  Later: "Keys never leave that app sandbox" does not protect against the host app itself, whose sandbox it is. That question is E0.6-34, answered "research first" ([ADR-0073](adr/0073-host-app-trust-research-first.md)).

### E0.6-5 — Who protects the strict-mode session against the D-004 attacker?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-05.
- **Question:** In strict mode, is the channel between the app and its own backend inside Zaru's guarantee?
- **Why it is open:** After verifying the proof, "the backend runs its own session from there" [A:110]. That channel is the app's own TLS, which the D-004 attacker can forge (D-010). The proof's public values [A:104] tie it to no channel and no key, so a man-in-the-middle could pass the challenge to the user, take the proof and present it first. [A:27] says the network attacker must not get sessions. `product.md` rates strict mode "Full (D-004)" [PR:21].
- **Blocks:** E8.1 (the shape of `proveFor`), E5.3, E12.3, E0.9, E10.1.
- **Options:**
  - **A. Out of scope.** Zaru proves who the user is; the developer secures the channel. *Pros:* no API change. *Cons:* strict mode is not safe against D-004 end to end unless each developer builds a post-quantum channel; the product claim must be qualified and a non-goal added.
  - **B. In scope.** The spec ties the proof to a key exchange with the backend, and the SDKs provide the channel. *Pros:* the claim holds. *Cons:* a larger API and server SDK; the backend's key must be distributed; more ★ work.
  - **C. Tie only.** The proof commits to a key the client chose; the developer builds the channel on it. *Pros:* smaller than B. *Cons:* still leaves developers to get the channel right.
- **Recommendation:** B. D-010 and [A:27] promise sessions safe from this attacker, and strict mode is sold as the full guarantee. Decide before E8.1 freezes the API.
- **Answer (2026-12-09, card HAG-14, answered 2026-12-09T14:25:19Z):** recorded in [ADR-0048](adr/0048-sdks-provide-the-strict-mode-channel.md). The owner's answer, word for word:

  > In scope: SDKs provide the channel

  The option the owner chose, as the card showed it, word for word:

  > **In scope: SDKs provide the channel**
  >
  > The spec ties the proof to a key exchange with the backend. The claim holds. Larger API and server SDK, more high-risk work.

  It matches option B of this entry. "The backend's key must be distributed" is entry text, not shown on the card; how it is done is for E0.9.

  Later: how the client learns the backend's key is E0.6-35 and whether the traffic may rest on the key exchange alone is E0.6-36; both were answered "research first".

### E0.6-6 — Are app stores, package registries and operating systems inside the threat model?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-06.
- **Question:** Does Zaru claim anything about the integrity of client code as delivered by app stores, package registries and operating systems?
- **Why it is open:** [A:46] says two classical pieces remain, TLS and ES256, and neither is load-bearing. But apps reach users through app stores and SDKs reach developers through package registries, both resting on classical signatures and TLS, and they decide what code runs. The log carries release hashes (D-019) and E10.5 lets anyone verify SDK binaries, but no doc says who must. It is not among the non-goals [A:19].
- **Blocks:** E10.5, E9.3 (`zaru log verify`), E9.5 (developer threat model), E12.11.
- **Options:**
  - **A. Declare it a non-goal** and say so beside the other three. *Pros:* honest; no work. *Cons:* property 2, "no number-theory dependence", then carries a caveat.
  - **B. A, plus a required check:** the developer's build verifies SDK artifacts against the release log. *Pros:* closes the path from Zaru to the developer. *Cons:* does not cover delivery from the app store to the user; tooling work.
- **Recommendation:** B.
- **Answer (2026-12-09, card HAG-24, answered 2026-12-09T14:04:48Z):** recorded in [ADR-0043](adr/0043-client-code-delivery-non-goal.md). The owner's answer, word for word:

  > Non-goal, plus a required check

  The option the owner chose, as the card showed it, word for word:

  > **Non-goal, plus a required check**
  >
  > The developer build verifies SDK artifacts against the release log. Closes the path from Zaru to the developer, not from the store to the user. Tooling work.

  It matches option B of this entry. `architecture.md` has not been changed yet. Which task makes a developer's build run the check is asked in E0.6-33.

### E0.6-7 — What does "lower assurance" mean on the web?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-07.
- **Question:** Which guarantees does Zaru not claim for web clients, before and after signed bundles?
- **Why it is open:** D-016 and [A:200] label the web lower assurance because its code is served by a server, with signed bundles at M4 (E12.11). Until then the code arrives over TLS, which D-010 says never to trust, so the D-004 attacker or a malicious server can serve code that reads the keys. Web is an MVP platform. The docs do not say which guarantees are withdrawn. Separately, [A:84] names WebAuthn PRF as the web sealing key and no doc says how that path meets D-011.
- **Blocks:** E3.1 (web sealing), E9.5, E8.10 (labels and the mode guide), E12.11, the red team's scope for web.
- **Options:**
  - **A. State it.** On the web, until E12.11, D-002 holds only if the code server and TLS are honest; say so in the SDK label and docs. *Pros:* honest; no schedule change. *Cons:* web users of an MVP app get a weaker promise.
  - **B. Bring signed bundles (E12.11) forward to M3.** *Pros:* narrows the gap at the MVP. *Cons:* schedule; it must still be shown that signed bundles remove the reliance on TLS.
  - **C. Take the web out of the MVP.** *Pros:* no weak platform. *Cons:* changes D-016.
- **Recommendation:** A, and ask E3.1 to record in its ADR what WebAuthn PRF rests on.
- **Answer (2026-12-09, card HAG-25, answered 2026-12-09T14:05:10Z):** recorded in [ADR-0044](adr/0044-web-lower-assurance-stated.md). The owner's answer, word for word:

  > State it

  The option the owner chose, as the card showed it, word for word:

  > **State it**
  >
  > On the web, until E12.11, D-002 holds only if the code server and TLS are honest; say so in the SDK label and docs. No schedule change. E3.1 records what WebAuthn PRF rests on.

  It matches option A of this entry. The card's option includes "E3.1 records what WebAuthn PRF rests on". What E3.1 does if WebAuthn PRF cannot meet D-011, and the claim for the web after signed bundles, were asked in E0.6-31 and answered with the recommended set ([ADR-0068](adr/0068-metering-rule-web-sealing-and-web-claim.md)).

### E0.6-8 — Must the proof tie `k_id` to the enrolled leaf?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-08.
- **Question:** Should the sign-in proof statement require that `k_id` and `s_d` belong to the same account?
- **Why it is open:** The statement at [A:97] to [A:102] has five relations. The leaf uses `s_d` and `r`; the pseudonym uses `k_id`; none ties them. [A:83] says `s_d` is derived from the account keys, "exact derivation per OP-1", but the derivation is not in the statement, and E2.2 lists the same relations. OP-2 speaks of enrollment "for an existing pseudonym" [A:187], so the docs expect a leaf to belong to an account, yet the statement does not show it. As written, a thief holding a victim's `k_id` and their own valid leaf could sign in as the victim, and one device could show an app unlimited pseudonyms, which defeats a ban per pseudonym.
- **Blocks:** E2.2 ★, E0.9, E13.3.
- **Options:**
  - **A. Make it a stated requirement on E0.9:** the statement must include the tie, and `architecture.md` is corrected when OP-1 is resolved. *Pros:* cannot be missed. *Cons:* a larger circuit, which bears on OP-6.
  - **B. Leave it to E0.9 unstated.** *Pros:* nothing to do now. *Cons:* the gap is in both the architecture and the plan, so it may be copied into the circuit.
- **Recommendation:** A.
- **Answer (2026-12-09, card HAG-21, answered 2026-12-09T14:02:03Z):** recorded in [ADR-0040](adr/0040-proof-must-tie-identity-key-to-leaf.md). The owner's answer, word for word:

  > Make it a stated requirement on E0.9

  The option the owner chose, as the card showed it, word for word:

  > **Make it a stated requirement on E0.9**
  >
  > Cannot be missed. A larger circuit, which bears on proving time (OP-6).

  It matches option A of this entry. Its clause "`architecture.md` is corrected when OP-1 is resolved" is entry text, not shown on the card.

### E0.6-9 — How must a challenge be formed so nullifiers cannot link sign-ins?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-09.
- **Question:** What rule on challenges, or change to the nullifier, stops a verifier from making two sign-ins by one device produce the same nullifier?
- **Why it is open:** `N = SHAKE256("nf" ‖ s_d ‖ challenge)` [A:102]. The backend chooses the challenge in strict mode [A:107] and Zaru in compat mode [A:115]. The same device and challenge give the same `N`. An issuer that repeats a challenge, or two backends that agree on one, can link sessions, and can link one user's pseudonyms across apps, since `N` does not include `app_id`. That exceeds D-003(1) and breaks [A:178]. No doc states a rule.
- **Blocks:** E0.9, E2.2, E5.2, E5.3, E8.5.
- **Options:**
  - **A. Fix a construction now,** for example adding `app_id` and a value from the client to the nullifier. *Pros:* early certainty for E2.2. *Cons:* a protocol decision taken without the consultants; replay protection must still hold.
  - **B. Rely on honest verifiers.** *Pros:* no change. *Cons:* contradicts the threat model, which assumes a malicious operator.
  - **C. Name it as an open problem for E0.9,** so the consultants choose the construction. *Pros:* proper review. *Cons:* E0.9 grows.
- **Recommendation:** C.
- **Answers (2026-12-09, card HAG-26):** recorded in [ADR-0045](adr/0045-nullifier-linking-owner-answer.md). Each question as the card asked it, and the owner's answer, word for word, in order:

  **Ask 1** (asked 2026-12-09T13:57:42Z):

  > **What stops a verifier from repeating a challenge so that two sign-ins by one device give the same nullifier?** The nullifier is a hash of the device secret and the challenge only. A repeated or shared challenge links sessions, and links one user across apps.

  Answer 1 (answered 2026-12-09T14:05:59Z):

  > I believe it should be handled like how ZCash handles their Zero Knowledge work. Zaru is inspired by ZCash.

  This answer is free text and names no option.

  **Ask 2** (asked 2026-12-09T14:06:47Z):

  > **How should "handle it like Zcash" be applied to the sign-in nullifier?** In Zcash the nullifier comes only from the holder secret key and a value fixed when the note was made; the verifier supplies nothing, so it cannot force two nullifiers to match. Zaru derives its nullifier from a challenge the verifier chooses, which is the gap.
  >
  > One limit: Zcash builds this with elliptic curves, which D-004 bans. Only the structure can carry over, rebuilt on SHAKE256.

  Answer 2 (answered 2026-12-09T14:08:18Z):

  > If we can do what ZCash does but with the better encryption algorithm, then do so. Otherwise, go with the option that is always the most secure from all ends.

  This answer is free text and names no option.

  Neither answer names a lettered option, of the entry or of the card. How they are applied, as an agent reading and not owner words, is in ADR-0045. Part (1) of E0.6-30 is settled by the second answer; part (2), whether Zcash is a standing rule for all of Zaru's zero-knowledge design, stays open.

### E0.6-10 — Should the number of published roots be limited?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-10.
- **Question:** Should the spec limit how often membership roots are published and say which root a client must use?
- **Why it is open:** A proof reveals its root `R` [A:104]. Clients refuse a root that is not in the log [A:163], but a server can log many roots and give different ones to different anonymous path fetches [A:121]. Every one passes the consistency check. The `R` in a proof then narrows the member to those given that root and links the sign-in to a fetch. Even an honest server that publishes a root per enrollment lets two backends compare `R` values.
- **Blocks:** E0.9, E4.1, E4.2, E5.1, E5.3, E13.4.
- **Options:**
  - **A. Fix a rule now,** for example roots on a fixed public schedule, with clients and witnesses rejecting any other. *Pros:* early certainty. *Cons:* delays new enrollments and revocations to the next slot; a protocol decision taken without the consultants.
  - **B. Rely on outside monitors of the log.** *Pros:* no protocol change. *Cons:* no monitor is defined, and there are no witnesses before M4.
  - **C. Name it as an open problem for E0.9.** *Pros:* proper review. *Cons:* E0.9 grows.
- **Recommendation:** C.
- **Answer (2026-12-09, card HAG-27, answered 2026-12-09T14:06:46Z):** recorded in [ADR-0049](adr/0049-root-publication-open-problem-for-e0-9.md). The owner's answer, word for word:

  > Open problem for E0.9

  The option the owner chose, as the card showed it, word for word:

  > **Open problem for E0.9**
  >
  > Proper review. E0.9 grows.

  It matches option C of this entry.

### E0.6-11 — What limits the creation of new accounts?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-11.
- **Question:** What stops one attacker from enrolling an unlimited number of first devices?
- **Why it is open:** Any device can insert a leaf through OHTTP [A:92]. OP-2 covers enrollment for an existing account only [A:187]. Rate-limit nullifiers bound what one member does, not how many members exist, so many leaves mean many quotas. [A:30] says the spammer must not get unbounded writes or sign-ins. E15.6 offers edge DoS protection only.
- **Blocks:** E0.9, E5.1 ★, E15.6, E5.6.
- **Options:**
  - **A. Name it as an open problem for E0.9.** *Pros:* the consultants weigh the privacy cost of each design. *Cons:* E0.9 grows.
  - **B. Let the app vouch:** a new account needs a token from an app's backend. *Pros:* the cost falls on the party that already knows the user (D-003(2)). *Cons:* Zaru may learn which app a leaf came from unless the token hides it; needs a design.
  - **C. Accept it** as a residual risk, with edge limits only. *Pros:* no work. *Cons:* contradicts [A:30].
- **Recommendation:** A.
- **Answers (2026-12-09, card HAG-28):** recorded in [ADR-0050](adr/0050-one-account-per-device-goal-for-e0-9.md). Each question as the card asked it, and the owner's answer, word for word, in order:

  **Ask 1** (asked 2026-12-09T13:57:42Z):

  > **What stops one attacker from enrolling unlimited first devices?** Rate limits bound what one member does, not how many members exist, so many accounts mean many quotas.

  Answer 1 (answered 2026-12-09T14:09:51Z):

  > Define what first devices is and in what scenario would this happen? Are you talking about me as an individual deciding to make uniquely separate 'accounts' with my various physical devices? If a user wants to do that, then they can. Are you talking about if one singular physical device attempts to make multiple 'accounts' on one device? They can do that as well, during the sign in process, they'd have to choose. Is the latter secure?

  This answer is free text and names no option.

  **Ask 2** (asked 2026-12-09T14:10:12Z):

  > **Should anything make it costly for a script to create accounts in bulk?** Your answer is recorded: a person may have several accounts, on several devices or on one, and picks one at sign-in. That is fine for the user own security.
  >
  > The open point is volume, not people. Enrollment is anonymous and free, so a script can create a million accounts. Each account brings its own quota of vault writes and sign-ins, so the per-account limits stop bounding abuse, and a banned user simply makes a new account. Zaru cannot limit by IP or identity because it sees neither.

  Answer 2 (answered 2026-12-09T14:17:42Z):

  > Hmmm.. in that case, let's actually limit it to one account per physical device.

  This answer is free text and names no option.

  **Ask 3** (asked 2026-12-09T14:18:10Z):

  > **How should "one account per physical device" be enforced?** Recorded as your direction. Three facts stand in the way:
  >
  > - A rule inside the SDK stops honest users only. A script does not run the SDK.
  > - For the server to enforce it, a device must prove it is real and not yet used. The tools phones offer for that (Apple App Attest, Android key attestation) are elliptic-curve signatures, which D-004 bans as load-bearing, and browsers have no equivalent.
  > - The check must not let Zaru recognise a device, or sign-ins become linkable (D-002).
  >
  > It also bears on HAG-13: one account per device in total means every app on the device shares it.

  Answer 3 (answered 2026-12-09T14:18:41Z):

  > A goal for E0.9, enforced only if a clean design exists

  That answer chose this option, as the card showed it, word for word:

  > **A goal for E0.9, enforced only if a clean design exists**
  >
  > The consultants look for a way to bind one account to one device that identifies nobody and rests on no number theory. If none exists, it comes back to you.

  The third answer chose an option of the card's third ask; that ask's options are not this entry's options. How the answers are applied, as an agent reading and not owner words, is in the ADR.

### E0.6-12 — Who enforces a ban per pseudonym, and on what?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-12.
- **Question:** D-003(3) allows a ban per pseudonym. Who applies it, and does it reach vault abuse?
- **Why it is open:** `architecture.md` describes no ban. A strict backend knows `P` and can refuse it; the compat issuer sees `P`. A vault write carries a proof that names no pseudonym [A:129], so there is nothing there to ban.
- **Blocks:** E0.9, E5.2, E6.1, E15.6, E9.4.
- **Options:**
  - **A. Bans belong to the app only.** Zaru never bans; vault abuse is bounded by quota alone. *Pros:* Zaru stays blind; nothing new to build. *Cons:* no remedy for vault abuse beyond the quota.
  - **B. Zaru may also refuse compat tokens for a pseudonym.** *Pros:* helps apps with no backend logic. *Cons:* Zaru keeps a list of pseudonyms, which is more than D-003(1) says it sees.
  - **C. Design an anonymous ban for vault abuse** in E0.9. *Pros:* a real remedy. *Cons:* a hard design problem; E0.9 grows.
- **Recommendation:** A.
- **Answer (2026-12-09, card HAG-29, answered 2026-12-09T14:17:55Z):** recorded in [ADR-0051](adr/0051-bans-belong-to-the-app-only.md). The owner's answer, word for word:

  > Bans belong to the app only

  The option the owner chose, as the card showed it, word for word:

  > **Bans belong to the app only**
  >
  > Zaru never bans; vault abuse is bounded by quota alone. Zaru stays blind and nothing new is built.

  It matches option A of this entry. Part (c) of E0.6-26 (which doc's wording is corrected) was later settled when D-003 was approved on HAG-79.

### E0.6-13 — Are private reads rate-limited?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-13.
- **Question:** May anyone send unlimited PIR reads?
- **Why it is open:** Reads need no authorization [A:132]. PIR is compute-heavy [PR:95]. The spammer row names only writes and sign-ins [A:30]. E15.6 names anonymous rate limits at the gateway and edge DoS protection without saying whether reads are covered.
- **Blocks:** E11.2, E15.6, E6.3, E8.6, E0.9.
- **Options:**
  - **A. Reads stay open,** with edge DoS protection only. *Pros:* matches [A:132]; simplest. *Cons:* a cost and availability attack stays possible.
  - **B. Reads carry the same anonymous rate-limit proof as writes.** *Pros:* bounded per member. *Cons:* a STARK proof on every read (OP-6, D-026); contradicts [A:132]; only as good as the answer to E0.6-11.
  - **C. Ask E0.9 for a cheaper anonymous limit on reads,** as part of OP-5. *Pros:* proper review. *Cons:* E0.9 grows.
- **Recommendation:** C.
- **Answer (2026-12-09, card HAG-30, answered 2026-12-09T14:19:02Z):** recorded in [ADR-0052](adr/0052-cheap-anonymous-limit-on-private-reads.md). The owner's answer, word for word:

  > Ask E0.9 for a cheap anonymous limit

  The option the owner chose, as the card showed it, word for word:

  > **Ask E0.9 for a cheap anonymous limit**
  >
  > Proper review as part of OP-5. E0.9 grows.

  It matches option C of this entry.

### E0.6-14 — Does D-010 cover links inside and around the cloud?

- **Date:** 2026-12-08
- **Stop condition:** 10, conflict between docs, and 1, clarification. Finding F-14.
- **Question:** Does "never trust TLS" apply to a service's calls to the KMS, calls between services and to storage, and an app backend's fetch of log roots?
- **Why it is open:** D-010 says every request is encrypted and authenticated at the app layer. `CLAUDE.md` (Non-negotiables) says "Never rely on TLS for confidentiality or authentication (D-010)", with no limit of scope. `architecture.md` describes app-layer protection for client traffic only [A:27]. D-020 puts signing keys in each cloud's KMS, and no doc says how a call to the KMS is authenticated without TLS, so D-010 and D-020 may conflict in practice. If a signing request to the KMS rests on TLS, the D-004 attacker on that path could obtain a signature on a forged log head.
- **Blocks:** E0.3, E0.4, E15.2 (the KMS ADR), E4.1, E5.3, E12.3, E0.9.
- **Options:**
  - **A. D-010 covers every link that carries something security-relevant.** The E15.2 ADR must show each KMS call is authenticated without relying on TLS, or that KMS cannot hold the key. *Pros:* consistent with D-004. *Cons:* may rule out a provider's KMS; more infrastructure work.
  - **B. D-010 covers client traffic only.** Links inside the cloud fall under the malicious-operator model, and the KMS path is a residual risk. *Pros:* simpler. *Cons:* a network attacker, not only the operator, could then get a forged head signed; it contradicts the `CLAUDE.md` non-negotiable as written, which would need a scope added, and D-010 with it.
- **Recommendation:** A for the KMS path, because those signatures are the root of trust. Log data checks itself by signature, so a backend's fetch needs verification only.
- **Answer (2026-12-09, card HAG-31, answered 2026-12-09T14:34:40Z):** recorded in [ADR-0055](adr/0055-d-010-covers-every-security-relevant-link.md). The owner's answer, word for word:

  > Every security-relevant link

  The option the owner chose, as the card showed it, word for word:

  > **Every security-relevant link**
  >
  > The E15.2 ADR must show each KMS call is authenticated without relying on TLS, or that KMS cannot hold the key. Consistent with D-004. May rule out a provider KMS.

  It matches option A of this entry. The `CLAUDE.md` non-negotiable and D-010 stand as written.

### E0.6-15 — Does Zaru promise anything about integrity, rollback or availability?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-15.
- **Question:** Against a malicious server or relay, is a user promised that records are not withheld, rolled back or lost?
- **Why it is open:** D-002 and the five properties cover secrecy and anonymity. A server can withhold the newest write, serve an older one, refuse an enrollment or drop requests; a relay can drop or delay them. Sync walks a deterministic address sequence and takes the newest write per record, with the ordering clock inside the ciphertext [A:136]. No doc gives a client a way to tell a withheld write from one never made (an inference from that silence). No doc says a write cannot be replayed either: the slot nullifier is described as a quota proof [A:129]. This is neither a guarantee nor a non-goal [A:19]. E10.1 lists authentication, secrecy and unlinkability only.
- **Blocks:** E0.9, E6.4 (sync), E10.1 (which properties to prove), E9.5.
- **Options:**
  - **A. Declare it a non-goal.** Content cannot be forged, but it can be withheld. *Pros:* honest; no work. *Cons:* silent rollback stays possible in sync.
  - **B. Detect rollback:** E0.9 adds a client-side check so devices notice a missing write. *Pros:* users learn of tampering. *Cons:* design work and client state.
- **Recommendation:** A for the MVP wording, and ask E0.9 whether B is cheap enough to add.
- **Answer (2026-12-09, card HAG-32, answered 2026-12-09T14:34:55Z):** recorded in [ADR-0056](adr/0056-integrity-rollback-availability-non-goal-for-mvp.md). The owner's answer, word for word:

  > Non-goal for the MVP; ask E0.9 about detection

  The option the owner chose, as the card showed it, word for word:

  > **Non-goal for the MVP; ask E0.9 about detection**
  >
  > Honest wording now, and E0.9 checks whether rollback detection is cheap enough to add.

  It matches this entry's recommendation: option A for the MVP wording, and ask E0.9 whether option B is cheap enough. `architecture.md` has not been changed yet.

  Later: whether the non-goal also covers the secrecy effects of withholding is asked in E0.6-37.

### E0.6-16 — Is it acceptable that pairing sends the account keys through the KEM?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification (a security trade-off). Finding F-16.
- **Question:** D-009 says a user's own data is encrypted "with symmetric keys only, never through a KEM". Does that allow `k_data` itself to cross the hybrid KEM channel during pairing?
- **Why it is open:** In pairing the existing device "sends `k_id` and `k_data` over the hybrid channel" [A:145]. The D-004 attacker records all traffic [A:25]. For any account that has paired a device, whoever recorded that exchange and later breaks both KEM families gets `k_data` and every record under it. Lattice and code cryptanalysis is a listed residual risk [A:196].
- **Blocks:** E3.3 ★, E0.9, E1.6.
- **Options:**
  - **A. Accept it.** Record that pairing rests on the hybrid KEM and that D-009 covers records, not the transfer of their root key. *Pros:* no change. *Cons:* weaker than D-009 reads.
  - **B. Add a secret that never crosses the network,** for example one carried in the QR code, to the pairing channel key. *Pros:* a recorder of network traffic gains nothing from a KEM break alone. *Cons:* the QR code becomes secret; design and review work.
- **Recommendation:** B, for the consultants to confirm in E0.9.
- **Answers (2026-12-09, card HAG-33):** recorded in [ADR-0057](adr/0057-pairing-key-exchange-plus-qr-secret.md). Each question as the card asked it, and the owner's answer, word for word, in order:

  **Ask 1** (asked 2026-12-09T13:57:42Z):

  > **Is it acceptable that pairing sends `k_data` over the hybrid KEM channel?** D-009 says user data is never encrypted through a KEM. Someone who recorded a pairing and later breaks both KEM families would get `k_data` and every record under it.

  Answer 1 (answered 2026-12-09T14:27:31Z):

  > User data should be encrypted everywhere. Investigate more.

  This answer is free text and names no option.

  **Ask 2** (asked 2026-12-09T14:36:23Z):

  > **How should pairing a second device protect the account keys?** The research you asked for is done and passed an independent review. Today the keys travel under the key exchange alone, so someone who records a pairing and later breaks both key-exchange algorithms gets every record.
  >
  > The choice also settles how D-009 is read: user data never goes through a key exchange *at all*, or never through a key exchange *alone*.
  >
  > For the first option, the reviewer found two things the spec must then guarantee: no path may ever skip the QR secret, and a QR code shown on a computer screen can leak through screen sharing. Which device shows the code is left to the protocol spec; if the trusted device shows it, that also helps against a deceptive QR code (your HAG-41 answer), but the new device then needs a camera.
  >
  > Full text: `docs/research/pairing-k-data.md` on branch `research-pairing-kdata`.

  Answer 2 (answered 2026-12-09T14:37:10Z):

  > Key exchange plus a secret in the QR code; both must fall

  That answer chose this option, as the card showed it, word for word:

  > **Key exchange plus a secret in the QR code; both must fall**
  >
  > A 256-bit secret travels only in the QR code and is mixed in with SHAKE256. A recording is useless without the code. D-009 is read as 'never through a key exchange alone'; I bring you the exact wording.

  The first answer asked for more work, and an investigation followed ([docs/research/pairing-k-data.md](research/pairing-k-data.md)). The second answer chose an option of the card's second ask; that ask's options are not this entry's options. The option says the exact wording for D-009 is brought to the owner; `decisions.md` has not been changed. How the answers are applied, as an agent reading and not owner words, is in the ADR.

- **Follow-up answers (recorded by docs sync 1):**

- **D-009 wording** (card HAG-58, asked 2026-12-09T14:38:42.223Z, answered 2026-12-09T14:39:11.812Z). The question as the card asked it:

  > **Do you approve this new wording for D-009 in `docs/decisions.md`?** Your pairing answer reads D-009 as "never through a key exchange alone", so the row should say that.
  >
  > Today:
  >
  > > **Symmetric: AES-256-GCM-SIV.** KDFs are built on SHAKE256. A user's own data is encrypted with symmetric keys only, never through a KEM.
  >
  > Proposed:
  >
  > > **Symmetric: AES-256-GCM-SIV.** KDFs are built on SHAKE256. A user's own data is encrypted with symmetric keys only. Those keys never rest on a KEM alone: when they are handed to another device, the key that protects them also depends on a high-entropy secret that never crosses the network, and no path may skip that secret.
  >
  > The secret's length is left to the protocol spec (E0.9), under your rule that every level counts against the D-004 attacker.

  Chosen option(s): "Approve as proposed".

  The owner's answer, word for word:

  > Approve as proposed

- **Effect:** D-009 text, approved on HAG-58; entered in the `decisions.md` table with approval batch 1.

### E0.6-17 — Should E0.9 take these ten smaller threats as named items?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-17.
- **Question:** Each item below is a threat the docs do not answer and that no open problem's notes name. Should all ten be added to E0.9's scope, each to end as an ADR or a named residual risk? The list had twelve items; items 8 and 12 now have their own entries, and the other numbers are kept so that references still hold.
- **The items:**
  1. **Path-table shards (OP-4).** The Merkle-path tables are served by the sharded PIR service (E11.2), so a shard may narrow the set for a sign-in as it does for a vault read.
  2. **Shard sequences (OP-4).** Sync walks the same address sequence each time [A:136]; the sequence of shards read may mark a user across sessions.
  3. **Revocation witness (OP-1).** How a client gets proof that it is not revoked without revealing its own tag.
  4. **Linking at recovery (OP-1).** Recovery publishes several revocation tags and then enrolls [A:153], [A:154]; done together, they may link the devices to each other and to the new leaf.
  5. **Publishing a revocation tag (OP-1).** Who may publish one, and what stops junk tags.
  6. **Revoking from a surviving device.** Only the kit path is described [A:29], [A:152].
  7. **Unstated parameters.** The output lengths of `P`, `N`, revocation tags and addresses. D-005 gives 512-bit outputs "for long-lived commitments and Merkle trees"; [A:36] gives them "for long-lived values", in a row that also covers the hash and the KDF. Neither says which of these four outputs count as long-lived; `P` never changes [A:81], so it may be covered. The difference between the two wordings is part (b) of E0.6-26. Also: which of the two McEliece parameter sets in D-007 is used, and who chooses.
  8. *(Moved to its own entry, E0.6-25: a deceptive pairing QR code.)*
  9. **Gateway key lifetime.** Recorded OHTTP traffic plus a later theft of the gateway key [A:173] exposes past requests.
  10. **Replacing the log key.** How clients learn a new pinned SLH-DSA log key after a rotation or a compromise (D-010, H13).
  11. **The two endpoints.** Who runs the "two separate endpoints" clients cross-check before M4 [A:165].
  12. *(Moved to its own entry, E0.6-24: private reads rest on lattices alone.)*
- **Blocks:** E0.9, and through it E2.3, E4.2, E5.1, E7.2, E11.1, E14.1.
- **Options:**
  - **A. Add all ten to E0.9 as a checklist.** *Pros:* none is lost; the consultants see them together. *Cons:* E0.9 grows.
  - **B. The owner answers each now.** *Pros:* early certainty. *Cons:* most need a specialist's judgement.
  - **C. Leave them for E0.9 and the red team to find again.** *Pros:* nothing to do. *Cons:* some will be found late or not at all.
- **Recommendation:** A.
- **Answer (2026-12-09, card HAG-34, answered 2026-12-09T14:26:57Z):** recorded in [ADR-0053](adr/0053-twelve-smaller-threats-go-to-e0-9.md). The owner's answer, word for word:

  > Add all twelve to E0.9

  The option the owner chose, as the card showed it, word for word:

  > **Add all twelve to E0.9**
  >
  > None is lost and the consultants see them together. E0.9 grows.

  It matches option A of this entry. The card counted twelve items; items 8 and 12 had become entries E0.6-25 and E0.6-24, which were answered separately. How the answer is applied, as an agent reading and not owner words, is in the ADR.

### E0.6-18 — Who accepts an ADR, and where does the threat model rank?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-18.
- **Question:** (1) Who moves an ADR from proposed to accepted, and how is a replaced ADR marked? (2) Where does `docs/threat-model.md` sit in the reading order in `CLAUDE.md`?
- **Why it is open:** `CLAUDE.md` counts "accepted ADRs" among the docs that settle a question, but no doc says who accepts one. Its reading order has six entries and no threat model.
- **Blocks:** every task that produces an ADR (E0.9, E1.1, E2.1, E11.1, E15.2); ADR-0029, which was Proposed when this was asked.
- **Options for (1):**
  - **A. By kind.** An ADR recording an owner answer is accepted when written. An ADR of implementation mechanics is accepted when its PR merges under the merge policy. A ★ ADR also needs consultant review. A replaced ADR is marked "Superseded by NNNN". *Pros:* matches the merge policy already in `CLAUDE.md`; no extra owner work. *Cons:* three paths to remember.
  - **B. The owner accepts every ADR.** *Pros:* one rule. *Cons:* the owner reviews mechanics too.
- **Options for (2):**
  - **A. Add it after `architecture.md`,** as a derived document that never outranks it. *Pros:* agents read it before working a task. *Cons:* a change to `CLAUDE.md`, a protected path.
  - **B. Leave it out;** it is reference only. *Pros:* no change. *Cons:* agents may not read it.
- **Recommendation:** 1A and 2A.
- **Answer (2026-12-09, card HAG-20, answered 2026-12-09T14:00:40Z):** recorded in [ADR-0039](adr/0039-adr-acceptance-and-threat-model-rank.md). The owner's answer, word for word:

  > By kind; add threat model after architecture.md

  The option the owner chose, as the card showed it, word for word:

  > **By kind; add threat model after architecture.md**
  >
  > No extra work for you. Changes `CLAUDE.md`, a protected file.

  The card's question defined the first part, word for word:

  > "By kind" means: an ADR recording your answer is accepted when written; a mechanics ADR when its pull request merges; a ★ ADR also needs consultant review.

  It matches options 1A and 2A of this entry. Two clauses of those options are entry text, not shown on the card: 'A replaced ADR is marked "Superseded by NNNN"' (1A) and "as a derived document that never outranks it" (2A). The status of records that restate `decisions.md` or `architecture.md` was asked in E0.6-32 and answered "Keep the split". `CLAUDE.md` has not been changed yet.

### E0.6-19 — What is the kit passphrase worth against an attacker with unlimited memory?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (a security trade-off). Finding F-19.
- **Question:** Against the D-004 attacker who holds a recovery kit, does Zaru claim that the optional passphrase protects the account, and on what basis?
- **Why it is open:** D-004 gives the attacker "unlimited memory". The kit's passphrase is optional [A:86] and its one hardening is Argon2id [A:42]. Argon2id is a memory-hard function: its cost to an attacker is meant to come from the memory each guess needs. That is general knowledge, not from the repo docs, which give only the name and the RFC. No doc says what is claimed for the passphrase, sets its parameters, or asks for a minimum passphrase strength.
- **Blocks:** E7.1 (the kit and its passphrase), E1.1 (the pinned Argon2id), E0.9 (recovery), E13.5 (recovery-kit misuse), E9.5.
- **Options:**
  - **A. Claim nothing from Argon2id against the D-004 attacker.** State that a kit with a passphrase is only as strong as the passphrase is hard to guess. *Pros:* honest; no design work. *Cons:* users may expect more of a passphrase; the kit screens and docs need the wording.
  - **B. Require a passphrase that is strong enough alone** whenever one is used. *Pros:* the kit no longer rests on Argon2id's cost. *Cons:* a UX change and a design choice for E7.1; what counts as strong enough still needs a number.
  - **C. Ask E0.9 and the consultants** what the passphrase is worth and which parameters to use, then word the claim to match. *Pros:* a specialist's judgement. *Cons:* E0.9 grows; E7.1 waits on it.
- **Recommendation:** C. What a memory-hard function is worth against unlimited memory is a specialist's question.
- **Answer (2026-12-09, card HAG-44, answered 2026-12-09T14:37:20Z):** recorded in [ADR-0058](adr/0058-kit-passphrase-question-for-e0-9.md). The owner's answer, word for word:

  > Ask E0.9 and the consultants

  The option the owner chose, as the card showed it, word for word:

  > **Ask E0.9 and the consultants**
  >
  > They say what the passphrase is worth and which parameters to use; the claim is worded to match. E7.1 waits.

  It matches option C of this entry.

### E0.6-20 — Are security levels counted against a quantum attacker, and what is the minimum?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification. Finding F-20.
- **Question:** Must every stated security level hold against a quantum attacker, and what is the minimum level?
- **Why it is open:** D-004 "covers quantum computers". D-009 counts Grover's algorithm: "128-bit margin at 256-bit keys". D-005 gives "256-bit classical collision resistance". D-006 asks for proven soundness "of at least 128 bits" and does not say against which attacker [A:37]. The pairing QR code holds "a 32-byte commitment" [A:143]. The output lengths of `P`, `N`, revocation tags and addresses are unstated (E0.6-17, item 7). No doc gives one minimum level or says which figures are quantum.
- **Blocks:** E0.9, E2.1 ★ (soundness parameters), E2.2 ★, E3.3 ★ (the QR commitment), E1.1, E13.3 (parameter checks).
- **Options:**
  - **A. Every level is counted against the D-004 attacker, quantum attacks included.** E0.9 sets one minimum and checks each parameter against it: STARK soundness, the QR commitment and every output length. *Pros:* matches D-004 and the way D-009 already counts; one rule for the red team. *Cons:* may enlarge proofs (OP-6) and the QR code; the minimum still needs a number from the consultants.
  - **B. The figures stay as written,** and only D-009 counts Grover. *Pros:* no change. *Cons:* the D-004 attacker is quantum, so some margins may be lower than they read; unstated lengths stay unstated.
  - **C. First ask E0.9 and the consultants for a table** of every parameter with its classical and quantum level; the owner then sets the minimum. *Pros:* the decision is made on numbers. *Cons:* slower; E2.1 may benchmark the wrong parameters meanwhile.
- **Recommendation:** A. D-004 names quantum computers and D-009 already counts Grover; the consultants supply the number.
- **Answer (2026-12-09, card HAG-40, answered 2026-12-09T14:33:41Z):** recorded in [ADR-0059](adr/0059-security-levels-count-against-d-004-attacker.md). The owner's answer, word for word:

  > Every level counts against the D-004 attacker

  The option the owner chose, as the card showed it, word for word:

  > **Every level counts against the D-004 attacker**
  >
  > E0.9 sets one minimum and checks each parameter against it; the consultants supply the number. May enlarge proofs and the QR code.

  It matches option A of this entry.

### E0.6-21 — May whoever holds the account keys revoke the owner's devices?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (a security trade-off). Finding F-21.
- **Question:** Is lockout by a thief who holds the account keys an accepted consequence of kit-only recovery, or must E0.9 prevent or limit it?
- **Why it is open:** Recovery restores `k_id` and `k_data` from the kit, then "derives every earlier device secret and publishes their revocation tags" [A:152], [A:153]. `s_d` is derived from the account keys [A:83], "so the kit can revoke every device" [A:186]. The same steps work for a thief who holds a stolen kit or extracted keys. OP-3 asks what a thief who extracted `k_id` can still do [A:188], but its notes do not name lockout. D-015 covers losing the kit, not a thief using it against the owner. If both hold the keys, no doc says who prevails.
- **Blocks:** E0.9 (OP-1, OP-3), E7.2 ★, E2.3 ★, E13.5.
- **Options:**
  - **A. Name it under OP-3 for E0.9.** The spec must say what a holder of the account keys can do to the owner's devices, and what the owner can do in return. *Pros:* reviewed with the rest of OP-3. *Cons:* E0.9 grows.
  - **B. Accept it now as a residual risk:** whoever holds the kit holds the account. *Pros:* simple; fits the kit being the only backup (D-015). *Cons:* a stolen kit means takeover and lockout, with no remedy stated.
  - **C. Require that revoking needs something the kit alone does not give.** *Pros:* a stolen kit cannot lock the owner out. *Cons:* contradicts the recovery flow, where the kit alone revokes [A:153]; changes `architecture.md`.
- **Recommendation:** A.
- **Answer (2026-12-09, card HAG-42, answered 2026-12-09T14:34:13Z):** recorded in [ADR-0060](adr/0060-key-holder-lockout-under-op-3.md). The owner's answer, word for word:

  > Name it under OP-3 for E0.9

  The option the owner chose, as the card showed it, word for word:

  > **Name it under OP-3 for E0.9**
  >
  > The spec must say what a holder of the account keys can do to the owner devices and what the owner can do in return.

  It matches option A of this entry.

### E0.6-22 — What binds `app_id` in a proof to the app that asked for it?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification. Finding F-22.
- **Question:** Who fixes the `app_id` a proof is made for, and must the core check that the app or web page asking is that app?
- **Why it is open:** `app_id` is a public value of the proof, and `P` is computed from it [A:101], [A:104]. `product.md` sets a project ID once at `Zaru.init` [PR:45] and passes only a challenge to `proveFor` [PR:55]; the backend names the `appId` it expects [PR:67]. No doc says who fixes `app_id` on the device or what ties it to the caller. A hostile app or page could ask for a proof under another app's `app_id` and challenge. How much that yields depends on E0.6-4: if one account serves several apps, the proof is the user's real sign-in to the other app.
- **Blocks:** E8.1 (the API freeze at M0), E0.9, E5.6, E8.5, E12.4.
- **Options:**
  - **A. Decide it with E0.6-4, and make it a requirement on E0.9:** the spec says how `app_id` is fixed and what ties it to the caller on each platform. *Pros:* one answer for the scope of an account and for this; consultant review. *Cons:* E8.1 waits on both.
  - **B. Rely on E0.6-4 alone.** If each app install has its own account, a proof under another app's `app_id` does not carry the user's pseudonym there; say so and add no tie. *Pros:* no new mechanism. *Cons:* holds only if E0.6-4 is answered A; a relayed challenge is still E0.6-5.
  - **C. Leave it to developers.** *Pros:* no work. *Cons:* in a shared-account design a hostile app could sign in elsewhere as the user.
- **Recommendation:** A. Decide before E8.1 freezes the API.
- **Answer (2026-12-09, card HAG-39, answered 2026-12-09T14:33:07Z):** recorded in [ADR-0061](adr/0061-app-id-binding-requirement-on-e0-9.md). The owner's answer, word for word:

  > Decide it with HAG-13, as a requirement on E0.9

  The option the owner chose, as the card showed it, word for word:

  > **Decide it with HAG-13, as a requirement on E0.9**
  >
  > The spec says how `app_id` is fixed and what ties it to the caller on each platform. Consultant review. E8.1 waits on both.

  It matches option A of this entry. E0.6-4 is answered: one account per app, on each device ([ADR-0047](adr/0047-one-account-per-app-on-each-device.md)).

### E0.6-23 — Should E0.9 treat joint re-enrollment after a revocation as a named threat?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification. Finding F-23.
- **Question:** When one device is revoked and the others re-enroll, must the spec keep those enrollments from linking the devices to each other?
- **Why it is open:** `s_d` rotates "When any device is revoked" [A:83]. The leaf commits to `s_d` [A:92], so every remaining device then needs a new leaf (an inference). Enrollments made close together may link those devices. OP-1 is about linking a revoked device to its account [A:186]; its notes do not name the devices that remain. Item 4 of E0.6-17 covers recovery only. E13.4 lists "revocation and enrollment leaks".
- **Blocks:** E0.9, E2.3 ★, E5.1 ★, E7.2 ★, E13.4.
- **Options:**
  - **A. Add it to E0.9 as a named item under OP-1,** beside items 3 to 6 of E0.6-17. *Pros:* it is not lost; the consultants see it with the rest of revocation. *Cons:* E0.9 grows.
  - **B. Leave it for the red team (E13.4) to find.** *Pros:* nothing to do now. *Cons:* found after the design is built.
- **Recommendation:** A.
- **Answer (2026-12-09, card HAG-45, answered 2026-12-09T14:35:07Z):** recorded in [ADR-0062](adr/0062-joint-re-enrollment-under-op-1.md). The owner's answer, word for word:

  > Add it to E0.9 under OP-1

  The option the owner chose, as the card showed it, word for word:

  > **Add it to E0.9 under OP-1**
  >
  > Not lost; the consultants see it with the rest of revocation.

  It matches option A of this entry.

### E0.6-24 — Is it acceptable that private reads rest on lattices alone?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (a security trade-off). Finding F-24. Was item 12 of E0.6-17.
- **Question:** Key exchange rests on two unrelated families, so both must break (D-007). Private reads rest on one. Is that accepted, or must reads get a second assumption?
- **Why it is open:** PIR is LWE-based [A:43], "lattice-based" in D-013. The residual-risk note on lattice and code cryptanalysis names the hybrid of two families as the mitigation [A:196]; that hybrid does not cover PIR queries. The malicious operator sees every query [A:26], and which record was read is what the PIR service must not learn [A:176]. A later break of LWE would show an operator who kept the queries which records were read (an inference: how a PIR query hides the index is not in the docs).
- **Blocks:** E11.1 ★ (the PIR spike), E0.9, E6.3, E9.5.
- **Options:**
  - **A. Accept it and list it as a residual risk.** *Pros:* honest; no change; D-013 already chose lattice-based PIR. *Cons:* read privacy is weaker than key exchange; a later break exposes past reads.
  - **B. Ask E11.1 and the consultants** whether a second, unrelated assumption can be added to reads, and at what cost. *Pros:* an informed choice between A and C. *Cons:* E11.1 grows; the answer may be that nothing practical exists.
  - **C. Require two families for reads,** as D-007 does for key exchange. *Pros:* consistent. *Cons:* no doc names such a scheme; the cost is unknown; may change D-013.
- **Recommendation:** B. It costs one question in a spike that is already planned.
- **Answer (2026-12-09, card HAG-46, answered 2026-12-09T14:35:20Z):** recorded in [ADR-0063](adr/0063-pir-second-assumption-question.md). The owner's answer, word for word:

  > Ask the PIR spike and the consultants

  The option the owner chose, as the card showed it, word for word:

  > **Ask the PIR spike and the consultants**
  >
  > Whether a second assumption can be added to reads and at what cost. One question in a spike already planned.

  It matches option B of this entry, which names E11.1, the PIR spike (entry text; the plan's E11.1 row confirms it is the PIR spike). This was also item 12 of E0.6-17, whose answer put it on the E0.9 checklist.

### E0.6-25 — Must pairing defend against a QR code the user is tricked into scanning?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (a security trade-off). Finding F-25. Was item 8 of E0.6-17.
- **Question:** Is a deceptive pairing QR code inside what pairing must defend against?
- **Why it is open:** The existing device scans a QR code, checks the keys against its commitment, confirms the short authentication string and sends `k_id` and `k_data` [A:143], [A:145]. Those checks stop a man-in-the-middle. They do not stop an attacker who gets the user to scan the attacker's own QR code; the checks then pass and the attacker receives the whole account. E13.5 lists "pairing man-in-the-middle" only. E3.4 has a "timed hold on risky actions", and no doc says pairing is one.
- **Blocks:** E3.3 ★, E0.9 (pairing), E8.7 (`ZaruPairDevice`), E13.5.
- **Options:**
  - **A. In scope.** Make it a requirement on E0.9 and E3.3: the spec says what the existing device must show or require before it sends the keys. *Pros:* closes a path to full account takeover. *Cons:* design and UX work under ★ review.
  - **B. A residual risk, with a warning on the pairing screen.** *Pros:* little work. *Cons:* one scan gives away the account; a warning is a weak defence.
- **Recommendation:** A.
- **Answer (2026-12-09, card HAG-41, answered 2026-12-09T14:34:00Z):** recorded in [ADR-0064](adr/0064-deceptive-pairing-qr-in-scope.md). The owner's answer, word for word:

  > In scope

  The option the owner chose, as the card showed it, word for word:

  > **In scope**
  >
  > A requirement on E0.9 and E3.3: the spec says what the existing device must show or require before it sends the keys. Design and UX work under high-risk review.

  It matches option A of this entry. This was also item 8 of E0.6-17, whose answer put it on the E0.9 checklist.

### E0.6-27 — Are the build pipeline, dependencies and the release key inside the threat model?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification. Finding F-27.
- **Question:** Does Zaru claim anything against an attacker who controls the CI pipeline, a third-party dependency or the release-signing key, and which tasks must show it?
- **Why it is open:** The docs name controls: signed artifacts, an SBOM and a reproducibility check (E0.2); reproducible builds and a signed release log (E10.5); pinned crypto libraries (E1.1); SLH-DSA for releases (D-008); release hashes in the log (D-019), [A:75]; signing keys in KMS (D-020); a key ceremony (H13). No doc names the attacker these answer. Not stated: who must reproduce a build before its hash enters the log, what covers dependencies other than the pinned crypto libraries, which key signs a release and who may use it. The answer to E0.6-6 covers delivery only, and its required check trusts the release log.
- **Blocks:** E0.2, E10.5, E1.1, E9.3, E12.11, E13.1 (the red team's scope), H13.
- **Options:**
  - **A. In scope.** The threat model names this attacker, and E0.2 and E10.5 must state who reproduces a build before its hash is logged, how dependencies are controlled, and which key signs releases. *Pros:* the release log, which the E0.6-6 check relies on, gets a stated defence; fits D-022. *Cons:* more work in E0.2 and E10.5; one more red-team suite.
  - **B. A non-goal, like store delivery.** *Pros:* no work. *Cons:* the E0.6-6 check would then verify against a log that an attacker in the pipeline could fill.
  - **C. In scope for the release key and the log; dependencies a residual risk.** *Pros:* smaller. *Cons:* a hostile dependency meets only pinning and the SBOM.
- **Recommendation:** A.
- **Answer (2026-12-09, card HAG-43, answered 2026-12-09T14:35:30Z):** recorded in [ADR-0065](adr/0065-build-pipeline-dependencies-release-key-in-scope.md). The owner's answer, word for word:

  > In scope

  The option the owner chose, as the card showed it, word for word:

  > **In scope**
  >
  > E0.2 and E10.5 must state who reproduces a build, how dependencies are controlled and which key signs releases. More work and one more red-team suite.

  It matches option A of this entry.

### E0.6-28 — What holds if the log witnesses collude?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (a security trade-off). Finding F-28.
- **Question:** After M4, is a split view signed by Zaru together with its witnesses an accepted residual risk, and does the two-endpoint cross-check stay on?
- **Why it is open:** From M4, "at least two independent witnesses co-sign heads"; "Until M4, clients cross-check heads through two separate endpoints" [A:165]. No doc says what holds if the witnesses collude with Zaru or with each other, or whether the cross-check goes on after M4. D-014 says outright that a self-run relay "gives no non-collusion guarantee"; nothing similar is said of the witnesses.
- **Blocks:** E4.3, E4.2 ★, E0.9, H10 (what the witness agreements must require), E9.5.
- **Options:**
  - **A. Accept it as a residual risk and say so.** *Pros:* honest; no work. *Cons:* anonymity against a split view then rests on the witnesses staying independent.
  - **B. A, and ask E4.3 to say whether the cross-check stays on after M4,** and what the witness agreements (H10) must require. *Pros:* keeps a check that does not rest on the witnesses; informs H10. *Cons:* a little more scope.
  - **C. Ask E0.9 for a defence that does not rest on honest witnesses.** *Pros:* the strongest. *Cons:* open-ended design work.
- **Recommendation:** B.
- **Answer (2026-12-09, card HAG-47, answered 2026-12-09T14:37:32Z):** recorded in [ADR-0066](adr/0066-colluding-witnesses-accepted-cross-check-to-e4-3.md). The owner's answer, word for word:

  > Accept, and E4.3 says whether the cross-check stays

  The option the owner chose, as the card showed it, word for word:

  > **Accept, and E4.3 says whether the cross-check stays**
  >
  > Also says what the witness agreements (H10) must require. Keeps a check that does not rest on the witnesses.

  It matches option B of this entry.

### E0.6-29 — What protects a strict-mode backend against a split view aimed at it?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification. Finding F-29.
- **Question:** Must the server SDK run the same log checks as the client, and must a backend's log fetches be hidden from Zaru?
- **Why it is open:** The backend verifies "against a log-consistent root" [A:109]. The checks that make a root consistent, keeping the last head, consistency proofs and the cross-check, are stated for clients [A:161] to [A:165]. E5.3 depends on E4.2, but no doc says the server SDK (E12.3) runs them. A backend is not anonymous, and no doc says its requests for roots go through OHTTP (D-014 covers "client traffic"). So a server can show one backend its own view of the log. The answer to E0.6-2 already asks E0.9 to separate root fetches from sign-ins.
- **Blocks:** E5.3 ★, E12.3, E4.2 ★, E0.9, E13.4.
- **Options:**
  - **A. Make it a requirement on E0.9:** the spec states which log checks the server SDK runs and whether its fetches go through OHTTP. *Pros:* decided once, with the E0.6-2 work, under consultant review. *Cons:* E0.9 and E12.3 grow.
  - **B. The server SDK runs the client's checks; its fetches are not hidden.** *Pros:* simple. *Cons:* Zaru sees which backend fetches and when; a protocol decision taken without the consultants.
  - **C. Accept it:** a backend relies on consistency proofs and, from M4, on witnesses. *Pros:* no work. *Cons:* before M4 nothing stated protects a backend that is singled out.
- **Recommendation:** A.
- **Answer (2026-12-09, card HAG-48, answered 2026-12-09T14:37:51Z):** recorded in [ADR-0067](adr/0067-backend-split-view-requirement-on-e0-9.md). The owner's answer, word for word:

  > A requirement on E0.9

  The option the owner chose, as the card showed it, word for word:

  > **A requirement on E0.9**
  >
  > The spec states which log checks the server SDK runs and whether its fetches go through OHTTP. Decided with the HAG-22 work.

  It matches option A of this entry.

### E0.6-30 — Is the Zcash reference a standing rule for all zero-knowledge design?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification. Follows the answer to E0.6-9 ([ADR-0045](adr/0045-nullifier-linking-owner-answer.md)).
- **Question:** (1) *Settled; see below.* (2) Is the Zcash reference a standing rule for all of Zaru's zero-knowledge design, or only for the nullifier?
- **Part (1) is settled.** The owner answered the follow-up on card HAG-26 on 2026-12-09; both answers are recorded word for word under E0.6-9 and in ADR-0045. Options 1A to 1C below are kept so that references still hold, and are withdrawn. Part (2) is not covered by either answer.
- **Why it was open:** The first answer to E0.6-9 was: "I believe it should be handled like how ZCash handles their Zero Knowledge work. Zaru is inspired by ZCash." It names none of options A, B or C. The second answer, to the follow-up on the card, speaks of the nullifier question only. Neither says whether the Zcash reference holds for other zero-knowledge design choices. The repo docs do not describe Zcash, and agents may neither assume what is meant nor take a design from outside the docs without being told to (D-028). One caution, from general knowledge and not checked against any source: Zcash's own proof systems are built on elliptic curves, which D-004 and D-006 ban. Read as "use what Zcash uses", the answer would conflict with binding decisions.
- **Blocks:** a possible `decisions.md` entry (stop condition 3), and any later zero-knowledge design choice that would cite Zcash. It no longer holds E0.9 on the nullifier; see ADR-0045.
- **Options for (1):**
  - **A. A design direction for E0.9.** The consultants take Zcash's nullifier design as the model and adapt it inside D-004 to D-009. This is option C of E0.6-9 with a direction added. *Pros:* proper review; the binding decisions hold. *Cons:* E0.9 grows; it must be shown that the model fits a challenge the verifier chooses.
  - **B. Fix a Zcash-style construction now,** before E0.9. This is option A of E0.6-9 with a direction added. *Pros:* early certainty for E2.2. *Cons:* a protocol decision taken without the consultants; an agent would have to study Zcash outside the repo.
  - **C. Process, not construction:** do zero-knowledge work the way the Zcash project does. *Pros:* none known until the practices are named. *Cons:* the owner would need to name them; the nullifier question stays open.
- **Options for (2), entry text, withdrawn:** these were the entry's own options; the card offered different ones (below). They are kept so that references still hold.
  - **A. A standing rule:** Zcash is the reference design for Zaru's zero-knowledge work, always inside D-004 to D-009. It is then proposed as a `decisions.md` entry. *Pros:* E0.9 and the consultants get one stated reference. *Cons:* must be worded so that it can never be read as allowing Zcash's primitives.
  - **B. This question only.** *Pros:* narrow. *Cons:* the same question returns for the next design choice.
- **Recommendation (entry text, withdrawn):** 2A, worded so that D-004 to D-009 always win. The card recommended its first option, "A design reference, not a rule", the opposite direction; the review found the mismatch (third review S2, red team N4).
- **Options for (2), as the card showed them (card HAG-60):**

  Option 1 (the card recommended it):

  > **A design reference, not a rule**
  >
  > For zero-knowledge questions, agents and consultants look at how Zcash structures it first. The approved primitives always win, and nothing is adopted without the consultants.

  Option 2:

  > **Only for the nullifier**
  >
  > It stays as answered on HAG-26 and applies nowhere else.

  Option 3:

  > **A standing rule**
  >
  > Follow Zcash design patterns wherever they need no number theory. Strongest steer; highest chance of being over-applied.

- **Answer (2026-12-09, card HAG-60, answered 2026-12-09T14:55:43.852Z):** recorded in [ADR-0069](adr/0069-zcash-is-a-design-reference-not-a-rule.md). The question as the card asked it:

  > **Should "inspired by Zcash" be written down as a rule for zero-knowledge design, beyond the sign-in nullifier?** You said it when answering the nullifier question (HAG-26), and it is settled there. No doc says it for anything else.
  >
  > One caution: Zcash is built on elliptic curves, which you have banned outright. Only its structure can carry over, never its cryptography. A broad rule could be misread by an agent as permission to copy a Zcash mechanism.

  The owner's answer, word for word:

  > A design reference, not a rule
  >
  > Note: ZCash is purely a soft role-model for zero-knowledge transactions. Zaru operates differently than ZCash and we need to (1) always be cryptographically secure from quantum related hacking and the chance of computational efficiency with large number and prime number compute and (2) be able to develop for developers to help aid in code integration for secure and private authentication, authorization, and data CRUD operations.

  The option the owner chose, as the card showed it, word for word:

  > **A design reference, not a rule**
  >
  > For zero-knowledge questions, agents and consultants look at how Zcash structures it first. The approved primitives always win, and nothing is adopted without the consultants.

  It is the card's recommended option. Agent reading: Zcash is a design reference only, never a source of Zaru's cryptography; D-004 to D-009 always win (ADR-0069).

### E0.6-31 — Three points the answers to E0.6-3 and E0.6-7 leave open

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification. Follows [ADR-0042](adr/0042-architecture-stands-on-tenants-and-metering.md) and [ADR-0044](adr/0044-web-lower-assurance-stated.md).
- **Question:** The owner chose option A in both entries. Each entry's recommendation or question carried a further point that the chosen option does not cover. What is the answer to each?
- **(1) Who redesigns the meters, and under what rule?** The answer to E0.6-3 says the meters in `product.md` "are redesigned to fit" [PR:93], [PR:94], [PR:95]. It names no task. The recommendation named E0.9, "under the rule that no meter may tell a component more than its row in the table". *Blocks:* E5.6, E9.4, E0.9.
  - **1A. E0.9 designs the meters under that rule.** *Pros:* the privacy rule is set with the protocol and seen by the consultants. *Cons:* E0.9 takes on a billing matter.
  - **1B. A separate task, after E0.9 and before E5.6 and E9.4 need meters.** *Pros:* E0.9 stays on protocol. *Cons:* a new task in the plan; the meters could come late.
- **(2) How does the web sealing key meet D-011?** `architecture.md` names WebAuthn PRF as the web sealing key [A:84]. D-011 asks for hardware-bound symmetric keys and says a P-256 key is never the only protection. No doc says what WebAuthn PRF rests on. *Blocks:* E3.1 ★, E12.4.
  - **2A. E3.1 records in its ADR what WebAuthn PRF rests on,** and stops for the owner if it cannot meet D-011. *Pros:* evidence before a decision. *Cons:* web sealing may stall.
  - **2B. Web sealing is exempt from D-011,** under the lower-assurance statement of ADR-0044. *Pros:* unblocks the web. *Cons:* weakens D-011 on one platform; changes `decisions.md`.
- **(3) What is claimed for the web after signed bundles?** The answer to E0.6-7 covers the time "until E12.11". The question also asked about afterwards. *Blocks:* E12.11, E8.10, E9.5.
  - **3A. The ADR-0044 statement stays until E12.11 shows,** in its own ADR, that signed bundles remove the reliance on the code server and on TLS. *Pros:* the claim follows the evidence. *Cons:* the web may stay lower assurance after M4.
  - **3B. The statement lapses at M4 with E12.11.** *Pros:* simple. *Cons:* unproven.
- **Recommendation:** 1A, 2A and 3A.
- **Answer (2026-12-09, card HAG-50, answered 2026-12-09T14:41:03Z):** recorded in [ADR-0068](adr/0068-metering-rule-web-sealing-and-web-claim.md). The owner's answer, word for word:

  > The recommended set

  The option the owner chose, as the card showed it, word for word:

  > **The recommended set**
  >
  > As listed above.

  The option's detail, "As listed above.", points to the set in the card's question, which read, word for word:

  > **Three follow-ups to your answers on HAG-23 and HAG-25:**
  >
  > 1. Who redesigns the billing meters, and under what rule?
  > 2. How does the web sealing key (WebAuthn PRF) meet D-011?
  > 3. What is claimed for the web after signed bundles arrive?
  >
  > Recommended set: (1) E0.9 designs the meters under the rule that no meter tells a component more than the architecture allows; (2) E3.1 records what WebAuthn PRF rests on and stops for you if it cannot meet D-011; (3) the lower-assurance statement stays until E12.11 shows signed bundles remove the reliance on the code server and TLS.

  It matches options 1A, 2A and 3A of this entry. The card worded the meter rule as "no meter tells a component more than the architecture allows"; the entry's wording ("its row in the table") is entry text. The re-review (finding R2) had noted that the cards for E0.6-3 and E0.6-7 already named E0.9 for the meters and E3.1 for WebAuthn PRF; this answer confirms both.

### E0.6-32 — What status do ADRs have when they only restate an existing doc?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification. From the independent re-review, findings R3 and R4 (copied in [docs/reviews/e0.6-threat-model/](reviews/e0.6-threat-model/3-re-review-FAIL-narrow.md)).
- **Question:** The rule in ADR-0039 covers three kinds of record: owner answers, implementation mechanics and ★ records. Records 0001 to 0028 restate rows of `decisions.md`, and records 0030 to 0038 restate sections of `architecture.md`. What status should they have?
- **Why it was open:** Neither group fits the three kinds. The branch had marked 0001 to 0028 Accepted and 0030 to 0038 Proposed until merge and consultant review. That split was an agent reading, not the owner's rule, and no entry had asked.
- **Blocks:** nothing outside this log; `decisions.md` and `architecture.md` bind either way.
- **Options** (as asked on the card):
  - **Keep the split.** Restated decisions are Accepted, since you already decided them. Restated architecture stays Proposed until merge and consultant review, since the protocol is not yet reviewed.
  - **All Accepted when the pull request merges.** Simpler. Protocol records would read as accepted before the consultants have seen them.
  - **All Proposed until you accept each.** Tightest. 37 records wait on you one by one.
- **Recommendation:** the first option.
- **Answer (2026-12-09, card HAG-54, answered 2026-12-09T14:30:28Z):** recorded in [ADR-0054](adr/0054-status-of-restating-adrs.md). The owner's answer, word for word:

  > Keep the split

  The option the owner chose, as the card showed it, word for word:

  > **Keep the split**
  >
  > Restated decisions are Accepted, since you already decided them. Restated architecture stays Proposed until merge and consultant review, since the protocol is not yet reviewed.

  No status changes: these were already the statuses on this branch.

### E0.6-33 — Which task makes a developer's build run the required check?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification. From the independent re-review, finding R13. Follows [ADR-0043](adr/0043-client-code-delivery-non-goal.md).
- **Question:** The owner chose "Non-goal, plus a required check" for E0.6-6: the developer's build verifies SDK artifacts against the release log. Which task builds that check, and what makes it run in a developer's build?
- **Why it was open:** The entry listed E10.5, E9.3 (`zaru log verify`), E9.5 and E12.11 as the tasks it bears on. E10.5 delivers "Anyone can verify SDK binaries"; E9.3 delivers the CLI with `zaru log verify`. No doc says that a developer's build must run the check, or which task makes it do so (for example a build plugin for Flutter and for the server SDKs, or a step in the SDK's own install).
- **Blocks:** E10.5, E9.3, E8.10, E12.3, E9.5.
- **Options:**
  - **A. E10.5 owns it:** it delivers the check and the way each SDK's build runs it. *Pros:* one task holds the release log and its check. *Cons:* E10.5 grows; it touches every SDK's build.
  - **B. E9.3 owns the tool, and each SDK task (E8.10, E12.3) wires it into its build.** *Pros:* the check sits where developers already work. *Cons:* spread over several tasks; easy to miss in one SDK.
  - **C. A new task** for build-time verification, after E10.5 and E9.3. *Pros:* clear ownership. *Cons:* a new task in the plan.
- **Recommendation:** A. The release log and the check that trusts it belong together.
- **Options, as the card showed them (card HAG-61):**

  Option 1 (the card recommended it):

  > **E10.5 owns the check and how each SDK build runs it**
  >
  > One owner for the whole check. Simplest to track.

  Option 2:

  > **E9.3 builds the tool; each SDK task wires it in**
  >
  > Splits the work across E9.3, E8.10 and E12.3. Each SDK team fits it to its own build.

  Option 3:

  > **A new task**
  >
  > Clearest scope; adds a row to the plan.

- **Answer (2026-12-09, card HAG-61, answered 2026-12-09T14:59:43.133Z):** recorded in [ADR-0070](adr/0070-e10-5-owns-the-sdk-build-check.md). The question as the card asked it:

  > **Which task in the plan should own the build check you required on HAG-24?** That check makes a developer build verify the SDK files against the release log. No task in the plan has it yet.

  The owner's answer, word for word:

  > E10.5 owns the check and how each SDK build runs it

  The option the owner chose, as the card showed it, word for word:

  > **E10.5 owns the check and how each SDK build runs it**
  >
  > One owner for the whole check. Simplest to track.

  It matches option A of this entry. The plan's E10.5 row is to be edited (protected path; listed in the [second fix report](reviews/e0.6-threat-model/4-fix-report-2.md)).

### E0.6-34 — Is the host app trusted with its own users' keys and data?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (a security trade-off). From the E0.6 red team at `1c166fb`, blocker B2.
- **Question:** as the card asked it, below.
- **Why it was open:** The threat model marked threats B-7 and C-13 as answered by "Keys never leave that app sandbox" ([ADR-0047](adr/0047-one-account-per-app-on-each-device.md)), but that sandbox is the host app's own. D-003(2) covers an app knowing its user, not reading that user's vault.
- **Blocks:** any claim about the host app in E8.1, E3.1 and E9.5; threat-model threats B-7 and C-13 are open.
- **Options, as the card showed them (card HAG-63):**

  Option 1 (the card recommended it):

  > **Accepted limit, stated in the docs**
  >
  > A malicious or hacked app can read its own users’ data in that app, and nothing in other apps. Written beside D-003; the wording comes to you.

  Option 2:

  > **Ask E0.9 and the consultants first**
  >
  > They say whether the SDK can keep any key from its host app. Until then the docs make no claim either way.

  Option 3:

  > **Not acceptable**
  >
  > Keys must live outside each app, for example in a separate Zaru app or an operating-system service. Per-app accounts and the SDK design would change.

- **Answer (2026-12-09, card HAG-63, answered 2026-12-09T14:56:46.640Z):** recorded in [ADR-0073](adr/0073-host-app-trust-research-first.md). The question as the card asked it:

  > **Is the app that embeds the SDK trusted with its own users’ keys and data?** You chose one account per app (HAG-13). The SDK runs inside the app, so the app’s own code can read that account’s keys (`k_id`, `k_data`) and the decrypted data, and could send them to its backend. The threat model marked this as answered by "keys never leave the app sandbox", but the sandbox is the app’s own.
  >
  > What I know: the damage stops at that one app’s account, which is what per-app accounts buy. I know of no way for an SDK to hide keys from the app it runs in; I have not researched it.

  The owner's answer, word for word:

  > Research it first, determine what the secure protocol is and determine the balance of that with how a developer would utilize Zaru in a broad way.

  The answer is free text and names no option: research first. The research runs separately and its options come back to the owner. Until then the docs make no claim either way.

- **Follow-up answers (recorded by docs sync 1):**

- **Default** (card HAG-63, asked 2026-12-09T19:00:31.510Z, answered 2026-12-09T20:27:42.071Z). The question as the card asked it:

  > **Default: may an app read its own users` keys and data inside that app (and nothing in other apps)?** Research: `docs/research/host-app-trust.md` (branch `research-host-app-trust`). Finding: no published design hides keys from the app that shows the data unless the keys move out of that app. This default is easiest for developers and works on iPhone, Android and web. If yes, the limit is written into the binding decisions with wording you approve.

  The owner's answer, word for word:

  > seems to be a developer optional feature, so both are good

  Free text; names no option.

- **Stronger options** (card HAG-63, asked 2026-12-09T19:00:31.510Z, answered 2026-12-09T20:20:45.897Z). The question as the card asked it:

  > **Which stronger options should ship first?** Pick any.

  Chosen option(s): "Keys stay in the phone`s security chip"; "A separate Zaru app".

  The owner's answer, word for word:

  > Keys stay in the phone`s security chip; A separate Zaru app
  >
  > Note: How does a separate Zaru app work and what data does the Zaru app contain? is this secure and useful?

- **Apple post-quantum keys** (card HAG-63, asked 2026-12-09T19:00:31.510Z, answered 2026-12-09T20:20:01.834Z). The question as the card asked it:

  > **May we test Apple`s new post-quantum keys in the iPhone security chip?** Announced 2025; strength level not confirmed, and Apple`s example mixes in an elliptic curve we would not use. Test only, no commitment.

  Chosen option(s): "Yes, test it".

  The owner's answer, word for word:

  > Yes, test it

- **Effect:** D-003 (4) and D-046 (approved on HAG-79); plan rows E3.6 to E3.8. HAG-77 DS-3: "Chip mode in M3; Zaru app after M4, once research sizes it and answers your questions about it" (E3.7 in M3; E3.8 after M4). HAG-77 DS-6 confirmed the wording of D-003 (4): "Correct".

### E0.6-35 — How does a strict-mode client learn its backend's key?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (a security trade-off). From the E0.6 red team at `1c166fb`, S4.
- **Question:** as the card asked it, below.
- **Why it was open:** [ADR-0048](adr/0048-sdks-provide-the-strict-mode-channel.md) sends the channel design to E0.9, but the E0.9 requirement list omitted how the backend's key reaches the client. Shipping it in the app rests on store delivery, a non-goal; fetching it from Zaru's log tells Zaru which app a client uses.
- **Blocks:** E0.9 (the strict-mode channel), E8.1, E12.3; whether strict mode's "Full (D-004)" rating holds against an attacker posing as the backend.
- **Options, as the card showed them (card HAG-64):**

  Option 1 (the card recommended it):

  > **Requirement on E0.9; no full rating until designed**
  >
  > The spec and the consultants design it. Until then the docs do not claim full security for strict mode.

  Option 2:

  > **Ship the key inside the app**
  >
  > Simple, but it then rests on app-store delivery, which you made a non-goal (HAG-24).

  Option 3:

  > **Fetch the key from Zaru’s log**
  >
  > Tamper-evident, but Zaru learns which app a client uses, against your HAG-23 answer.

- **Answer (2026-12-09, card HAG-64, answered 2026-12-09T14:58:09.035Z):** recorded in [ADR-0074](adr/0074-strict-mode-backend-key-research-first.md). The question as the card asked it:

  > **In strict mode, how does the user’s app learn its backend’s public key?** You put the app-to-backend channel in scope (HAG-14), and `product.md` rates strict mode as full security against your attacker. That holds only if the client has the backend’s real key; otherwise the attacker can pose as the backend. The red team found that each known route has a cost, and the list of requirements for the protocol spec (E0.9) leaves the question out.

  The owner's answer, word for word:

  > Using red team's findings, do more research to determine what the best answer is for a secure means of public key handling; is this something that is modular that the developer can determine how to handle? Is this something easy to just encrypt and have a specific ZK handshake?

  The answer is free text and names no option: research first. The research runs separately and its options come back to the owner. Until then the docs make no claim either way.

- **Follow-up answers (recorded by docs sync 1):**

- **Question** (card HAG-64, asked 2026-12-09T18:59:18.181Z, answered 2026-12-09T20:37:24.535Z). The question as the card asked it:

  > **Who vouches for a backend server`s key?** The app must know it is talking to the real backend. Research: `docs/research/strict-channel.md` (branch `research-strict-channel-key`). The reviewer found that if Zaru alone vouches, anyone who controls Zaru`s signing key could pose as any backend, and until outside log witnesses exist (launch, M4) that could stay hidden.

  The owner's answer, word for word:

  > investigate more on which would be the most secure and maintainable while also being private and not so controlling

  Free text; names no option.

- **Question** (card HAG-64, asked 2026-12-09T18:59:18.181Z, answered 2026-12-09T20:34:31.797Z). The question as the card asked it:

  > **May developers pick a weaker option such as "trust the first key you see"?** It is easier to set up but an attacker present on first contact wins.

  Chosen option(s): "No".

  The owner's answer, word for word:

  > No

- **Question** (card HAG-64, asked 2026-12-09T18:59:18.181Z, answered 2026-12-09T20:33:31.768Z). The question as the card asked it:

  > **Is a public list of which apps have a backend acceptable?** Zaru would keep a public list naming apps (never users) that run their own backend. Does this fit your earlier ruling on what Zaru may learn (HAG-23)?

  The owner's answer, word for word:

  > is this something that can be similar to Zcash of a feature of optional transparency and optional privacy? so the developer can choose I suppose?

  Free text; names no option.

- **Question** (card HAG-64, asked 2026-12-09T18:59:18.181Z, answered 2026-12-09T20:28:04.275Z). The question as the card asked it:

  > **Accept the finding that no encrypted or zero-knowledge handshake can replace a key the app already trusts?** A handshake moves trust, it does not create it; something the app trusts beforehand is always needed.

  The owner's answer, word for word:

  > explain more

  Free text; names no option.

- **Question** (card HAG-64, asked 2026-12-09T20:28:30.094Z, answered 2026-12-09T20:33:03.937Z). The question as the card asked it:

  > **Explained: why a handshake cannot replace a key the app already trusts.**
  >
  > When the app first connects, it must be sure it is talking to *your* backend and not an impostor in the middle.
  >
  > Any handshake, encrypted or zero-knowledge, works the same way: the other side proves it holds a certain key. That only helps if the app already knows *which* key is the right one. An impostor can run the same handshake perfectly with *its own* key. The math checks out, and the app is fooled.
  >
  > So something must tell the app the right key in advance: a key built into the app, or a public log it trusts (the options in question 1). A zero-knowledge proof adds nothing here, because nothing about the backend`s key is secret; the only question is whose key it is.
  >
  > Accepting this means the design always starts from one of the trusted-key options above, as every secure messaging system does today.

  Chosen option(s): "Accept".

  The owner's answer, word for word:

  > Accept

- **Question** (card HAG-64, asked 2026-12-09T20:33:43.294Z, answered 2026-12-09T20:34:00.162Z). The question as the card asked it:

  > **Yes, it can work like Zcash`s optional transparency: the developer chooses.**
  >
  > - **Listed:** Zaru vouches for the backend`s key and records it in the public log, so the app`s name appears there (never its users). Anyone can check the key; this pairs with the developer`s own built-in key.
  > - **Unlisted:** the developer builds their own backend key into the app and Zaru vouches for nothing, so the app appears in no public list. Equally strong against impostors; the cost is that the developer alone guards that key, and replacing it needs an app update.
  >
  > Both meet the security floor. Which should be the default when a developer does not choose?

  Chosen option(s): "Unlisted by default, listed on request".

  The owner's answer, word for word:

  > Unlisted by default, listed on request

- **Question** (card HAG-64, asked 2026-12-09T20:47:22.816Z, answered 2026-12-09T21:03:46.552Z). The question as the card asked it:

  > **Listed apps: should Zaru only record the backend`s key in its public log, or also sign (certify) it?** Research: `docs/research/backend-key-vouching.md` (branch `research-backend-key-vouching`), reviewed. Recommended setup: the developer holds offline master keys that sign the backend`s short-lived keys; Zaru is not involved for unlisted apps, with one limit: apps check Zaru`s log time as a clock, so a hacked Zaru could make keys look expired (a denial of service, not impersonation); the protocol design bounds this.

  Chosen option(s): "Record only".

  The owner's answer, word for word:

  > Record only

- **Question** (card HAG-64, asked 2026-12-09T20:47:22.816Z, answered 2026-12-09T21:03:06.770Z). The question as the card asked it:

  > **How many offline master keys should a developer keep?** These keys vouch for the backend. Losing or having one stolen is the main risk.

  The owner's answer, word for word:

  > One seems like a risk. What are the security concerns of Two and Three?

  Free text; names no option.

- **Question** (card HAG-64, asked 2026-12-09T20:47:22.816Z, answered 2026-12-09T21:00:41.690Z). The question as the card asked it:

  > **May the independent log checkers (witnesses) use ML-DSA?** Witnesses are outside organizations that co-sign Zaru`s public log from launch (M4), so no single party controls it. All witnesses today use ML-DSA (quantum-safe) or elliptic curves. Zaru itself still signs only with SLH-DSA.

  The owner's answer, word for word:

  > Give me a scenario of who this independent log checker is and what do you mean they may use ML-DSA?

  Free text; names no option.

- **Question** (card HAG-64, asked 2026-12-09T21:01:34.793Z, answered 2026-12-09T21:02:45.461Z). The question as the card asked it:

  > **Explained: who a log checker (witness) is, and what "may use ML-DSA" means.**
  >
  > Zaru keeps a public log of backend keys. Risk: Zaru (or a thief of its key) shows your app one version of the log and everyone else another, hiding a fake key.
  >
  > **Scenario:** a university security lab and a nonprofit each run a small free server. Every few minutes it fetches Zaru`s log, checks nothing old was changed, and signs "I saw this version". Your app accepts a log version only with Zaru`s signature **plus** two such co-signatures, so Zaru alone cannot lie.
  >
  > Each checker signs with its own key. Existing checkers (they serve other public logs today) use ML-DSA, a quantum-safe signature, or older elliptic curves. **The question:** accept their ML-DSA signatures, or require SLH-DSA, which few support yet?

  The owner's answer, word for word:

  > I'm still not sure why we accept their signatures, are you saying they are an outside observing attempting to do a 'read' request and Zaru must confirm if they're authorized?

  Free text; names no option.

- **Question** (card HAG-64, asked 2026-12-09T21:04:08.201Z, answered 2026-12-09T21:05:44.778Z). The question as the card asked it:

  > **Checkers do not ask Zaru for anything and see no user data. Should apps require their co-signature?**
  >
  > A checker only reads Zaru`s public list of backend keys (public keys, not secrets). It signs "I saw this list". Your app checks that signature itself, offline. Purpose: catch Zaru (or a thief of Zaru`s servers) showing one app a fake backend key while showing everyone else the real list.
  >
  > Without checkers the developer`s master key still blocks fake keys; checkers add a second line if a master key is stolen.

  The owner's answer, word for word:

  > what happens if we allow both ML-DSA and SLH-DSA over just SLH-DSA?

  Free text; names no option.

- **Question** (card HAG-64, asked 2026-12-09T21:04:08.201Z, answered 2026-12-09T21:04:33.065Z). The question as the card asked it:

  > **Master keys: two or three?** Both store the keys offline (for example a hardware key in a safe).
  >
  > - **Two, either one signs:** lose one, you still work. But a thief with just one can vouch for a fake backend.
  > - **Two, both must sign:** a thief with one can do nothing. But lose one and you can never change backend keys again; users must re-enroll.
  > - **Three, any two sign:** lose one, still work; a thief with one can do nothing. Cost: three safe places, two people or trips per change.

  Chosen option(s): "Three, any two sign".

  The owner's answer, word for word:

  > Three, any two sign

- **Question** (card HAG-64, asked 2026-12-09T21:06:07.973Z, answered 2026-12-09T21:12:54.357Z). The question as the card asked it:

  > **Checkers: accept the standard checker signature (ML-DSA-44), or require SLH-DSA?** Spec: `C2SP tlog-cosignature` ("Witnesses SHOULD use ML-DSA-44").
  >
  > ML-DSA-44 is quantum safe but at strength level 2, below Zaru`s level 5 floor. It guards only the second line; your master keys (SLH-DSA, level 5) still block fake keys. An attacker must break ML-DSA **and** steal two master keys.
  >
  > Apps carry one extra small checker routine (verify only; Zaru never signs with ML-DSA).

  Chosen option(s): "SLH-DSA only".

  The owner's answer, word for word:

  > SLH-DSA only

- **Effect:** D-040 (approved on HAG-79) ("Three, any two sign"; HAG-77 DS-2: "Any two sign the middle key and master-key changes"), D-045; D-008 and D-019 (witnesses "SLH-DSA only"); plan rows E5.9, E4.3.

### E0.6-36 — May strict-mode traffic rest on the key exchange alone?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (a security trade-off). From the E0.6 red team at `1c166fb`, S5.
- **Question:** as the card asked it, below.
- **Why it was open:** The strict-mode channel carries app and user data under the two-family key exchange (D-007) alone, the same tension as pairing (E0.6-16). No doc raised it.
- **Blocks:** E0.9 (the strict-mode channel), E12.3.
- **Options, as the card showed them (card HAG-65):**

  Option 1 (the card recommended it):

  > **State it as a limit and ask E0.9 and the consultants**
  >
  > The docs say channel traffic is safe only while one of the two key-exchange families holds. The spec asks whether a second secret is possible.

  Option 2:

  > **Accept and close**
  >
  > D-009 covers stored data and key handover only; D-007 is the protection for traffic.

  Option 3:

  > **Require a second secret**
  >
  > Strict mode is not offered until traffic no longer rests on the key exchange alone.

- **Answer (2026-12-09, card HAG-65, answered 2026-12-09T14:59:05.524Z):** recorded in [ADR-0075](adr/0075-strict-mode-traffic-research-first.md). The question as the card asked it:

  > **May the strict-mode channel between an app and its backend rest on the key exchange alone?** Your D-009 wording (HAG-58) covers a user’s stored data and keys handed to another device. This channel carries app and user data in transit, protected only by the two-family key exchange (D-007). Someone who records it and later breaks both families could read that traffic. No doc raises this.
  >
  > What I know: a second secret needs something shared in advance, and a first sign-in has none. I have not researched alternatives.

  The owner's answer, word for word:

  > Do the research to come up with an optimal solution to prevent hackers from accessing or decoding/reading. Determine a road-map for how the flow of this data can best be exchanged for security.

  The answer is free text and names no option: research first. The research runs separately and its options come back to the owner. Until then the docs make no claim either way.

- **Follow-up answers (recorded by docs sync 1):**

- **Traffic** (card HAG-65, asked 2026-12-09T18:59:18.181Z, answered 2026-12-09T21:15:13.890Z). The question as the card asked it:

  > **How should app traffic be protected against someone who records it now to decrypt later?** Research: same doc, part B. Finding: at first contact, only a secret carried outside the network adds protection beyond the two quantum-safe key exchanges.

  Chosen option(s): "Fresh key per session + vault + optional in-person secret".

  The owner's answer, word for word:

  > Fresh key per session + vault + optional in-person secret
  >
  > Note: I believe ZCash does an operation where keys are thrown away and re-issued on certain operations, we could do the same for Zaru and its end users.

- **Renewals** (card HAG-65, asked 2026-12-09T18:59:18.181Z, answered 2026-12-09T21:14:02.653Z). The question as the card asked it:

  > **May session renewal steps use one key-exchange family instead of both?** Decision D-007 requires both families together. Using one for renewals is faster but weaker.

  The owner's answer, word for word:

  > Are these keys when used essentially automatic for the end user if deciding to use two?

  Free text; names no option.

- **Renewals, re-asked** (card HAG-65, asked 2026-12-09T21:14:22.601Z, answered 2026-12-09T21:14:41.138Z). The question as the card asked it:

  > **Yes, fully automatic either way: the app library makes and renews these keys in the background; the end user never sees or handles them.**
  >
  > So: may renewals inside a long session use one family (ML-KEM) instead of both?
  >
  > The only difference is cost: a renewal with both needs a fresh Classic McEliece key (slow to make, about 1 MB), so more phone CPU, battery and data on long sessions. One family is cheaper but, for those renewals, a break of ML-KEM alone would expose them.

  Chosen option(s): "Always both".

  The owner's answer, word for word:

  > Always both

- **Effect:** D-041 (approved on HAG-79).

### E0.6-39 — Is a record about ★ work itself a ★ record that needs consultant review?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (process). From the third review of E0.6 at `1c166fb`, note N6; the first review raised the same point (R3).
- **Question:** The owner's rule ([ADR-0039](adr/0039-adr-acceptance-and-threat-model-rank.md)) makes a record of an owner answer Accepted when written, and says a ★ record also needs consultant review. Many owner-answer records place requirements on ★ tasks such as E0.9 (for example ADR-0040, 0045, 0048, 0057, 0071, 0077). Is such a record a ★ record that also needs consultant review before it is Accepted?
- **Why it was open:** The rule does not say whether "★ record" means a record written by a ★ task or any record about ★ work. The branch reads it literally: owner-answer records are Accepted when written.
- **Blocks:** nothing now; the status of those records.
- **Options:**
  - **A. No.** A record of what the owner said is Accepted when written; the consultants review the design E0.9 produces, not the record of the owner's words. *Pros:* matches the rule as written; the owner's words do not wait. *Cons:* none known beyond today's state.
  - **B. Yes.** Any record that places a requirement on ★ work also needs consultant review. *Pros:* consultants see every constraint on ★ work early. *Cons:* the owner's own answers wait on consultants who are not yet hired (H4).
- **Recommendation:** A. The consultants still sign off the ★ design itself under the merge policy.
- **Answer (2026-12-09, card HAG-70, answered 2026-12-09T21:06:30.264Z):** recorded in [ADR-0079](adr/0079-crypto-library-selection.md), status line. The question as the card asked it:

  > **Does recording one of your answers on high-risk (starred) work need the consultants?** Starred work needs outside crypto consultants. Is the *record* of your answer that sets requirements for such work starred too?

  The options as the card showed them: "No" (detail: "The record just states your answer; the consultants review the design and code that follow from it."; the card's recommended option) and "Yes" (detail: "Every record touching starred work waits for consultant review."). The option chosen: "No". The owner's answer, word for word:

  > No

  It matches this entry's option A. Records of owner answers that place requirements on ★ work are Accepted when written; the consultants review the ★ design and code that follow from them.

### PLAN-1 — Keep, defer or drop compatibility mode?

- **Date:** 2026-12-09
- **Stop condition:** 3, binding decisions (D-003, D-008, D-012). From the plan review the owner asked for on 2026-12-09. Numbered PLAN-1 because it comes from the plan review, not from the threat model.
- **Question:** as the card asked it, below.
- **Blocks:** E5.4, E5.5, milestone M2 ("OIDC compatibility").
- **Options, as the card showed them (card HAG-68):**

  Option 1 (the card recommended it):

  > **Move it out of the first release**
  >
  > Strict mode only for now. Compatibility can return later as an option behind the same SDK interface. D-012 and the plan change; the wording comes to you.

  Option 2:

  > **Drop it for good**
  >
  > No classical-security path, ever. Developers always verify with a Zaru server SDK.

  Option 3:

  > **Keep it in the first release**
  >
  > As planned: two modes, with the token labelled classical security only.

- **Answer (2026-12-09, card HAG-68, answered 2026-12-09T15:12:47.399Z):** recorded in [ADR-0076](adr/0076-no-elliptic-curve-signatures-anywhere.md). The question as the card asked it:

  > **Should compatibility mode stay in the first release?** It lets a backend accept a standard sign-in token (OIDC) with no new code. It is the only part of Zaru that uses an elliptic-curve signature (ES256), it is documented as classical security only, and it is why Zaru sees the per-app pseudonym, the app and the time (D-003, limit 1). You have since banned elliptic curves outright (HAG-15), with this token kept as an exception.
  >
  > Without it there is one sign-in mode, strict, where Zaru is not contacted at all. The cost: a developer must add the Zaru server SDK (Rust or Node) to their backend to verify a sign-in.

  The owner's answer, word for word:

  > No elliptic-curve signatures in Zaru at all. We must be quantum secure.

  The answer is free text and names no option.

  Agent reading (in ADR-0076, not owner words): the ES256 exception of [ADR-0046](adr/0046-rsa-and-elliptic-curves-banned-outright.md) ends for good; the TLS exception is untouched; compatibility mode as D-012 defines it cannot exist without ES256. Whether a different compatibility path may return later is not settled and goes to the owner with the D-012 wording. The binding-doc edits this implies (D-003, D-008, D-012, `architecture.md`, plan E5.4, E5.5 and M2) are in the [second fix report](reviews/e0.6-threat-model/4-fix-report-2.md); `decisions.md` is not edited.

### PLAN-2 — What authorization means in the first release

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (scope). From the plan review the owner asked for on 2026-12-09.
- **Question:** the card asked twice; both questions are below.
- **Blocks:** E0.9 (scope), the plan's M3 and M6 rows.
- **Ask 1 (asked 2026-12-09T15:09:14.307Z), as the card asked it:**

  > **What should "authorization" mean in the first release?** You name three things Zaru serves: authentication, authorization, and data create, read, update, delete. The plan covers sign-in and storage. It has no authorization feature before milestone M6, where "ZK attribute policies" sit: proving a fact about a user, such as a role, without revealing who they are.
  >
  > I read the plan goal, milestones and decisions for this, not every task row.

  The card's options:

  Option 1:

  > **The app decides, keyed on the Zaru user ID**
  >
  > Zaru gives each user a stable ID per app. The developer keeps roles and permissions in their own backend against that ID. The SDK documents the pattern. No new cryptography.

  Option 2:

  > **Zero-knowledge authorization in the first release**
  >
  > A user proves a role or attribute without revealing which user they are. Pulls M6 work forward: a new circuit, issuer keys and more audit scope.

  Option 3 (the card recommended it):

  > **Both, staged**
  >
  > The first option ships in the first release. The protocol spec (E0.9) designs the zero-knowledge form so the API leaves room for it; it is built after the MVP.

- **Answer 1 (card HAG-69, answered 2026-12-09T15:14:13.497Z),** word for word:

  > Tell me what 'release' means in all of this context. I'm imagining that this entire roadmap implementation plan is 1 release, the MVP. After that, we make fine-tuned adjustments because this entire thing must be built for anything to work.

- **Ask 2 (asked 2026-12-09T15:14:30.375Z), as the card asked it:**

  > **Where should the MVP line sit, and where does authorization fall?** By "first release" I meant the MVP, which the plan puts at milestone M3. The plan has seven milestones:
  >
  > - **M0 to M3** build what must exist for anything to work: sign-in, the vault, pairing, recovery, the SDK, audits. M3 is the MVP.
  > - **M4** is the public launch: independent relay and witnesses, second cloud, signed web bundles.
  > - **M5 and M6** add to a working product: more SDKs, sharing, guardians, ORAM (a stronger way to hide data access), zero-knowledge attribute policies.
  >
  > So not all of it must be built for it to work; M5 and M6 are additions. Making all seven the MVP means outside developers test nothing until every addition is done.

  The card's options:

  Option 1 (the card recommended it):

  > **MVP stays at M3; authorization staged**
  >
  > In the MVP the app decides permissions, keyed on the Zaru user ID. The protocol spec (E0.9) designs zero-knowledge authorization now so the API leaves room; it is built after M3.

  Option 2:

  > **MVP stays at M3; zero-knowledge authorization pulled into it**
  >
  > A user proves a role or attribute without revealing who they are, in the MVP. Adds a circuit, issuer keys and audit scope to M3.

  Option 3:

  > **The whole plan, M0 to M6, is the MVP**
  >
  > One release with everything. Nothing reaches outside developers until sharing, guardians, ORAM and the extra SDKs are done.

- **Answer 2 (card HAG-69, answered 2026-12-09T15:16:26.040Z),** word for word:

  > zero knowledge is important to be to get correct earlier

  Both answers are free text and name no option. Recorded in [ADR-0077](adr/0077-zero-knowledge-authorization-early.md). Agent reading (in the ADR, not owner words): zero-knowledge authorization is designed in E0.9 and built inside the MVP (M3). The plan edit is in the [second fix report](reviews/e0.6-threat-model/4-fix-report-2.md).

- **Follow-up answers (recorded by docs sync 1):**

- **M3 confirmation** (card HAG-70, asked 2026-12-09T18:58:07.918Z, answered 2026-12-09T21:05:56.913Z). The question as the card asked it:

  > **Confirm: zero-knowledge authorization is built inside the MVP (M3).** From your answer "zero-knowledge is important to me as an earlier step to get correct" I read: design it in E0.9, build it in M3 beside the sign-in proof, not at M6. The plan review will report the added size before the plan changes.

  The card's question paraphrases the owner: the owner's words on HAG-69 were "zero knowledge is important to be to get correct earlier" (ADR-0077).

  Chosen option(s): "Yes, M3".

  The owner's answer, word for word:

  > Yes, M3

- **Effect:** D-043 (approved on HAG-79); plan rows E2.7, E5.8, E8.12 no longer say pending.

### E1.1-1 — Accept these libraries?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (new dependencies, CLAUDE.md "Always ask"). From task E1.1, [ADR-0079](adr/0079-crypto-library-selection.md).
- **Question:** Beyond the picks: the signature library brings its own older SHA-3 code; 7 libraries come in two versions; about 46 end up in the app (corrected after the answer: 47 with `getrandom`, version audit; the card did not show this figure). Both key-exchange pins still wait on the consultant (H4-2); no key-exchange code before then.
- **Blocks:** E1.2, E1.3 and E1.4 adding any library; ADR-0079 becoming Accepted.
- **Options:**
  - A. Accept the table with those facts written in.
  - B. RustCrypto runners-up for ML-KEM and SLH-DSA. For: one SHA-3 copy. Against: fewer SHAKE-256s vectors, no HashSLH-DSA, 8 other libraries, recent ML-KEM timing fixes.
  - C. Ask for changes.
- **Recommendation:** A, most first-hand evidence. The ML-KEM pick was also released today.
- **Card:** hive card HAG-74, "Zaru E1.1-1..10: approve the library choices (ADR-0079)", asked 2026-12-09T21:09:37.640Z. The question as the card asked it, word for word:

  > **Approve the 10 recommended library choices for the crypto core (ADR-0079)?** None is decided yet; E1.2 code waits on these plus the McEliece pick (H4-2).
  >
  > 1. Accept the library table
  > 2. No outside audit exists: add them to the H5 audit scope
  > 3. libcrux ARM fast path off on phones, with a build check
  > 4. McEliece: `libmceliece`, variant 6688128, after H4-2
  > 5. Work around a memory-wipe gap in argon2 and draft an upstream report
  > 6. Minimum Rust: aes 0.9.4 / Rust 1.89
  > 7. Allowed licences: Apache-2.0, MIT, Unicode-3.0 only
  > 8. Allow 7 named duplicate dependency pairs
  > 9. Wait 14 days before adopting a new release
  > 10. Android release builds: 64-bit ARM only

  The options as the card showed them: "Approve all 10" (recommended); "Approve, with changes" (detail "Say which numbers to change"); "Explain first" (detail "I will explain the ones you name").
- **Answer (2026-12-09, card HAG-74, answered 2026-12-09T21:11:47.529Z):** recorded in [ADR-0079](adr/0079-crypto-library-selection.md). The option chosen, as the card showed it: "Approve all 10". The owner's answer, word for word:

  > Approve all 10
  >
  > Note: I want to ensure that we are using the latest versions of each package and to ensure that each one is reliable and has no known vulnerabilities. Verify all 10 are valid and necessary.

  This entry was item 1 on the card: "Accept the library table". It matches this entry's recommended option: A.
- **Applied:** ADR-0079 selection table, unchanged picks. Pins per the version audit under the owner's note: `libcrux-ml-kem 0.0.13` pinned at E1.2 only on or after 2026-12-23 (and only after H4-2); `getrandom 0.4.3`; lock targets `ctutils 0.4.8`, `hybrid-array 0.4.15`, `rand 0.10.4`, `block-buffer 0.12.2` (named one-off owner exception, E1.1-11); 53 crates in the shipped graph, not 51.

### E1.1-2 — No proposed library has had an outside security audit: what do we do?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (security trade-off); option B also 6 (money). From task E1.1, [ADR-0079](adr/0079-crypto-library-selection.md).
- **Question:** None of the proposed libraries has had a third-party security audit of the pinned version. How should that risk be handled?
- **Blocks:** ADR-0079 becoming Accepted; the H5 audit scope.
- **Options:**
  - A. Add the pinned libraries to the external audit scope (H5, E10.2).
  - B. Pay for a separate audit before M3 (stop condition 6, money).
  - C. Accept the risk with our own timing tests and test vectors only.
- **Recommendation:** A, plus our own timing tests on phones.
- **Answer (2026-12-09, card HAG-74, answered 2026-12-09T21:11:47.529Z):** recorded in [ADR-0079](adr/0079-crypto-library-selection.md). The option chosen, as the card showed it: "Approve all 10". The owner's answer, word for word:

  > Approve all 10
  >
  > Note: I want to ensure that we are using the latest versions of each package and to ensure that each one is reliable and has no known vulnerabilities. Verify all 10 are valid and necessary.

  This entry was item 2 on the card: "No outside audit exists: add them to the H5 audit scope". It matches this entry's recommended option: A.
- **Applied:** ADR-0079: the pinned libraries go into the H5 / E10.2 audit scope.

### E1.1-3 — Turn off libcrux's ARM fast path on phones?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (security trade-off). From task E1.1, [ADR-0079](adr/0079-crypto-library-selection.md).
- **Question:** The ARM (NEON) code has no proofs. The portable code is more proven, but not fully: key parts (`ind_cpa`, sampling, matrix) are unproven. The switch is a build setting that app build tools can drop without warning.
- **Blocks:** E1.2 (`zaru::kem`), which also waits on H4-2.
- **Options:**
  - A. Use the portable code on iOS and Android, and have CI fail the build if the fast code slipped back in. Costs speed; benchmark 3 measures it.
  - B. Accept the fast code.
- **Recommendation:** A. Speed never overrides security (D-026).
- **Answer (2026-12-09, card HAG-74, answered 2026-12-09T21:11:47.529Z):** recorded in [ADR-0079](adr/0079-crypto-library-selection.md). The option chosen, as the card showed it: "Approve all 10". The owner's answer, word for word:

  > Approve all 10
  >
  > Note: I want to ensure that we are using the latest versions of each package and to ensure that each one is reliable and has no known vulnerabilities. Verify all 10 are valid and necessary.

  This entry was item 3 on the card: "libcrux ARM fast path off on phones, with a build check". It matches this entry's recommended option: A.
- **Applied:** ADR-0079 "Rules for every pinned crate": the NEON gate, and the release build also refuses `--cfg libcrux_disable_zeroization` (new in `libcrux-secrets 0.0.9`).

### E1.1-4 — Which Classic McEliece library, after the consultant's H4-2 answer?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (choice of library); asked only after the H4-2 answer. From task E1.1, [ADR-0079](adr/0079-crypto-library-selection.md).
- **Question:** Either way the build must fail if the parameter set is not 6688128; today one missing line quietly builds a weaker set.
- **Blocks:** The McEliece half of E1.2 and the hybrid KEM.
- **Options:**
  - A. `classic-mceliece-rust`: pure Rust, easy builds, but no timing tests and no release since Feb 2025.
  - B. libmceliece: the designers' C code with timing tests and partial proofs, but we must cross-build it ourselves.
- **Recommendation:** B, set 6688128. Timing evidence matters more than build ease. Final pick goes with the consultant.
- **Answer (2026-12-09, card HAG-74, answered 2026-12-09T21:11:47.529Z):** recorded in [ADR-0079](adr/0079-crypto-library-selection.md). The option chosen, as the card showed it: "Approve all 10". The owner's answer, word for word:

  > Approve all 10
  >
  > Note: I want to ensure that we are using the latest versions of each package and to ensure that each one is reliable and has no known vulnerabilities. Verify all 10 are valid and necessary.

  This entry was item 4 on the card: "McEliece: `libmceliece`, variant 6688128, after H4-2". It matches this entry's recommended option: B (set 6688128; final pick with the consultant after H4-2).
- **Applied:** ADR-0079: libmceliece, set 6688128; still waits on H4-2 and the consultant.

### E1.1-5 — argon2 does not wipe its working memory.

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification; option A also 5 (outside contact: the owner files any report, H11). From task E1.1, [ADR-0079](adr/0079-crypto-library-selection.md).
- **Question:** Our wrapper can hand it a buffer we own and wipe ourselves.
- **Blocks:** The Argon2id wrapper in E1.4.
- **Options:**
  - A. Accept this workaround, and have an agent draft a bug report for you to file upstream (outside contact, H11).
  - B. Accept the workaround, no report.
  - C. Look for another library (none found today that fits every target).
- **Recommendation:** A. The fix is in our code either way; the report helps upstream at no risk.
- **Answer (2026-12-09, card HAG-74, answered 2026-12-09T21:11:47.529Z):** recorded in [ADR-0079](adr/0079-crypto-library-selection.md). The option chosen, as the card showed it: "Approve all 10". The owner's answer, word for word:

  > Approve all 10
  >
  > Note: I want to ensure that we are using the latest versions of each package and to ensure that each one is reliable and has no known vulnerabilities. Verify all 10 are valid and necessary.

  This entry was item 5 on the card: "Work around a memory-wipe gap in argon2 and draft an upstream report". It matches this entry's recommended option: A.
- **Applied:** ADR-0079: the wrapper-owned, zeroised buffer and its test stay. No report is drafted: a third party already filed the same bug upstream (RustCrypto/password-hashes #957, 2026-11-25), so per the owner's "Verify all 10 are valid and necessary." it is tracked instead (agent reading, ADR-0079 "How it is applied"). Commenting on #957 is outside contact and stays the owner's call (H11).

### E1.1-6 — Minimum Rust version.

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (choice of dependency version). From task E1.1, [ADR-0079](adr/0079-crypto-library-selection.md).
- **Question:** CI uses Rust 1.95.0 (approved for E0.2). This sets only the oldest version the code declares.
- **Blocks:** The `rust-version` floor and the `aes` pin in E1.4.
- **Options:**
  - A. Pin `aes 0.9.4`; floor 1.89. Newest release, smaller key schedule.
  - B. Pin `aes 0.9.2`; floor 1.88 (set by libcrux). Same security fixes, older release.
- **Recommendation:** A. No security difference; newest release; CI is far above both.
- **Answer (2026-12-09, card HAG-74, answered 2026-12-09T21:11:47.529Z):** recorded in [ADR-0079](adr/0079-crypto-library-selection.md). The option chosen, as the card showed it: "Approve all 10". The owner's answer, word for word:

  > Approve all 10
  >
  > Note: I want to ensure that we are using the latest versions of each package and to ensure that each one is reliable and has no known vulnerabilities. Verify all 10 are valid and necessary.

  This entry was item 6 on the card: "Minimum Rust: aes 0.9.4 / Rust 1.89". It matches this entry's recommended option: A.
- **Applied:** ADR-0079 "Rust version": `aes 0.9.4`, floor 1.89.

### E1.1-7 — Which licences may dependencies use?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (dependency policy). From task E1.1, [ADR-0079](adr/0079-crypto-library-selection.md).
- **Question:** CI allows only Apache-2.0 today; you said this is settled with E1.1. The chosen set needs Apache-2.0, MIT and Unicode-3.0 (a build-time Unicode table library; wording corrected after the answer, check 3 N2, the card did not show this phrase).
- **Blocks:** The first library in E1.2 to E1.4; the licence list in E0.2's `core/deny.toml`.
- **Options:**
  - A. Allow exactly those three; add others only when a new library needs one.
  - B. Allow a wider permissive list now: also ISC, BSD-2/3-Clause, CC0-1.0, 0BSD, MIT-0, Unlicense.
- **Recommendation:** A. Fails closed, and each widening gets a look. All are fine with Apache-2.0 and AGPL-3.0.
- **Answer (2026-12-09, card HAG-74, answered 2026-12-09T21:11:47.529Z):** recorded in [ADR-0079](adr/0079-crypto-library-selection.md). The option chosen, as the card showed it: "Approve all 10". The owner's answer, word for word:

  > Approve all 10
  >
  > Note: I want to ensure that we are using the latest versions of each package and to ensure that each one is reliable and has no known vulnerabilities. Verify all 10 are valid and necessary.

  This entry was item 7 on the card: "Allowed licences: Apache-2.0, MIT, Unicode-3.0 only". It matches this entry's recommended option: A.
- **Applied:** ADR-0079 "Licences in the graph": exactly Apache-2.0, MIT and Unicode-3.0. When E0.2's `deny.toml` is updated, check how cargo-deny reads `version_check`'s legacy string `MIT/Apache-2.0`, or add a clarification.

### E1.1-8 — Allow 7 libraries in two versions?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (exception to the E0.2 dependency policy). From task E1.1, [ADR-0079](adr/0079-crypto-library-selection.md).
- **Question:** E0.2's CI rule bans duplicate versions. The set has 7 pairs (`keccak`, `digest`, `rand`, `rand_core`, `crypto-common`, `block-buffer`, `cpufeatures`), mostly because `fips205` uses older RustCrypto parts.
- **Blocks:** The first library in E1.2 to E1.4; the duplicate rule in E0.2's `core/deny.toml`.
- **Options:**
  - A. Allow these 7 by name, each with a written reason; any new duplicate still fails.
  - B. Change the picks to avoid them (for example `slh-dsa`; see E1.1-1 B).
  - C. Turn the rule into a warning.
- **Recommendation:** A. Keeps the rule strict and the best-evidenced picks.
- **Answer (2026-12-09, card HAG-74, answered 2026-12-09T21:11:47.529Z):** recorded in [ADR-0079](adr/0079-crypto-library-selection.md). The option chosen, as the card showed it: "Approve all 10". The owner's answer, word for word:

  > Approve all 10
  >
  > Note: I want to ensure that we are using the latest versions of each package and to ensure that each one is reliable and has no known vulnerabilities. Verify all 10 are valid and necessary.

  This entry was item 8 on the card: "Allow 7 named duplicate dependency pairs". It matches this entry's recommended option: A.
- **Applied:** ADR-0079 "Duplicate crates": the 7 pairs allowed by name in E0.2's `deny.toml`, each with a reason.

### E1.1-9 — Wait before using a brand-new release?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (security trade-off in the dependency policy). From task E1.1, [ADR-0079](adr/0079-crypto-library-selection.md).
- **Question:** The proposed libcrux versions came out today.
- **Blocks:** Pinning `libcrux-ml-kem 0.0.13` and every later bump.
- **Options:**
  - A. A version must be public for N days before we pin it (you pick N, for example 14), unless it fixes a security bug.
  - B. No wait; review each release as it comes.
- **Recommendation:** A, N = 14. A short wait lets others find a broken or hijacked release first; security fixes still go in fast.
- **Answer (2026-12-09, card HAG-74, answered 2026-12-09T21:11:47.529Z):** recorded in [ADR-0079](adr/0079-crypto-library-selection.md). The option chosen, as the card showed it: "Approve all 10". The owner's answer, word for word:

  > Approve all 10
  >
  > Note: I want to ensure that we are using the latest versions of each package and to ensure that each one is reliable and has no known vulnerabilities. Verify all 10 are valid and necessary.

  This entry was item 9 on the card: "Wait 14 days before adopting a new release". It matches this entry's recommended option: A, with N = 14.
- **Applied:** ADR-0079 "Rules for every pinned crate": the 14-day rule covers every `Cargo.lock` entry, lock-only ones too (agent reading). The owner then confirmed how the rule is enforced (E1.1-11, card HAG-74, 2026-12-09T21:50:54.868Z): "latest" is the newest release at least 14 days old; only an independently reviewed advisory (RustSec or GitHub's reviewed database) lets a release skip the wait, and a maintainer-only advisory does not; `block-buffer 0.12.2` is a named one-off owner exception; a build check blocks too-young releases, timed by GitHub's own clock (CI run or merge time, not the commit date). GitHub repository advisories are still scanned in CI, where they can only block a version.

### E1.1-10 — Which Android chip types ship?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (scope of shipped targets). From task E1.1, [ADR-0079](adr/0079-crypto-library-selection.md).
- **Question:** Flutter builds 64-bit ARM, 32-bit ARM and x86_64 (emulators) by default. Our timing evidence covers 64-bit ARM and x86_64 only; 32-bit ARM uses a fallback that had a timing bug this year.
- **Blocks:** The Android build configuration and the reach of the CT harness.
- **Options:**
  - A. 64-bit ARM only.
  - B. 64-bit ARM and x86_64.
  - C. All three; add 32-bit ARM timing tests.
- **Recommendation:** A for release builds; x86_64 only in debug builds for emulators. Fewer targets to prove.
- **Answer (2026-12-09, card HAG-74, answered 2026-12-09T21:11:47.529Z):** recorded in [ADR-0079](adr/0079-crypto-library-selection.md). The option chosen, as the card showed it: "Approve all 10". The owner's answer, word for word:

  > Approve all 10
  >
  > Note: I want to ensure that we are using the latest versions of each package and to ensure that each one is reliable and has no known vulnerabilities. Verify all 10 are valid and necessary.

  This entry was item 10 on the card: "Android release builds: 64-bit ARM only". It matches this entry's recommended option: A for release builds; x86_64 only in debug builds for emulators (the recommendation).
- **Applied:** ADR-0079: release builds ship `arm64-v8a` only; x86_64 in debug builds for emulators.

### E1.1-11 — Confirm how "latest, no known vulnerabilities" is enforced

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (a security trade-off in the dependency policy). From the red team of the ADR-0079 record ([2-redteam-record.md](reviews/e1.1-library-adr/2-redteam-record.md), B1, S2, S3) and its second review ([2-review-record.md](reviews/e1.1-library-adr/2-review-record.md), S2, S3).
- **Question:** as the card asked it, below.
- **Why it was open:** The record read the owner's "latest versions" through the 14-day rule, and counted a GitHub repository advisory, which the crate's own maintainer publishes, as enough to skip the wait. The red team showed that the second reading widens the exception a hijacked maintainer account could use.
- **Blocks:** E1.1-9 as a binding rule; the `block-buffer 0.12.2` lock target; the E0.2 age check.
- **Options, as the card showed them (card HAG-74, second question, asked 2026-12-09T21:42:48.776Z):**
  - "Yes; allow block-buffer 0.12.2 as a one-off" (detail: "Small hashing helper; the fix is real per its changelog"). The card recommended it.
  - "Yes; block-buffer waits 14 days too" (detail: "Use 0.12.1 (has the flaw) until then; no code ships before E1.2 anyway").
  - "Always the newest, no wait" (detail: "Drops the 14-day rule").
- **Answer (2026-12-09, card HAG-74, answered 2026-12-09T21:50:54.868Z):** recorded in [ADR-0079](adr/0079-crypto-library-selection.md), "Owner answer". The question as the card asked it, word for word:

  > **Confirm how "latest, no known vulnerabilities" is enforced** (revised after the red team).
  >
  > 1. "Latest" = newest release at least 14 days old (rule E1.1-9).
  > 2. A release may skip the 14 days only to fix a flaw confirmed by an independent reviewer (RustSec or GitHub`s reviewed list). A flaw posted only by the library`s own maintainer does not count: a hijacked maintainer account could post one to rush out a bad release.
  > 3. `block-buffer` 0.12.2 fixes a maintainer-only flaw, so it needs your one-off yes, or it waits 14 days.
  > 4. A build check blocks too-young releases, timed by GitHub`s own clock.

  The option chosen, as the card showed it, and the owner's answer, word for word:

  > Yes; allow block-buffer 0.12.2 as a one-off

- **Applied:** ADR-0079 "Rules for every pinned crate" (Release age, E1.1-9), "Transitive lock targets", the Advisories table and "How it is applied": "latest" = newest release at least 14 days old; the wait is skipped only for a flaw in RustSec or GitHub's reviewed advisory database, never for a maintainer-only advisory; `block-buffer 0.12.2` is a named one-off owner exception, not a precedent; E0.2 adds a build check that blocks too-young lock entries, timed by GitHub's own clock (CI run or merge time), not the commit date.

### E0.1-14 · Approve the exact light-review (safe) list

- **Date:** 2026-12-09 (from applying E0.1-12, hive card HAG-59)
- **Stop condition:** 1 (clarification: security property). Your answer to E0.1-12 named the kinds of path that stay light review; it did not name the paths.
- **Card:** hive card HAG-71, "Zaru E0.1-14: approve the light-review list", asked 2026-12-09T19:28:34.235Z. The questions and options below are copied from the card word for word.
- **Question (a), as the card asked it:**

  > **Approve the light-review list.** With "protected by default", every change gets a second review and red team unless *every* file it touches is on this list:
  >
  > 1. Research notes: `docs/research/*.md`
  > 2. The regression test app`s own Dart code: `apps/regression/lib`, `test`, `integration_test`
  > 3. READMEs, by exact path (9 files): the root `README.md` and those in `apps/regression`, `circuits`, `core`, `infra`, `redteam`, `sdk/flutter`, `sdk/server`, `services`. Note: READMEs inside code folders can steer agents working there, so a light-reviewed README edit could mislead later work.
  >
  > Always protected, even inside those folders: symlinks, executables, odd file names, test-runner config files (the red team showed one can switch off every test) and anything that runs at build time.

  Before the owner answered, the card added this paragraph, word for word:

  > **Update after two attack checks:** the regression app`s Dart code is hard to keep safe on light review. Twice a checker made every test pass falsely by editing only light-review Dart files that protected test or build files pull in. Each fix adds more matching rules. I now recommend trimming the app code off the list, which leaves research notes and READMEs.

- **Options for (a), as the card showed them when answered** (the card first recommended option 1; after the update it recommended option 3):

  Option 1:

  > **Approve as is**
  >
  > Exactly the list above.

  Option 2:

  > **Also READMEs at any depth**
  >
  > Any README.md in any folder is light review.

  Option 3 (the card recommended it when answered):

  > **Trim it**
  >
  > Remove the regression app code (and/or research notes); say which in your answer. Recommended: remove the regression app code.

  Before the update, option 3's detail read: "Remove research notes and/or regression tests from the list; say which in your answer."

- **Question (b), as the card asked it:**

  > **Who is the default code owner for everything not owned by you?** CODEOWNERS (GitHub`s list of who must approve changes to which files) gets a first line for every path. Your files (licences, owner queue, ADRs) stay yours. Architecture, product, threat-model, owner and review docs would fall to the default.

- **Options for (b), as the card showed them:**

  Option 1 (the card recommended it):

  > **The Engineering team**
  >
  > `@zaru-knowledge/engineering` approves by default.

  Option 2:

  > **Me (tnghieu) by default**
  >
  > You approve every change not owned by the team.

  Option 3:

  > **Team by default, and every CLAUDE.md at any depth is mine**
  >
  > Today only the root CLAUDE.md is yours; agent instruction files in sub-folders would also need your approval.

- **The safe list as proposed, before the answer** (branch `e0.1-protect-by-default`, `.github/protected-paths`):
  1. Research notes: `/docs/research/*.md` (one folder level only).
  2. The regression app's own source: `/apps/regression/lib/**/*.dart`, `/apps/regression/test/**/*.dart`, `/apps/regression/integration_test/**/*.dart` (Dart files only).
  3. READMEs, one by one: `/README.md`, `/apps/regression/README.md`, `/circuits/README.md`, `/core/README.md`, `/infra/README.md`, `/redteam/README.md`, `/sdk/flutter/README.md`, `/sdk/server/README.md`, `/services/README.md`. Five of them sit at the top of code folders (`core`, `circuits`, `sdk/flutter`, `sdk/server`, `services`) and can steer agents working there.
- **Matching rules that come with it** (rules M1 to M8; a path that fails any one is protected): the whole path must match, and a pattern never makes a directory's contents safe; matched without regard to case; regular non-executable files only, so any symlink, executable or submodule is protected; a file that a symlink points at is protected, and a symlink that cannot be resolved inside the repo protects the whole change; any path with a non-ASCII or control byte is protected; renames are listed as delete plus add; `flutter_test_config.dart`, anything in a `hook`, `tool`, `bin` or `test_driver` folder, `build.yaml` and any Dart file it names, and anything inside a nested package (a folder with its own `pubspec.yaml`) are protected wherever they sit. After the trim, rule M8 (the last of these: test-runner config, build-time code, nested packages) is removed, because it guarded only the regression app's Dart code; M1 to M7 stay.
- **Left protected on purpose:** every binding and record doc (`CLAUDE.md` at any depth, `docs/decisions.md`, `docs/implementation-plan.md`, `docs/architecture.md`, `docs/product.md`, `docs/threat-model.md`, `docs/adr/`, `docs/owner-queue.md`, `docs/owner/`, `docs/reviews/`, `docs/spec/`, `docs/archive/`), all of `.github/`, every build, toolchain and package-manager config, manifest, lock file and licence file, `tools/` (hooks and scripts), agent and editor config, the regression app's platform folders, manifests and build files, a regression-app backend (no layout yet), the READMEs inside `docs/adr/` and `docs/reviews/`, and any README added later until it is listed.
- **Blocked:** merging branch `e0.1-protect-by-default`, and so the end of E0.1. E0.2 builds the check from this list.
- **Recommendation:** (a) option 1, "Approve as is": it follows your E0.1-12 words, keeps new files protected and closes the class of gaps. (b) option 1, "The Engineering team": it follows E0.1-1, and the heavy review covers those docs anyway. The card recommended the same. After two attack checks, the card's recommendation for (a) changed to option 3, "Trim it", removing the regression app code.
- **Answer (2026-12-09, owner's words):**
  - (a) "Trim it". The chosen option as the card showed it: label "Trim it", detail "Remove the regression app code (and/or research notes); say which in your answer. Recommended: remove the regression app code." The answer does not say which.
  - (b) "The Engineering team". The chosen option as the card showed it: label "The Engineering team", detail "`@zaru-knowledge/engineering` approves by default."
- **Agent reading (god):** the owner picked the recommended trim; research notes stay; the owner may say otherwise.
- **Applied:** on branch `e0.1-protect-by-default`. (a) `.github/protected-paths`: the regression app's three Dart patterns are off the safe list, which is now `/docs/research/*.md` and the nine READMEs by exact path; the old rule M8 (regression-app Dart edge cases) and its checker tests are removed, M1 to M7 stay, and a new M8 protects agent instruction files by name prefix (file names starting with `claude`, `agents`, `agent.`, `gemini`, `copilot`, `cursor`, `windsurf`, `cline`, `codex`, `qwen`, `crush`, `grok` or `warp`, and anything under a `.claude`, `.cursor`, `.github`, `.codex`, `.gemini`, `.windsurf` or `.vscode` folder), at any depth, whatever list the path falls in; and a new M9 makes a research note safe only if its file name, exactly as committed (case-sensitive), matches `^[a-z0-9]+(-[a-z0-9]+)+\.md$` (lowercase letters, digits and hyphens, at least one hyphen), so single-word names such as `QWEN.md` or `qwen.md` stay protected. `CLAUDE.md`'s light-review bullet names the remaining list. (b) `.github/CODEOWNERS` already gives every path to `@zaru-knowledge/engineering` on its first line; that line is unchanged, and only its comment now records this answer. Fix report: [reviews/e0.1-protect-by-default/5-fix-report.md](reviews/e0.1-protect-by-default/5-fix-report.md).

### E0.1-12 · Protected by default, or keep adding to the list?

- **Date:** 2026-12-09 (hive card HAG-59, raised by red team 2)
- **Stop condition:** 1 (clarification: security property)
- **Question (as the card shows it):** Should the merge policy flip to "everything is protected unless listed as light-review"? Three review rounds have each found more files outside the protected list that can run code or change the rules. The latest round found these, none protected today:
  - **Agent and editor config:** `.claude/`, any `CLAUDE.md` in a subfolder, `AGENTS.md`, `.mcp.json`, `.vscode/`, `.devcontainer/`, `.envrc`. A nested `CLAUDE.md` can tell agents working in that folder to skip the rules.
  - **Scripts CI will run:** `tools/`, which holds the commit check.
  - **Licence files under other names:** `LICENCE`, `NOTICE`, `COPYING`, `REUSE.toml`.
  - **More build files:** the Gradle wrapper, `.gitmodules`, `Makefile`, `Dockerfile`, Dart `build.yaml`.
  - **Docs and services:** `docs/architecture.md`, `services/common`, `services/log`.

  A list of dangerous files will keep having gaps. The alternative is to protect everything and list only what is safe. Either way, agents make the matching edit to `CLAUDE.md` under second review and red team, as its own merge policy requires for a protected path; say so if you want to make that edit yourself.
- **Blocks:** the remaining protected-path gaps of the E0.1 reviews (second review S3; red team 2 S1, S2, the S4 list, N2, N6). E0.1 is not done until this is applied in its own change.
- **Options (as the card shows them):**
  - A. "Flip: protected by default": "Every change gets the second review and red team, except a short light-review list: docs prose that is not a binding or record doc, the regression app own source, and READMEs. Closes the whole class of gaps. More review work per change."
  - B. "Keep the list; add all five groups": "Closes every gap found so far. The next round may find more."
  - C. "Keep the list; add only what runs code or steers agents": "Agent and editor config, CI scripts, build files and licence names. Leaves `docs/architecture.md` and the other services under light review."
  - D. "Leave the list as it is": "No more review load. The gaps found stay open until CI (E0.2) or a later round."
- **Recommendation:** A (the card's recommended option). Each round has found a new class of file; only a default closes the class.
- **Answer (2026-12-09, owner's words):** "Flip: protected by default". The chosen option as the card showed it: label "Flip: protected by default", detail "Every change gets the second review and red team, except a short light-review list: docs prose that is not a binding or record doc, the regression app own source, and READMEs. Closes the whole class of gaps. More review work per change."
- **Agent reading:** this is option A above. Not applied on branch `e0.1-monorepo`: the flip is applied in its own follow-up change after this branch merges. That sequencing was decided by god (the hive orchestrator), not by the owner: this branch only makes `main` stricter than it is today, and the flip has to define the exact light-review list, a protected edit to `CLAUDE.md` that needs its own red team. Until that change merges, `.github/protected-paths` is unchanged and the gaps listed above stay open.
- **Applied:** on branch `e0.1-protect-by-default` (from `main` at `6592658`): `.github/protected-paths` now holds the light-review (safe) list and every other path is protected; `CLAUDE.md`'s Merge policy bullets say so; `.github/CODEOWNERS` has a default owner line (the Engineering team, E0.1-14 (b)). The safe list follows E0.1-14 (a), "Trim it": research notes and nine READMEs; the regression app's Dart code is off it. Change note: [reviews/e0.1-protect-by-default/1-change.md](reviews/e0.1-protect-by-default/1-change.md).

### E0.1-13 · `CLAUDE.md`'s non-protected bullet now overlaps the protected list

- **Date:** 2026-12-09
- **Stop condition:** 10 (conflict: the docs contradict each other)
- **Question:** `CLAUDE.md`'s Merge policy now lists the protected paths your answers E0.1-5, E0.1-8, E0.1-9 and E0.1-10 added, and names `.github/protected-paths` as the full list. The bullet above it still reads "**Non-protected paths** (UI, docs, examples, tooling, infra modules): auto-merge when ...". Read alone, "docs" covers `docs/implementation-plan.md`, `docs/owner-queue.md` and `docs/adr/`; "tooling" covers `.cargo/`, `rust-toolchain*`, package-manager config and manifests; "infra modules" and "UI" cover any `LICENSE*`, `.gitignore` or manifest inside `infra/` or `apps/regression/`. All of those are now protected. The agents that fixed E0.1 were told not to reword that line. How should it read?
- **Blocks:** nothing in E0.1's files; the protected bullet names the full list. Until answered, an agent that reads only the first bullet can treat a protected path as light review.
- **Options:**
  - A. Reword the bullet to "**Non-protected paths** (any path not in `.github/protected-paths`, for example UI, docs prose, examples, infra modules)". Agents make the edit under second review and red team. Pro: one rule, no overlap. Con: another protected edit to `CLAUDE.md`.
  - B. Add one sentence: "A path in the protected list is protected even if it fits a non-protected example." Pro: smallest change. Con: two bullets that still read as overlapping.
  - C. Answer it together with E0.1-12: if you flip to protected by default, both bullets are rewritten anyway. Pro: one edit. Con: the overlap stays until E0.1-12 is applied.
  - D. You make the edit yourself. Pro: your wording. Con: waits for you.
- **Recommendation:** C if you choose E0.1-12's flip, otherwise A. The flip rewrites this bullet anyway; without it, A removes the overlap in one line.
- **Answer (2026-12-09, owner's words):** "Add one sentence now". The chosen option as the card showed it: label "Add one sentence now", detail (in a code span, because it holds its own quotation marks) `"A protected path always gets the heavy review, whatever this line says." It goes into the next change on the branch.`
- **Agent reading:** this is option B above, with the card's wording of the sentence, not the wording option B shows here. Done in `CLAUDE.md`: the sentence "A protected path always gets the heavy review, whatever this line says." is added at the end of the **Non-protected paths** bullet of the Merge policy; nothing else in that file changed. E0.1-12 has since been answered ("Flip: protected by default") and is not applied on this branch; its own follow-up change may rewrite both bullets.

### E0.1-11 · Who owns the licence files and the planning records in CODEOWNERS?

- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification: security property)
- **Question:** `.github/protected-paths` protects `LICENSE*` (every licence file, at any depth), `docs/implementation-plan.md`, `docs/owner-queue.md` and `docs/adr/` (owner answer E0.1-8). Your answers to E0.1-1 and E0.1-6 give you the binding docs, `CODEOWNERS` and `.github/protected-paths`, and the Engineering team the code paths, `docs/spec/` and the rest of `.github/`. These four are neither code, spec nor CI: the licence files carry the terms set by D-022 and E0.1-3/E0.1-4; the plan holds every task's acceptance criteria; the owner queue and the ADRs record your answers. Who should `.github/CODEOWNERS` name for each?
- **Blocks:** owner lines for those four patterns in `.github/CODEOWNERS`. Until answered they have no owner line, so GitHub requests no code-owner review for them; they are still protected paths and get the heavy review.
- **Options:**
  - A. You own all four. Pro: licence terms and the record of your answers change only with your review. Con: you review every plan edit, and the owner queue changes with nearly every task.
  - B. The team owns all four. Pro: no review load for you. Con: a team member could change licence terms, or misrecord one of your answers, without you.
  - C. You own `LICENSE*`, `docs/owner-queue.md` and `docs/adr/`; the team owns `docs/implementation-plan.md`. Pro: licence terms and the record of your answers stay yours; routine plan upkeep is not held up. Con: a task's acceptance criteria can change without you (with the heavy review).
- **Recommendation:** C. Licence terms and recorded owner answers are your decisions, like the binding docs; the plan changes often and the heavy review already covers it.
- **Answer (2026-12-09, owner's words):** "You own licences, queue and records; the team owns the plan". The chosen option as the card showed it: label "You own licences, queue and records; the team owns the plan", detail "Changes to what you decided or licensed need your review. Day-to-day plan edits go to the team."
- **Agent reading:** this is option C above. Done in `.github/CODEOWNERS`: owner lines `LICENSE*`, `/docs/owner-queue.md` and `/docs/adr` with the other owner lines at the end (last match wins, so `core/LICENSE` resolves to the owner, not the team's `/core` line); a team line `/docs/implementation-plan.md`.

### E0.1-10 · Protect Yarn 1's `.yarnrc` and Bun's `bunfig.toml` too?

- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification: security property)
- **Question:** The answer to E0.1-9 protects `.npmrc`, `.yarnrc.yml` and `gradle.properties` at any depth. Two more package-manager config files can also point downloads at another registry and are not protected: `.yarnrc` (Yarn 1, the classic version) and `bunfig.toml` (Bun; `bun.lock` and `bun.lockb` are already protected). E0.1-9's option A in this file said `.yarnrc*`, which would cover `.yarnrc`; the question the owner answered named `.yarnrc.yml` only. Should either be added at any depth?
- **Blocks:** nothing now; no Node code exists yet. Decides whether a registry swap through these two files gets the heavy review.
- **Options:**
  - A. Add both (`.yarnrc`, `bunfig.toml`) at any depth. Pro: covers every registry config file for the package managers already in the list. Con: two more patterns; these files change rarely.
  - B. Add `.yarnrc` only. Pro: matches the `.yarnrc*` wording of E0.1-9 option A. Con: Bun's registry setting stays under the light review.
  - C. Add neither. Pro: no change. Con: a registry swap through either file gets only the light review.
- **Recommendation:** A. Same reasoning as E0.1-9: the manifest list already names Yarn and Bun, so their registry config files carry the same risk as `.npmrc`.
- **Answer (2026-12-09, owner's words):** "Yes, add both". Agent reading: this is option A above. Done in `.github/protected-paths`: `.yarnrc` and `bunfig.toml` added at any depth, next to `.npmrc`; the same two patterns are team lines in `.github/CODEOWNERS`.

### E0.1-9 · Protect build config files below the repo root, and package-manager config files?

- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification: security property)
- **Question:** E0.1-8 protects `.cargo/`, `rust-toolchain*`, `.gitattributes` and `.gitignore` at the repo root only (`/` anchored, as asked). The same files work below the root too: Cargo reads `.cargo/config.toml` and rustup reads `rust-toolchain.toml` from the build directory and every directory above it, and git applies a `.gitattributes` or `.gitignore` in any directory to the files under it. Package managers also read config files that are neither manifests nor lock files and can swap the registry: `.npmrc`, `.yarnrc.yml`, `gradle.properties`. Should the list protect these (a) at any depth and (b) the package-manager config files too?
- **Blocks:** nothing now. Paths under `core/` and the three protected services are covered already. The gap is the unprotected rest: for example `services/relay/.cargo/config.toml`, `apps/regression/.gitattributes` with `-diff` (hides a file's changes in review), or `apps/regression/backend/.npmrc` pointing npm at another registry.
- **Options:**
  - A. Protect both at any depth: drop the leading `/` on the four root patterns and add `.npmrc`, `.yarnrc*`, `gradle.properties`. Pro: closes the gap the red team found for every directory. Con: more PRs take the heavy review (these files change rarely).
  - B. Any depth for the four root patterns only; leave package-manager config files out. Pro: smaller change. Con: a registry swap through `.npmrc` still gets only the light review.
  - C. Keep the list as it is. Pro: none beyond less review. Con: the gap above.
- **Recommendation:** A. The red team's case for the root files holds in any directory, and these files rarely change, so the extra review cost is small.
- **Answer (2026-12-09, owner's words):** "Yes, at any depth, plus the three registry files". Agent reading: this is option A above. Done in `.github/protected-paths`: `.cargo/`, `rust-toolchain*`, `.gitattributes` and `.gitignore` lost their leading `/`, so they match at any depth; added `.npmrc`, `.yarnrc.yml` and `gradle.properties` at any depth. The three registry files are the ones the owner's question named (`.npmrc`, `.yarnrc.yml`, `gradle.properties`); this entry's option A above wrote `.yarnrc*`, which also covers Yarn 1's `.yarnrc`. Agent reading: the owner chose the three named files, so `.yarnrc` is not added; whether to add it is asked in E0.1-10.

### E0.1-7 · Do messages git writes itself pass the commit check?

- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification)
- **Question:** The commit check (E0.1-2) rejects any first line that is not `type(scope)!: description`. Git writes some messages itself: `Merge branch 'x'` (git merge), `Revert "feat: ..."` (git revert) and `fixup! ...` / `squash! ...` (git commit --fixup). Should the check accept any of these?
- **Blocks:** nothing now; the check is strict and rejects all four. Decides what E0.2's CI job accepts, and whether merge commits can land without rewording.
- **Options:**
  - A. Stay strict. Pro: one rule, no exceptions to audit; history stays uniform. Con: every merge and revert must be reworded by hand (for example `revert: feat: ...`), or merged with `--no-verify` locally.
  - B. Accept git's `Merge ...` and `Revert "..."` forms. Pro: normal git use works. Con: two extra patterns; merge messages carry no type.
  - C. B, plus `fixup!` and `squash!` locally only, rejected in CI. Pro: allows the usual fixup workflow before a rebase. Con: the hook and CI rules differ.
- **Recommendation:** A for now. Whether merge commits exist at all depends on the merge method, which is not set yet; the check can loosen when that is decided.
- **Answer (2026-12-09, owner's words):** "Stay strict". Agent reading: this is option A above. No change: `tools/git-hooks/commit-msg` already rejects `Merge ...`, `Revert "..."`, `fixup!` and `squash!` first lines.

### E0.1-6 · Who owns `docs/spec/` and the rest of `.github/` in CODEOWNERS?

- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification: security property)
- **Question:** The answer to E0.1-1 gives the owner `CLAUDE.md`, `docs/decisions.md` and `.github/CODEOWNERS`, and an org team "the code paths". Three protected paths fit neither group clearly: `docs/spec/` (the protocol spec, second in authority after decisions), `.github/protected-paths` (the list that decides which changes get the heavy review) and the rest of `.github/` (CI workflows, protected by E0.1-5). Which group owns each?
- **Blocks:** owner lines for those paths in `.github/CODEOWNERS`. They are marked WAITING. Nothing else in E0.1.
- **Options:**
  - A. The owner owns all three. Pro: the spec and the protected list change the security rules, like the binding docs; a team member cannot weaken them alone. Con: the owner reviews every spec edit and every CI change, which will be frequent from E0.2 on.
  - B. The owner owns `.github/protected-paths`; the team owns `docs/spec/` and the rest of `.github/`. Pro: the list that sets review rules stays the owner's, like CODEOWNERS; routine spec and CI work is not held up. Con: a CI workflow change can still switch off a check without the owner (it does get the heavy review).
  - C. The team owns all three. Pro: one rule: only the three named binding files are the owner's. Con: the protected list, which decides review depth for every later change, is not under the owner's sole control.
- **Recommendation:** B. `.github/protected-paths` does the same job as CODEOWNERS (it decides who must review what), so it belongs with it; spec and CI changes are already caught by the heavy review.
- **Answer (2026-12-09, owner's words):** "You own protected-paths; the team owns the rest". Agent reading: this is option B above. Done in `.github/CODEOWNERS`: an owner line `/.github/protected-paths @tnghieu`, placed with the other owner lines at the end so that, under last-match-wins, it and `/.github/CODEOWNERS` resolve to the owner even after the team's `/.github/` line is enabled above them. `docs/spec/` and the rest of `.github/` belong to the team; their team lines were switched on once the team's name was given (E0.1-1, answer 2).

### E0.1-8 · Red team on E0.1: widen the protected-path list

- **Date:** 2026-12-09 (hive card HAG-16)
- **Stop condition:** 1 (clarification: security property)
- **Question:** The red-team review of E0.1 changed a root `.cargo/config.toml`, a `rust-toolchain.toml` and a `.gitattributes` without touching any protected path, so each change would get only the light review although it changes what is built or what a reviewer sees. Should the list also cover build and toolchain config, manifests and lock files, licence files and the planning docs, and should `sdk/**/keys` be widened?
- **Blocks:** completing `.github/protected-paths` (E0.1) and the checks in E0.2.
- **Answer (2026-12-09, owner's words):** "Add all of it". The chosen option as the card showed it: label "Add all of it", detail "Closes every gap found. More changes get the heavy review, docs included."
- **Agent reading:** added to `.github/protected-paths`: `/.cargo/`, `/rust-toolchain*`, `/.gitattributes`, `/.gitignore`; manifests and lock files at any depth for the package managers the layout implies (Cargo; pub; npm, yarn, pnpm and bun for the Node code; CocoaPods, Swift Package Manager and Gradle for the Flutter iOS and Android builds); every licence file (`LICENSE*`); `docs/implementation-plan.md`, `docs/owner-queue.md`, `docs/adr/`; `sdk/**/keys` widened to `sdk/**/*key*`. The owner also chose matching without regard to case: gitignore syntax cannot express it, so it is a rule in the file header and note N1 for E0.2. The question asked whether "the protected-path list in `CLAUDE.md`" should be widened, so `CLAUDE.md`'s Merge policy now names these paths and `.github/protected-paths` as the full list, matched without regard to case (branch `e0.1-monorepo`, under second review and red team). Whether the root-only files should be protected at any depth is asked in E0.1-9.

### E0.1-1 · Owner handle for CODEOWNERS

- **Date:** 2026-12-08
- **Stop condition:** 1 (clarification) and 7 (credentials/access)
- **Question:** Which GitHub handle(s) own the protected paths in `.github/CODEOWNERS`? Only yours, or also a team in `zaru-knowledge` (for example a reviewers team that agent accounts join later)?
- **Blocks:** the owner lines in `.github/CODEOWNERS` (E0.1). The file is committed with the protected paths listed as comments and no owners.
- **Options:**
  - A. Your personal handle on every protected path. Pro: simplest; only you can approve protected changes. Con: you become a bottleneck once agents have accounts.
  - B. A team, for example `@zaru-knowledge/maintainers`, with you as its only member for now. Pro: membership changes without editing CODEOWNERS (a protected file). Con: needs a team created in the org (your action).
  - C. A for `CLAUDE.md`, `docs/decisions.md` and CODEOWNERS itself; B for code paths. Pro: binding docs stay yours alone. Con: two lists to keep.
- **Recommendation:** C. Binding documents need you by D-028; code paths will need several reviewers once the merge policy runs.
- **Answer 1 (2026-12-09, owner's words):** "You for binding docs, a team for code". Agent reading: this is option C above. The owner (`@tnghieu`) owns `CLAUDE.md`, `docs/decisions.md` and `.github/CODEOWNERS`; an org team owns the code paths. Which group owns `docs/spec/`, `.github/protected-paths` and the rest of `.github/` was asked in E0.1-6: the owner owns `.github/protected-paths`; the team owns `docs/spec/` and the rest of `.github/`.
- **Second ask (2026-12-09):** the team's name, with options "I created `maintainers`", "A different name" (reply with the exact team name) and "Use `@tnghieu` for code too, for now".
- **Answer 2 (2026-12-09, owner's words):** chosen "A different name", with the note:

  > A different name
  >
  > Note: Engineering is the team name I have created on GitHub for this project.

  Agent reading: the team is Engineering; GitHub's team handle is the lowercased slug, `@zaru-knowledge/engineering`. Handle to be confirmed at first push; the team needs write access to the repo. Done in `.github/CODEOWNERS`: the WAITING lines are switched on with that handle, `/sdk/**/keys` became `/sdk/**/*key*` to match `.github/protected-paths`, and every other protected pattern that is code, spec or CI got a team line. The owner lines stay last, so under last-match-wins `CLAUDE.md`, `docs/decisions.md`, `.github/CODEOWNERS` and `.github/protected-paths` still resolve to `@tnghieu`. The owner of `LICENSE*`, `docs/implementation-plan.md`, `docs/owner-queue.md` and `docs/adr/` is not settled by these answers; asked in E0.1-11.

### E0.1-2 · Conventional-commit enforcement: tool and rules

- **Date:** 2026-12-08
- **Stop condition:** 1 (clarification: adding a tool or dependency)
- **Question:** How should conventional commits be enforced, and which types and scopes are allowed?
- **Blocks:** the "conventional commits" part of the E0.1 deliverable. Nothing enforces it yet; `CLAUDE.md` states the rule.
- **Options:**
  - A. A short in-repo shell script (regex check), used as a `commit-msg` hook locally and as a CI job in E0.2. Pro: no third-party dependency, so no supply-chain risk; easy to audit. Con: we maintain it; less polished messages than a linter.
  - B. commitlint (Node, npm dev dependencies). Pro: widely used, configurable. Con: pulls a large npm dependency tree into the repo and CI; supply-chain surface.
  - C. A Rust tool in CI (cocogitto or convco). Pro: single binary, fits the Rust core. Con: a new pinned tool to vet and install in CI.
  - D. Check only the PR title in CI and squash-merge. Pro: one check per PR. Con: needs a squash-only merge policy (also your call) and usually a third-party Action.
- **Sub-question:** allowed types. Proposal: `feat`, `fix`, `docs`, `chore`, `refactor`, `test`, `ci`, `build`, `perf`, `revert`; scope optional and free-form; `!` or a `BREAKING CHANGE:` footer for breaking changes.
- **Recommendation:** A with the proposed types. For a security product, avoiding a dependency tree outweighs the polish of commitlint.
- **Answer (2026-12-09, owner's words):** "In-repo shell script". The chosen option as the card showed it: label "In-repo shell script", detail "A short regex check used as a local `commit-msg` hook and as a CI job. No third-party dependency, easy to audit. We maintain it."
- **Agent reading:** this is option A above. The card also proposed the types `feat`, `fix`, `docs`, `chore`, `refactor`, `test`, `ci`, `build`, `perf`, `revert`, an optional scope, and `!` or a `BREAKING CHANGE:` footer for breaking changes, and said "Say so if you want a different list". The owner's answer does not mention them. Using that list, and making the scope free-form (any text without parentheses), is an agent reading of a mechanics choice, not an owner answer; the owner can change either (D-028: silence is not approval). Done in `tools/git-hooks/commit-msg`, tests in `tools/test-commit-msg.sh`. Messages git writes itself are asked in E0.1-7. After red team 2 (S3, N3) the check no longer skips comment lines and requires a printable ASCII first character of the description.

### E0.1-3 · Licence for paths D-022 does not name

- **Date:** 2026-12-08
- **Stop condition:** 1 (clarification)
- **Question:** D-022 sets Apache-2.0 for core, circuits and SDKs and AGPL-3.0 for services. Which licence covers `apps/regression/` (a Flutter app plus a Node test backend), `redteam/`, `infra/`, `docs/` and root tooling and config? Should the repo root carry a `LICENSE` file?
- **Blocks:** licence files for those paths (E0.1). Committed so far: Apache-2.0 in `core/`, `circuits/`, `sdk/flutter/`, `sdk/server/`; AGPL-3.0 in `services/`. No root `LICENSE`.
- **Options:**
  - A. Apache-2.0 for all of them, plus a root `LICENSE` (Apache-2.0) with a note that `services/` is AGPL-3.0. Pro: simple; examples and infra are freely reusable by integrators. Con: the regression test backend is service-like code under a permissive licence.
  - B. A, but the regression backend under AGPL-3.0. Pro: matches the services rule. Con: integrators copying the reference backend take on AGPL.
  - C. A, but `docs/` under CC-BY-4.0. Pro: the usual licence for prose. Con: a third licence to track.
  - D. No root `LICENSE`, only per-directory files. Pro: no ambiguity about which licence wins. Con: GitHub and scanners show the repo as unlicensed.
- **Recommendation:** A. The regression app is a reference integrators should copy freely (product.md: "a working reference"), and one permissive licence for non-service code is easiest to audit.
- **Answer (2026-12-09, owner's words):** "Apache-2.0 for all, with a root LICENSE". The chosen option as the card showed it: label "Apache-2.0 for all, with a root LICENSE", detail "Root file notes that `services/` is AGPL-3.0. Simple; integrators can copy the reference app freely. The regression test backend is service-like code under a permissive licence."
- **Agent reading:** this is option A above: Apache-2.0 for `apps/regression/`, `redteam/`, `infra/`, `docs/` and root tooling, plus a root `LICENSE` (Apache-2.0) with a note that `services/` is AGPL-3.0. Done: a `LICENSE` in each of those directories and at the root. The root file's preamble, including its sentence "Directories that carry their own LICENSE file use the licence in that file", is agent-written.

### E0.1-4 · AGPL-3.0 "only" or "or later", and per-file licence headers

- **Date:** 2026-12-08
- **Stop condition:** 1 (clarification)
- **Question:** (a) Are the services `AGPL-3.0-only` or `AGPL-3.0-or-later` (the SPDX identifier in package metadata and headers)? (b) Should every source file carry an SPDX header (`// SPDX-License-Identifier: ...`)?
- **Blocks:** nothing in E0.1 (the AGPL v3 text is the same either way); needed before the first service crate (E0.4) sets its `license` field.
- **Options (a):**
  - `AGPL-3.0-only`. Pro: terms can only change by your decision. Con: cannot combine with a future AGPL v4 project without relicensing.
  - `AGPL-3.0-or-later`. Pro: forward compatible; the FSF's suggested default. Con: a future version written by the FSF would apply without your say.
- **Options (b):** headers on every file (pro: licence stays clear when files are copied, REUSE-compliant; con: noise, a check to maintain) or directory `LICENSE` files only (pro: simple; con: copied files lose their licence).
- **Recommendation:** `AGPL-3.0-only` and SPDX headers on every source file, checked in CI (E0.2). Control over terms and clear provenance suit a "verify, don't trust" project.
- **Answer (2026-12-09, owner's words):** "only, with headers". The chosen option as the card showed it: label "only, with headers", detail "Headers checked in CI (E0.2)."
- **Agent reading:** services are `AGPL-3.0-only`; every source file carries an SPDX header. The CI check for headers belongs to E0.2.

### E0.1-5 · Are CODEOWNERS and the protected-path list themselves protected?

- **Date:** 2026-12-08
- **Stop condition:** 1 (clarification: security property)
- **Question:** `CLAUDE.md` lists the protected paths but not `.github/CODEOWNERS` or `.github/protected-paths`. Should those two files (or all of `.github/`) be protected?
- **Blocks:** completing `.github/protected-paths` (E0.1) and the checks in E0.2.
- **Threat:** if they are not protected, a PR that only goes through the light non-protected review could delete a path from the list and weaken the merge policy for every later PR.
- **Options:**
  - A. Protect `.github/CODEOWNERS` and `.github/protected-paths`. Pro: closes the gap with minimum scope. Con: CI config under `.github/` handled separately by E0.2.
  - B. Protect all of `.github/`. Pro: also covers CI workflows (already "CI and release config"). Con: issue templates and similar files get the heavy review.
  - C. Leave as is. Pro: none beyond less review. Con: the gap above.
- **Recommendation:** B, and add the line to `CLAUDE.md`'s protected list (a protected-path change you approve).
- **Answer (2026-12-09, owner's words):** "Protect all of `.github/`". The chosen option as the card showed it: label "Protect all of `.github/`", detail "Also covers CI workflows. Issue templates and similar files get the heavy review too."
- **Agent reading:** this is option B above (the card listed it first). All of `.github/` is a protected path. Done in `.github/protected-paths`. The question the owner saw said "Either yes option adds a line to the protected list in `CLAUDE.md`", so `CLAUDE.md`'s Merge policy now names all of `.github/` (branch `e0.1-monorepo`, under second review and red team).

### E0.2-1 — CI tools, versions and dependency policy: approve the choices made for E0.2?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (choosing tools and adding dependencies, CLAUDE.md "Always ask"). From task E0.2 (CI), branch `e0.2-ci`; details in [reviews/e0.2-ci/1-change.md](reviews/e0.2-ci/1-change.md).
- **Question:** CI needs tools the docs do not name. The branch uses, all free and run on Linux except the manual iOS build: GitHub's own actions `actions/checkout`, `actions/cache` and `actions/upload-artifact` (no third-party actions), each pinned by full commit hash; Rust `1.95.0`; `cargo-deny` `0.22.3` for advisories, licences, duplicate crates and sources (it reads the same RustSec database as `cargo-audit`, so `cargo-audit` is not added); `cargo-cyclonedx` `0.5.10` for the SBOM (CycloneDX 1.6 JSON); Flutter `3.50.0` from its git repo, commit checked; Python 3 standard library for the checkers. It also sets three policies: (1) `core/deny.toml` allows only the `Apache-2.0` licence in dependencies and bans duplicate versions, git and non-crates.io sources, so the first dependency fails CI until you choose which licences to allow; (2) Flutter packages must commit `pubspec.lock` (`flutter pub get --enforce-lockfile`) and pass `dart format`; (3) "source file" for the SPDX header rule means a file with a code extension (`.rs`, `.dart`, `.sh`, `.py`, `.kt`, `.swift` and others listed in `tools/spdx_headers.py`) or one starting with `#!`. Approve these, or say what to change?
- **Blocks:** merging E0.2. Work on the branch can continue.
- **Options:**
  - Approve as on the branch. Pro: CI runs now with the fewest tools. Con: the licence list must be widened (another question) before the first dependency (E1.1).
  - Approve, and also run `cargo-audit`. Pro: a second advisory tool. Con: one more tool to pin and install, same database, more minutes.
  - Change named items. Pro: your choice. Con: another pass on the branch.
- **Recommendation:** approve as on the branch, and settle the licence allow-list together with E1.1's library choice, when the first dependency is known.
- **Card:** hive card HAG-73, "Zaru E0.2-1/-2: approve the CI tools, and one more protection rule", asked 2026-12-09T20:53:14.403Z. The question and options below are copied from the card word for word.
- **Question, as the card asked it:**

  > **Approve the tools CI uses?** All free, Linux except a manual iPhone build: GitHub`s own actions only (pinned), Rust `1.95.0`, Flutter `3.50.0`, `cargo-deny` (security advisories, licences, duplicate libraries), `cargo-cyclonedx` (list of everything inside each build, SBOM). Rules: Flutter projects commit their lock file and pass the standard formatter; every code file carries a licence header. The library licence allow-list is decided later with the crypto library choice (E1.1), when the first library arrives.

- **Options, as the card showed them** (the card recommended the first):

  > **Approve as on the branch**: Licence allow-list settled with E1.1.\
  > **Approve, and also run cargo-audit**: A second advisory checker on the same database; more minutes.\
  > **Change named items**: Say which in your answer.

- **Answer (2026-12-09T20:58:59.942Z, owner's words):** "Approve, and also run cargo-audit". The chosen option as the card showed it: label "Approve, and also run cargo-audit", detail "A second advisory checker on the same database; more minutes."
- **How it is applied (agent, fix 1 of E0.2):** the tools and policies on the branch stand, and `.github/workflows/rust.yml` gains a job running `cargo-audit` `0.23.0` (pinned, `cargo install --locked`) with `cargo audit --deny warnings` on every Cargo workspace. The licence allow-list stays to be settled with E1.1, as the approved option says. Entry text above still says `cargo-audit` "is not added"; that described the branch before this answer.

### E0.2-2 — Should a research note named by an agent instruction file or a tool config become protected?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (a security trade-off in the merge policy). From the residual in [reviews/e0.1-protect-by-default/6-check.md](reviews/e0.1-protect-by-default/6-check.md), check 2.
- **Question:** Rules M1 to M9 in `.github/protected-paths` make a research note with a lowercase hyphenated name (`docs/research/host-app-trust.md`) light review. If a protected file later points a tool at that note (a nested `CLAUDE.md` with `@docs/research/host-app-trust.md`, or a tool config naming it), edits to the note still get the light review, yet the tool reads them as instructions. The E0.2 checker now reports this as a warning in the run summary, without changing the grade, because M1 to M9 do not make it a rule. Should it become a rule (M10: a research note named by an agent instruction file or by any non-Markdown file is protected)?
- **Blocks:** nothing now; no file in the repo points at a research note today.
- **Options:**
  - Add rule M10. Pro: closes the gap by rule, not by reviewers noticing a warning. Con: one more rule; a change to `.github/protected-paths` (protected, heavy review).
  - Keep the warning only. Pro: no rule change. Con: relies on the reviewer reading the warning.
- **Recommendation:** add rule M10. Adding the pointer is already a heavy-review change, so M10 adds little work and makes the protection automatic.
- **Card:** hive card HAG-73, "Zaru E0.2-1/-2: approve the CI tools, and one more protection rule", asked 2026-12-09T20:53:14.403Z. The question and options below are copied from the card word for word.
- **Question, as the card asked it:**

  > **Protect a research note once an agent file or tool config points at it?** Research notes get light review. If a protected file later tells an AI tool to read a note (for example a `CLAUDE.md` saying "read docs/research/x.md"), edits to that note would steer the tool with only light review. CI already warns about this; a rule would make it automatic. Nothing points at a note today.

- **Options, as the card showed them** (the card recommended the first):

  > **Add the rule**: A note any agent file or config points at becomes protected automatically.\
  > **Keep the warning only**: Relies on reviewers reading the warning.

- **Answer (2026-12-09T20:58:46.011Z, owner's words):** "Add the rule". The chosen option as the card showed it: label "Add the rule", detail "A note any agent file or config points at becomes protected automatically."
- **How it is applied (agent, fix 1 of E0.2):** rule M10 in `.github/protected-paths`, applied by `tools/protected_paths.py`, tests `Pointers` in `tools/test_protected_paths.py`. Agent reading (not owner words): "agent file or config" is read as any agent instruction file (M8) or any file that is not a regular Markdown file, so code such as an `include_str!` doctest counts too; and, following review 2 S4, READMEs on the safe list are covered as well as research notes. Both readings only make more paths protected. On today's tree M10 protects the root `README.md` (named by `tools/git-hooks/commit-msg` and `tools/spdx_headers.py`) and no research note. The owner may narrow them.
### E0.2-3 — Signed builds and the ADR-0065 statements: may they wait for E10.5, or must E0.2 state them now?

- **Date:** 2026-12-09
- **Stop condition:** 1, clarification (scope of a deliverable; CLAUDE.md: never narrow a deliverable without asking). From review 2 of E0.2, B3 ([reviews/e0.2-ci/2-review.md](reviews/e0.2-ci/2-review.md)).
- **Question (agent summary, not the card text; the exact card text is quoted below):** Your HAG-43 answer (ADR-0065) says E0.2 and E10.5 must state who reproduces a build, how dependencies are controlled and which key signs releases; the plan also lists signed builds for E0.2. E0.2 covers dependencies only (`core/deny.toml`, `cargo-deny`, `cargo-audit`). It signs nothing (no key exists before the H13 key ceremony) and its reproducibility check is a stub on one runner. May signing and the other two statements wait for E10.5 / E12.x, or must E0.2 state them now?
- **Blocks:** merging E0.2. Work on the branch can continue.
- **Options:**
  - Defer signing and the two statements to E10.5 / E12.x. Pro: no signing key can exist before H13, and E10.5 builds the real reproducible build and release log. Con: E0.2 merges with two plan items and two ADR-0065 statements left to later tasks.
  - E0.2 names them in words now (who reproduces, which key), without signing. Pro: ADR-0065 is met in text for E0.2. Con: names builders and a key before H13 and E10.5 decide them; likely rework.
  - Hold E0.2 until signing works. Pro: plan row met in full. Con: CI stays a draft until H13 and E10.5.
- **Recommendation:** defer to E10.5 / E12.x: a signing key cannot exist before the key ceremony, and naming builders now would be a guess.
- **Card:** hive card HAG-73, "Zaru E0.2-1/-2: approve the CI tools, and one more protection rule", third question, asked 2026-12-09T21:50:25.033Z. The question and options below are copied from the card word for word.
- **Question, as the card asked it:**

  > **E0.2-3: when should Zaru sign its releases and state how builds are checked?** Your HAG-43 answer asks E0.2 (build checks) to say who rebuilds a release to verify it, how dependencies are controlled, and which key signs releases.
  >
  > E0.2 now controls dependencies (cargo-deny, cargo-audit). It cannot sign: no signing key exists before the key ceremony (H13).

- **Options, as the card showed them** (the card recommended the first):

  > **Defer signing and rebuild checks to E10.5/E12**: No key can exist yet; E0.2 merges now\
  > **E0.2 describes them in words now, no signing**: Small doc addition; signing still later\
  > **Hold E0.2 until signing works**: Blocks the build checks for weeks

- **Answer (2026-12-09T21:51:25.740Z, owner's words):** "Defer signing and rebuild checks to E10.5/E12". The chosen option (option 0) as the card showed it: label "Defer signing and rebuild checks to E10.5/E12", detail "No key can exist yet; E0.2 merges now".
- **How it is applied (agent, fix 3 of E0.2):** E0.2 adds no signing and no statement of who rebuilds a release or which key signs it; both wait for E10.5 / E12. E0.2 keeps its dependency controls (`cargo-deny`, `cargo-audit`). This entry no longer blocks merging E0.2.

### E1.4-1 — Size buckets: exact sizes, encoding, and what the bucket counts
- **Date:** 2026-12-10
- **Stop condition:** 1 (clarification: a data format the docs do not settle).
- **Question:** `architecture.md` (Vault, write step 2) says records are padded to "4 KB, 64 KB, 1 MB, 16 MB". Three points are open: (a) does "KB" mean 1,024 bytes (4 KiB = 4,096) or 1,000 bytes (4,000)? (b) how is the true length recorded so the padding can be removed? (c) does the bucket size count the padded plaintext (the stored record is then the bucket plus the 16-byte tag and the E1.5 envelope header) or the whole stored ciphertext?
- **Blocks:** merging E1.4 (`zaru::pad`); the vault write format (E6.x) and the published test vectors (E1.8).
- **Options:**
  - (a) Powers of two (4,096 / 65,536 / 1,048,576 / 16,777,216). Pro: usual for storage, aligns with pages. Con: none found. Or powers of ten. Pro: none found. Con: unusual sizes.
  - (b) A 4-byte big-endian length before the data, then zero bytes. Pro: O(1) to remove, strict check (one encoding per record). Con: 4 bytes of overhead. Or ISO/IEC 7816-4 (a 0x80 byte, then zeros). Pro: 1 byte of overhead. Con: removal scans from the end.
  - (c) The bucket counts the padded plaintext. Pro: independent of the envelope format, so E1.5 can change its header freely. Con: stored sizes are the bucket plus a fixed overhead, not round numbers. Or the bucket counts the stored ciphertext. Pro: round stored sizes. Con: the padding must know the envelope overhead.
- **Recommendation:** powers of two, the 4-byte length prefix, and the bucket counting the padded plaintext. The branch implements these. Either way only the bucket leaks, as the threat model states (S-5).
- **Answer (2026-12-10, card HAG-81, asked 2026-12-10T02:28:15.229Z, answered 2026-12-10T05:26:57.765Z):** the question as the card asked it, word for word:

  > **Approve three small technical defaults in the first crypto code (PR #9)?** The docs did not settle them; reviewers will check each.
  >
  > 1. Padding sizes are powers of two (4,096 bytes and up), with the true length stored in front.
  > 2. Each key-derivation input is length-tagged, so two different inputs can never produce the same key.
  > 3. Turn on memory wiping in two crypto libraries, which today leave key material in memory.

  The options as the card showed them: "Approve all three" (the card's recommended option) and "Explain them first". The option chosen, and the owner's answer, word for word:

  > Approve all three

  This entry was item 1 on the card. It matches this entry's recommendation.
- **Applied:** `zaru::pad` (branch `e1.4-aead-kdf-pad`): powers of two (4,096 / 65,536 / 1,048,576 / 16,777,216 bytes), a 4-byte big-endian length before the data, and the bucket counting the padded plaintext. The "pending" note in the module documentation is replaced by the answer.

### E1.4-2 — How the SHAKE256 KDF frames its inputs
- **Date:** 2026-12-10
- **Stop condition:** 1 (clarification: a data format the docs do not settle).
- **Question:** D-009 says "KDFs are built on SHAKE256", and `architecture.md` writes derivations as plain concatenation, for example `SHAKE256("addr" ‖ k_coll ‖ seq)`. Plain concatenation of variable-length parts can make two different input lists hash the same bytes. How should the KDF frame its inputs?
- **Blocks:** merging E1.4 (`zaru::kdf::Shake256Kdf`); every derivation E0.9 writes; the published test vectors (E1.8).
- **Options:**
  - A length before every part and the output length at the end: `SHAKE256(enc(label) ‖ enc(input_1) ‖ … ‖ u64be(out_len))`, `enc(x) = u64be(len(x)) ‖ x`. Pro: injective; a short output is not a prefix of a long one; plain SHAKE256 (D-005, D-009). Con: our own framing, not a NIST-named construction.
  - KMAC256 or TupleHash256 (NIST SP 800-185). Pro: standard framing with test vectors. Con: built on cSHAKE256, a different padding from plain SHAKE256 (is that still "SHAKE256" under D-009?), and the pinned `shake 0.1.0` has no cSHAKE, so a new crate would be needed (stop condition 1, new dependency).
  - Plain concatenation, as `architecture.md` writes it, with E0.9 fixing every field length. Pro: matches the docs' formulas. Con: each formula must be checked for ambiguity by hand.
- **Recommendation:** the first option (the branch implements it); E0.9 states every derivation in terms of it.
- **Answer (2026-12-10, card HAG-81, asked 2026-12-10T02:28:15.229Z, answered 2026-12-10T05:26:57.765Z):** the question as the card asked it, word for word:

  > **Approve three small technical defaults in the first crypto code (PR #9)?** The docs did not settle them; reviewers will check each.
  >
  > 1. Padding sizes are powers of two (4,096 bytes and up), with the true length stored in front.
  > 2. Each key-derivation input is length-tagged, so two different inputs can never produce the same key.
  > 3. Turn on memory wiping in two crypto libraries, which today leave key material in memory.

  The options as the card showed them: "Approve all three" (the card's recommended option) and "Explain them first". The option chosen, and the owner's answer, word for word:

  > Approve all three

  This entry was item 2 on the card. It matches this entry's recommendation.
- **Applied:** `zaru::kdf::Shake256Kdf`: `SHAKE256(enc(label) ‖ enc(input_1) ‖ … ‖ u64be(out_len))` with `enc(x) = u64be(len(x)) ‖ x`; E0.9 states every derivation in terms of it. The "pending" note in the module documentation is replaced by the answer.
- **Not covered by this answer:** the domain-separation sub-question (label registry, fixed KDF prefix, binding the target algorithm id) was added after the card was asked and was not on it. It stays open as "E1.4-2 (sub-question)" under "Open".

### E1.4-3 — Turn on wiping in `aes` and `polyval` (feature lines beyond ADR-0079)
- **Date:** 2026-12-10
- **Stop condition:** 1 (dependency features); ADR-0079 says every row turns on "only the features listed".
- **Question:** ADR-0079 left open what the `aes-gcm-siv` `zeroize` feature wipes ("checked in E1.4"). E1.4 read the 0.12.1 source: it wipes only its own derived subkey buffers. It does not turn on `aes/zeroize` or `polyval/zeroize`, so with the ADR's feature lines the AES key schedules (which hold the key) and the POLYVAL state are freed without being wiped. May E1.4 turn on `zeroize` in `aes =0.9.4` and `polyval =0.7.3`, and depend directly on `zeroize =1.9.2` with its `alloc` feature (for wiping `Vec` buffers)?
- **Blocks:** merging E1.4.
- **Options:**
  - Turn them on. Pro: the key schedule and the hash state are wiped on drop; no new crate (`zeroize 1.9.2` is already in the ADR graph), no new version. Con: three feature lines the ADR did not list.
  - Keep the ADR lines. Pro: no change to the record. Con: key material stays in freed memory, against the ADR's rule that `zaru::aead` wipes key bytes.
- **Recommendation:** turn them on (the branch does), and add the lines to ADR-0079's table once approved.
- **Added 2026-12-10: two more lines for the same ADR-0079 follow-up (review S1, N3)**, so the owner approves a complete graph:
  - **`libc 0.2.191` is compiled into the aarch64 Android and Linux builds of E1.4.** It comes in through `cpufeatures 0.3.1` (under `aes`, `polyval`, `keccak` and `argon2`), which depends on it only on `aarch64` Android and Linux. ADR-0079 names `libc 0.2.191` only under `libcrux-ml-kem`, which E1.4 does not use, and its `cpufeatures 0.3.1` rows do not list it. It meets the rules: published 2026-10-16, the newest 0.2 release, not yanked, MIT OR Apache-2.0, on the `core/deny.toml` allow-list. The PR body named only the lock-only `password-hash` and `phc`; `libc` is shipped. *May E1.4 ship it, and may ADR-0079's table list it under `cpufeatures 0.3.1` too?* Recommendation: yes; no other version or crate is involved.
  - **The `argon2` `alloc` feature does nothing in this build.** It only turns on `password-hash/alloc`, and `password-hash` is off. ADR-0079 pins it, so the branch keeps it; the ADR follow-up should say so, so no one relies on it.
- **Answer (2026-12-10, card HAG-81, asked 2026-12-10T02:28:15.229Z, answered 2026-12-10T05:26:57.765Z):** the question as the card asked it, word for word:

  > **Approve three small technical defaults in the first crypto code (PR #9)?** The docs did not settle them; reviewers will check each.
  >
  > 1. Padding sizes are powers of two (4,096 bytes and up), with the true length stored in front.
  > 2. Each key-derivation input is length-tagged, so two different inputs can never produce the same key.
  > 3. Turn on memory wiping in two crypto libraries, which today leave key material in memory.

  The options as the card showed them: "Approve all three" (the card's recommended option) and "Explain them first". The option chosen, and the owner's answer, word for word:

  > Approve all three

  This entry was item 3 on the card. It matches this entry's recommendation.
- **Applied:** `core/zaru/Cargo.toml` turns on `zeroize` in `aes =0.9.4` and `polyval =0.7.3` and depends directly on `zeroize =1.9.2` with `alloc`; ADR-0079's selection table lists the three lines ("E1.4 follow-up (card HAG-81)").
- **Answer to the addition (libc), card HAG-81, asked 2026-12-10T02:55:22.886Z, answered 2026-12-10T05:23:08.909Z:** recorded under E1.4-5, whose card question also asked about `libc 0.2.191` ("Approve both"). Applied: `libc 0.2.191` ships, and ADR-0079 lists it under `cpufeatures 0.3.1`. The `argon2` `alloc` note was information, not a question; ADR-0079 now says the feature does nothing in this build.

### E1.4-4 — AES-256-GCM-SIV does not commit to its key: should the envelope add key commitment?
- **Date:** 2026-12-10
- **Stop condition:** 1 (a security trade-off the docs do not settle). From red-team check 1 of E1.4, finding S3.
- **Question:** With AES-256-GCM-SIV (D-009), someone who chooses the keys can build one ciphertext that opens correctly under two different keys. Each key holder then reads a different, valid-looking message from the same stored record. Known attacks of this kind are called "invisible salamanders" and "partitioning oracles". The second one lets an attacker test many passphrase guesses with one crafted ciphertext, if the system tells them whether a decryption worked. It matters most for (1) keys made from a passphrase, such as the recovery-kit passphrase (Argon2id, then the AEAD), and (2) records that more than one key holder opens. No doc mentions it today. Should the envelope (E1.6) add key commitment, and should E0.9 specify it?
- **Blocks:** E0.9 (the envelope and kit formulas) and E1.6 (the envelope). It does not block merging E1.4: the branch changes no design, and only says so in the `zaru::aead` documentation.
- **Options:**
  - **Add a key commitment to the envelope header.** For example, a 32-byte SHAKE256 value of the key under its own KDF label, stored next to the ciphertext and checked before decrypting. Pro: closes both attacks, uses only approved primitives (D-005, D-009), adds 32 bytes per record. Con: a format change for E0.9; the commitment must be checked in constant time, and it must not let anyone test a key guess offline more cheaply than the AEAD already does.
  - **Commit through the tag and nonce in a standard way** (a published committing-AEAD construction on top of AES-GCM-SIV). Pro: reviewed designs exist. Con: none is a standard yet; may need a new dependency or a hand-built construction, which `CLAUDE.md` forbids for primitives.
  - **Accept it and document it.** Pro: no change. Con: the kit passphrase and shared records stay exposed to these attacks; every later design must avoid relying on "only one key opens this".
- **Recommendation:** the first option, specified in E0.9 and built in E1.6, with E1.4-2's label registry giving the commitment its own label.
- **Answer (2026-12-10, card HAG-81, asked 2026-12-10T02:55:22.886Z, answered 2026-12-10T05:23:39.202Z):** recorded as [D-049](decisions.md). The question as the card asked it, word for word:

  > **Should every stored record carry a short "key fingerprint" so it can only ever be opened by one key?**
  >
  > Our chosen cipher (AES-256-GCM-SIV) lets an attacker craft one record that opens to two different messages under two keys. That can fool people sharing a record, or speed up guessing a recovery passphrase. A 32-byte fingerprint stored with each record closes this, using only approved building blocks. It changes the spec (E0.9), not this PR.

  The options as the card showed them: "Add the key fingerprint" (detail: "32 bytes per record; specified in E0.9, built in E1.6"; the card's recommended option); "Use a published committing-cipher design" (detail: "not yet a standard; may need hand-built crypto"); "Accept the risk and document it". The option chosen, and the owner's answer, word for word:

  > Add the key fingerprint

  It matches this entry's first option and recommendation.
- **Applied:** D-049: the envelope carries a 32-byte SHAKE256 key commitment under its own KDF label, checked in constant time before decrypting; specified in E0.9, built in E1.6. The `zaru::aead` documentation points to D-049. E1.4 itself changes no code. Which label, and the rule that the commitment must not make an offline key guess cheaper than the AEAD, are for E0.9 (the label registry is the open E1.4-2 sub-question).

### E1.4-5 — Interim Argon2id floor and ceiling until E0.9: confirm or replace
- **Date:** 2026-12-10
- **Stop condition:** 1 (a security and UX trade-off: parameter values). From the E1.4 second review (S2, N6) and red-team check 1 (S2).
- **Question:** D-045 says no option offered may go below the security floor, and E0.9 sets the Argon2id numbers. Until then the branch had no check at all: any value the library accepts worked, for example 64 KiB and one pass, and there was no upper limit, so parameters read from a file an attacker hands over (such as a recovery kit) could make a device try to use terabytes of memory. As instructed by the integrator, E1.4 now enforces interim bounds, marked in the code as an agent default and not an owner number:
  - **Floor:** RFC 9106 §4's second recommended option: at least 64 MiB of memory, at least 3 passes, a salt of at least 16 bytes (128 bits) and an output of at least 32 bytes (256 bits).
  - **Ceiling:** at most 2 GiB of memory (the memory of RFC 9106 §4's first recommended option), at most 16 passes, and 1 to 16 lanes. Fewer lanes than the RFC's 4 is allowed: the lane count changes how the work can be split, not how much work there is.
  - The parameter type now has private fields and a checked constructor, so no code can build values outside the bounds.
- Does the owner accept these as the interim bounds until E0.9 sets the D-045 numbers, or set other ones now?
- **Blocks:** nothing today: no SDK exposes Argon2id before E1.7a. E0.9 replaces the numbers; the checked constructor must stay.
- **Options:**
  - **Accept the interim bounds.** Pro: RFC-backed, safe on phones with 64 MiB to spare; the ceiling stops memory exhaustion. Con: the 3-pass floor refuses RFC 9106's first option (2 GiB, 1 pass), which is stronger on memory; and 2 GiB may be more than some phones can give. E0.9 must weigh both.
  - **Set different numbers now.** Pro: the owner's numbers from the start. Con: decided before E0.9's device benchmarks.
  - **No interim bounds (keep the type private until E0.9).** Pro: no numbers chosen by an agent. Con: the type cannot be tested through its public API until E0.9.
- **Recommendation:** accept the interim bounds; E0.9 sets the final floor and ceiling after the device benchmarks (ADR-0079).
- **Answer (2026-12-10, card HAG-81, asked 2026-12-10T02:55:22.886Z, answered 2026-12-10T05:23:08.909Z):** recorded in [ADR-0079](adr/0079-crypto-library-selection.md), "E1.4 follow-up (card HAG-81)". The question as the card asked it, word for word:

  > **Approve temporary limits for password hashing, and one extra library pulled in indirectly?**
  >
  > - Limits until the spec (E0.9) sets final numbers after phone tests: at least 64 MiB memory and 3 passes (from the RFC 9106 standard), at most 2 GiB and 16 passes, so a malicious file cannot exhaust a phone.
  > - `libc` 0.2.191 arrives through `cpufeatures` on Android/Linux ARM; it is the standard system-call library, no known vulnerabilities.

  The options as the card showed them: "Approve both" (the card's recommended option), "Approve the limits only", "Explain first". The option chosen, and the owner's answer, word for word:

  > Approve both

  It matches this entry's first option ("Accept the interim bounds") and E1.4-3's `libc` addition.
- **Applied:** `zaru::kdf` keeps the interim bounds (floor 64 MiB, 3 passes, salt 16 bytes, output 32 bytes; ceiling 2 GiB, 16 passes, 1 to 16 lanes); the code comments now call them owner-approved interim bounds instead of an agent default. The card did not spell out the salt, output and lane bounds; reading "Approve both" as accepting the entry's full list is an agent reading. E0.9 replaces the numbers; the checked constructor stays.
