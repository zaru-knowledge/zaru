# H4 · Retain cryptography consultants

**Status, 2026-12-10: not used for now.** On HAG-82 the owner chose no consultants for now and the D-048 review in their place, with an outside audit (H5) kept before production launch. This pack is kept as reference.

Owner task H4: retain at least one ZK/STARK specialist and one post-quantum (PQ) or protocol specialist (D-023). Needed by week 2: they review E0.9, the protocol spec, every ★ ADR and the audit responses.

Prepared 2026-12-09 by an agent from public pages (URLs inline). Nobody was contacted. "Consulting availability" means a public page shows the firm or person takes outside work; where no such page was found, it says so.

## Two findings to read first

1. **The German federal cyber-security agency (BSI) now advises against Classic McEliece in new designs.**
   **What BSI wrote** (notes dated 29 Sep 2026; quotes are exact):
   - Classic McEliece "should currently no longer be used in new developments or when planning new cryptographic applications". For key agreement it advises "FrodoKEM, ML-KEM or HQC (once the corresponding standard has been published)".
   - Among the recent papers it lists, BSI reports that [Wei26] (https://eprint.iacr.org/2026/1984) stated key recovery at "between 2^99 and 2^102 operations" for the parameter sets TR-02102-1 recommends. BSI's own target is "the security level of at least 120 bits recommended in TR-02102". BSI adds that "the most recent publications in particular have not yet completed a full peer-review process", and that "So far, the results do not enable a practical attack on Classic McEliece with the parameter sets recommended in TR-02102-1".
   - **Not from BSI:** The cited paper was revised after those notes: its eprint page shows "2026-09-11: received" and "2026-10-06: last of 5 revisions" (read 2026-12-09, version 0.5). Its current abstract says (exact; exponents written as 2^n): "First, we lower the cost of a run to 2^89 to 2^98 bit operations. If every operation is charged for the memory that it addresses, at square-root cost, a run costs 2^107 to 2^117. This is our best estimate, and it is below the cost of generic decoding with free memory. The Classic McEliece security guide charges every operation for the whole memory. Under that rule a run costs 2^117 to 2^128, against 2^159 to 2^316 for generic decoding." On key recovery: "One rests on a theorem that we prove and needs 100 to 1400 runs. The other builds on the key recovery of GIJS26 and needs a single run." And: "None of this is close to practical, and a run at full size cannot be tested." Source: https://eprint.iacr.org/2026/1984
   - On hybrids, BSI describes McEliece combined "with a further key negotiated using a classical scheme" and says: "At present, such a hybrid combination with Classic McEliece therefore still provides at least the security of the classical scheme."
   - "The recommendation on Classic McEliece will be revised in the next version of TR-02102-1 ... This version is expected to be published in early 2027."
   - **This pack's own reading (not BSI's words):** D-007 pairs McEliece with ML-KEM-1024, a post-quantum scheme, not with a classical one, so BSI's hybrid sentence does not speak to D-007 directly. Whether the D-007 combiner keeps ML-KEM-1024's security if McEliece falls is a question for the PQ consultant, not something BSI stated.
   - Sources: https://www.bsi.bund.de/SharedDocs/Downloads/EN/BSI/Crypto/Notes_Classic_McEliece.pdf?__blob=publicationFile&v=2 and a secondary summary listing the cited papers: https://postquantum.com/security-pqc/classic-mceliece-key-recovery-bsi/
   - This bears on **D-007**, the hybrid ML-KEM-1024 plus Classic McEliece key exchange. Changing D-007 is yours alone (stop condition 3). Raised as **H4-2**; this pack takes no position.
2. **Conjectures behind some STARK parameter choices have been disproved.**
   - The "up-to-capacity" proximity-gap conjectures for FRI were refuted in 2025–26:
     - https://eprint.iacr.org/2025/2046
     - https://eprint.iacr.org/2026/782
     - https://eprint.iacr.org/2026/2424
   - For the deployed parameters studied, in all but one set the *provable* security of non-interactive FRI is "anywhere between 21- and 63-bits less secure than the conjectured security": https://eprint.iacr.org/2024/1161
   - D-006 already requires *proven* soundness of at least 128 bits, so this confirms the decision rather than conflicting with it. It is a first question for the ZK consultant.

## Shortlist A · ZK / STARK specialists

