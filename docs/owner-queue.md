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

## Answered

_None._