| Candidate | Public evidence | Consulting availability |
|---|---|---|
| **zkSecurity** | Co-authored a round-by-round soundness proof of FRI (https://eprint.iacr.org/2025/1993) and formalized it in Lean (https://blog.zksecurity.xyz/posts/simple-rbr-fri/). STARK audits: Stwo-Cairo verifier, 2025 (https://reports.zksecurity.xyz/reports/starkware-stwo-cairo); OpenVM STARK backend, 2026 (https://reports.zksecurity.xyz/reports/openvm/) | Yes, a security firm: https://www.zksecurity.xyz/contact.html |
| **Nethermind (Research and Security)** | Its researchers wrote "Fiat-Shamir Security of FRI and Related SNARKs", ASIACRYPT 2023 (https://eprint.iacr.org/2023/1071), and co-wrote 2025/1993 | Yes, ZK audit services: https://www.nethermind.io/zk-audits-and-zero-knowledge-security ; contact https://www.nethermind.io/contact-us |
| **Least Authority** | Audit of Plonky3, a STARK toolkit, 2024 (https://leastauthority.com/wp-content/uploads/2024/11/Updated_071124_Polygon_Plonky3_Final_Audit_Report.pdf); STARK posts (https://leastauthority.com/blog/tag/stark/) | Yes: https://leastauthority.com/security-consulting/#RFP |
| **Veridise** | Formal-methods circuit tools; RISC Zero recursive-STARK audit, 2024 (https://veridise.com/wp-content/uploads/2025/04/VAR-Risc0-241028-Round2-V4.pdf) | Yes: https://veridise.com/request-audit/ |
| **Trail of Bits** | "Weak Fiat-Shamir" attacks paper, IEEE S&P 2023 (https://github.com/trailofbits/publications/blob/master/papers/weakfs_ieee_s&p_2023.pdf) | Yes: https://www.trailofbits.com/contact/ |
| Academic authors of the FRI soundness papers above (2024/1161, 2025/2046) | Papers as linked | **Unverified**: no page found showing they take consulting work |

## Shortlist B · Post-quantum and protocol specialists

| Candidate | Public evidence | Consulting availability |
|---|---|---|
| **PQShield** | Staff publications on KEMTLS, Signal handshake security and an ML-KEM evaluation for CRYPTREC: https://pqshield.com/publications/bundled-authenticated-key-exchange-a-concrete-treatment-of-signals-handshake-protocol-and-post-quantum-security/ and https://pqshield.com/wp-content/uploads/2026/03/cryptrec-ex-3502-2025.pdf | Yes, UK NCSC-assured consultancy: https://pqshield.com/ncsc-assured-cyber-security-consultancy/ . No page found offering protocol review as a service (unverified) |
| **Trail of Bits (cryptography team)** | liboqs review (https://github.com/trailofbits/publications/blob/master/reviews/2025-04-quantum-open-safe-liboqs-securityreview.pdf); ML-DSA library review, 2026 (https://github.com/trailofbits/publications/blob/master/reviews/2026-07-thequantumresistantledger-go-qrlliblibrarysecurityreview.pdf); "automated protocol verification" listed as a service | Yes: https://www.trailofbits.com/services/cryptography/ |
| **Symbolic Software** | Verifpal protocol verifier; ML-KEM/ML-DSA conformance suite (https://github.com/symbolicsoft/crucible); audit of a Rust post-quantum encryption library (pq-rerand), Nov 2026 (https://symbolic.software/blog/2026-11-30-massa-audit/) | Yes: https://symbolic.software/ |
| **Quarkslab** | Found HQC implementation bugs, including CVE-2024-54137 (https://blog.quarkslab.com/finding-bugs-in-implementations-of-hqc-the-fifth-post-quantum-standard.html); Signal PQ ratchet analysis | Yes: https://content.quarkslab.com/talk-to-our-experts-blog |
| **pereq (formerly Cryspen)** | ProVerif/CryptoVerif analysis of PQXDH (https://pereq.eu/blog/pqxdh/) and Signal's PQ ratchet (https://pereq.eu/blog/signal-spqr-verification/) | **Unverified**: the site lists products only. Contact https://pereq.eu/contact/ |
| Authors of the X-Wing hybrid KEM combiner paper (https://eprint.iacr.org/2024/039) | Paper as linked; directly relevant to the D-007 combiner | **Unverified** |

## First message (ready to send; one per candidate, fill the brackets)

> Subject: Retainer enquiry: [ZK/STARK soundness | post-quantum protocol] review for an open-source project
>
> Hello [name / team],
>
> I'm the sole owner of Zaru, an open-source project (Apache-2.0 core, AGPL-3.0 services) building anonymous sign-in and end-to-end encrypted storage with no reliance on number theory. Briefly:
> - proofs are STARKs with Keccak/SHAKE256 commitments at at least 128 bits of proven (not conjectured) soundness;
> - key exchange is hybrid ML-KEM-1024 plus Classic McEliece with a SHAKE256 combiner;
> - signatures are SLH-DSA-SHAKE-256s and ML-DSA-87;
> - all traffic runs over OHTTP with post-quantum HPKE.
>
> [Owner choice: whether to tell outsiders who does the engineering. If yes: "Engineering is done by AI agents under strict rules;" If no: leave this out.] I'm looking to retain independent human experts to review the protocol design. [Your work on <specific paper or audit from the shortlist>] is why I'm writing to you.
>
> The first deliverable to review is the protocol specification (enrollment, anonymous sign-in, pairing, recovery, revocation), together with design records on seven open problems. After that we'd like ongoing review of high-risk design decisions and of our responses to external audits.
>
> Could you let me know:
> - whether you take retainer or advisory engagements of this kind;
> - who would be involved;
> - your rates and availability from [month];
> - any conflicts of interest?
>
> [Owner choice: whether to offer documents before engagement, and on what terms. Not decided: you have not chosen to share documents before H6/H12 (H6 keeps the repo private), and an NDA is a commitment. Possible lines: "I can share our architecture and decision log under NDA." / "I can share our architecture and decision log once we have agreed terms." / leave this out.]
>
> Thanks,
> [owner]

Agents will tailor the bracketed parts for each candidate once you pick whom to approach.

## Review package outline (for the consultant, after engagement)

1. **Cover note:** scope, questions, deadline, how to send findings (relayed by the owner as issues, H11).
2. **Binding decisions:** `docs/decisions.md`, D-001 to D-028.
3. **Architecture and threat model:** `docs/architecture.md` and the E0.6 threat model.
4. **Protocol spec:** `docs/spec/` (E0.9) and the ADRs for OP-1 to OP-7.
5. **Library selection** (E1.1 ADR) and the STARK proving-stack spike (E2.1 ADR) with soundness parameters.
6. **Specific questions:**
   - ZK: which soundness bounds are proven for the chosen field, blowup and query count, in light of the 2025–26 refutations?
   - ZK: are the circuits fully constrained?
   - PQ: is the KEM combiner sound (both secrets and ciphertexts bound)?
   - PQ: should D-007 change in light of the BSI note (H4-2)?
   - Protocol: does the formal-model scope (E10.1) cover the guarantees?
   - App delivery: what more can be done for app delivery? Zaru does not vouch for app code as delivered by app stores, registries and operating systems (D-031, approved, stays for now); the developer build verifies SDK files against the release log (E10.5). What could harden delivery beyond that build check? The owner's answer that adds this question is recorded in [ADR-0078](../adr/0078-no-web-release-until-signed-bundles.md).
7. **Out of scope** for consultants: code audits, which are H5.

## What this pack leaves out (and why)

- **Whether a firm may both consult (H4) and audit (H5).** Several firms appear on both lists. The docs require "independent" reviews but don't say whether the same firm can do both. Raised as **H4-1**.
- **Whether to revisit Classic McEliece in D-007.** A binding decision. Raised as **H4-2**.
- **What the first message discloses.** Whether to say who does the engineering, and whether to offer documents (with or without an NDA), are yours to choose; they are bracketed in the message.

## Decision for the owner

**Decision: whom to approach first for the two consultant roles.**

| Option | Pros | Cons |
|---|---|---|
| **ZK: zkSecurity. PQ/protocol: PQShield** | Each has the most directly relevant public work: FRI soundness proofs and STARK audits; KEMTLS and Signal handshake analysis | PQShield does not explicitly list protocol review as a service; it may decline. zkSecurity is also row 1 of H5 Shortlist A and in the H5 recommendation; if H4-1 is answered "strict separation", retaining it here removes it from the H5 ZK audit |
| ZK: Nethermind. PQ/protocol: Trail of Bits | Large teams; Trail of Bits explicitly offers protocol verification | Trail of Bits and Nethermind are also on the H5 shortlists, and Trail of Bits is in the H5 recommendation; if H4-1 is answered "strict separation", retaining either here removes it from H5 |
| Approach two or three per role in parallel and choose on the replies | Fastest path to a signed retainer; compares rates and availability | More messages for you to send and track (H11) |

**Recommendation: approach two per role in parallel**, zkSecurity and Nethermind for ZK, PQShield and Symbolic Software for PQ/protocol. E0.9 can't start until a consultant is in place, so parallel enquiries cut the lead time. These four have public work closest to D-006 and D-007. Final choice once replies come in.

This recommendation does not assume an answer to **H4-1** (may one firm both consult and audit?). Both cases:
- **If H4-1 allows one firm to do both** (with or without separate teams): no conflict. Any of these four can be retained here and still be booked for H5.
- **If H4-1 requires strict separation:** every firm retained here drops out of H5. Of these four, zkSecurity (H5 Shortlist A and the H5 ZK recommendation), Nethermind (H5 Shortlist A) and Symbolic Software (H5 Shortlist B) are on H5 lists; PQShield is not. Retaining zkSecurity here leaves Veridise as the only recommended H5 ZK firm (see H5). Answering H4-1 before sending enquiries lets you choose with this in view.
