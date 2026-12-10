# H5 · Book external audits

Owner task H5: book external audits early, with a ZK-circuit firm and a crypto/protocol firm. Needed by week 1: the audit itself (E10.2 ★) runs before M3. It is the longest lead item on the critical path.

E10.2 scope (plan): core, circuits, protocol spec, and the identity, vault and PIR services. The audits depend on E1.8, E2.3, E2.4, E2.5, E5.3, E6.3, E7.2 and E13.3, so the code doesn't exist yet. **Booking now means reserving the firms' calendar slots**, not starting work.

Prepared 2026-12-09 by an agent from public pages (URLs inline). Nobody was contacted.

## Shortlist A · ZK-circuit audit firms (STARK evidence)

| Firm | Public STARK evidence | Publishes reports | Engagement page |
|---|---|---|---|
| **zkSecurity** | Stwo-Cairo STARK verifier, StarkWare, Aug 2025: https://reports.zksecurity.xyz/reports/starkware-stwo-cairo ; OpenVM 2.0 STARK backend incl. recursive verifier, Jun 2026: https://reports.zksecurity.xyz/reports/openvm/ | Yes: https://reports.zksecurity.xyz | https://www.zksecurity.xyz/contact.html |
| **Least Authority** | Polygon Plonky3, 2024: https://leastauthority.com/wp-content/uploads/2024/11/Updated_071124_Polygon_Plonky3_Final_Audit_Report.pdf ; Polygon Starky and zkEVM kernel, 2024: https://leastauthority.com/wp-content/uploads/2024/08/Least-Authority-Polygon-Starky-zkEVM-Kernel-Updated-Final-Audit-Report-1.pdf | Yes: https://leastauthority.com/security-consulting/published-audits/ | https://leastauthority.com/security-consulting/#RFP |
| **Veridise** | RISC Zero zkVM recursion circuits, 2024, 96 person-weeks: https://veridise.com/wp-content/uploads/2025/04/VAR-Risc0-241028-Round2-V4.pdf ; more RISC Zero reports: https://veridise.com/audits-archive/company/risc-zero/ | Yes: https://veridise.com/audits-archive/ | https://veridise.com/request-audit/ |
| **Trail of Bits** | StarkEx diff review, 2025: https://github.com/trailofbits/publications/blob/master/reviews/2025-08-starkware-starkex-diff-review-securityreview.pdf ; Miden library audit described at https://blog.trailofbits.com/2026/09/18/auditing-in-the-age-of-good-enough-ai/ (no report linked) | Yes: https://github.com/trailofbits/publications | https://www.trailofbits.com/contact/ |
| Nethermind Security | ZK audit page lists zkVM audits: https://www.nethermind.io/zk-audits-and-zero-knowledge-security . No STARK-prover report found | Partly | https://www.nethermind.io/contact-us |
| Cantina; Zellic | The SP1 STARK-verifier advisory says the code "was audited twice, once as a part of the audit by KALOS and once by Cantina for v1.0.0" (https://osv.dev/vulnerability/GHSA-c873-wfhp-wx5m). Zellic is not named there, and no other source was checked (UNVERIFIED). The Cantina–Spearbit link is also UNVERIFIED. Reports not retrieved | UNVERIFIED | not checked |

## Shortlist B · Crypto library and protocol audit firms (PQ and Rust evidence)

| Firm | Public evidence | Publishes reports | Engagement page |
|---|---|---|---|
| **Trail of Bits** | liboqs review, published Apr 2025: https://github.com/trailofbits/publications/blob/master/reviews/2025-04-quantum-open-safe-liboqs-securityreview.pdf (confirmed at https://openquantumsafe.org/liboqs/security.html); ML-DSA and XMSS library, 2026: https://github.com/trailofbits/publications/blob/master/reviews/2026-07-thequantumresistantledger-go-qrlliblibrarysecurityreview.pdf ; wrote RustCrypto's SLH-DSA: https://blog.trailofbits.com/2024/08/15/we-wrote-the-code-and-the-code-won/ | Yes | https://www.trailofbits.com/contact/ |
| **Quarkslab** | HQC implementation bugs incl. CVE-2024-54137: https://blog.quarkslab.com/finding-bugs-in-implementations-of-hqc-the-fifth-post-quantum-standard.html | Blogs; client reports UNVERIFIED | https://content.quarkslab.com/talk-to-our-experts-blog |
| **Symbolic Software** | ML-KEM/ML-DSA conformance suite: https://github.com/symbolicsoft/crucible ; audit of pq-rerand, a Rust post-quantum encryption library, with two High findings, Nov 2026: https://symbolic.software/blog/2026-11-30-massa-audit/ | Yes | https://symbolic.software/ |
| **Cure53** | Noble crypto libraries, 2024: https://cure53.de/audit-report_noble-crypto-libs.pdf ; Rust crypto_box, 2022: https://cure53.de/pentest-report_rust-libs_2022.pdf . No PQ-titled report | When the client asks | https://cure53.de/#contact |
| **X41 D-Sec** | Hash-based XMSS chain review, 2018: https://raw.githubusercontent.com/theQRL/audits/master/X41-theQRL-Review-2018-Final-Report.pdf ; QUIC libraries for OSTIF, 2025: https://www.x41-dsec.de/static/reports/X41-OSTIF-NG-2025-Audit-Report-Public.pdf | Yes: https://www.x41-dsec.de/references/ | https://www.x41-dsec.de/contact/ |
| NCC Group Cryptography Services | PQ research (https://www.nccgroup.com/research/bat-a-fast-and-small-key-encapsulation-mechanism/); no public ML-KEM/ML-DSA audit report found | Yes: https://research.nccgroup.com/category/public-reports/ | https://www.nccgroup.com/contact-us/ |

**Gap:** no public third-party audit of any OHTTP, Classic McEliece or SLH-DSA implementation was found. Whoever is chosen will be doing partly new work. *Note, 2026-12-10: Classic McEliece is no longer built (D-007 as changed on HAG-18); no HQC-5 library is audited either (ADR-0079).*

## First message (ready to send; one per firm, fill the brackets)

> Subject: Audit booking enquiry: [STARK circuits and prover | post-quantum crypto library and protocol], window [month–month 2027]
>
> Hello [team],
>
> I'm the owner of Zaru, an open-source project (Apache-2.0 core, AGPL-3.0 services) for anonymous sign-in and end-to-end encrypted storage that relies on no number theory. We'd like to book an external audit well in advance and would value your team because of [specific report from the shortlist].
>
> Planned scope:
> - [ZK firm: STARK circuits with Keccak/SHAKE256 commitments (membership with a SHAKE256-512 Merkle tree, revocation non-membership, rate-limit nullifiers), the verifier library, and soundness parameters set to at least 128 bits of proven soundness]
> - [Crypto/protocol firm: a Rust crypto core wrapping ML-KEM-1024 + HQC-5 (SHAKE256 combiner; D-007 as changed on HAG-18, Classic McEliece registered and not built), SLH-DSA-SHAKE-256s, ML-DSA-87, AES-256-GCM-SIV and Argon2id; OHTTP with post-quantum HPKE; the protocol specification; and the identity, vault and PIR services]
>
> The code is being written now; we expect it to be ready for audit around [date]. Could you tell me:
> - your earliest available windows and how far ahead you book;
> - the typical effort for a scope like this, and your pricing model;
> - whether you publish reports, and your fix-review process;
> - any conflicts of interest?
>
> [Owner choice: whether to offer documents before booking, and on what terms. Not decided: you have not chosen to share documents before H6/H12 (H6 keeps the repo private), and an NDA is a commitment. Possible lines: "I can share our architecture and decision log under NDA." / "I can share our architecture and decision log once we have agreed terms." / leave this out.]
>
> Thanks,
> [owner]

The audit window depends on when the dependent tasks finish, so the dates are left for you to fill. Agents can propose a date from the plan once E2.1 and E0.9 give sizes.

## Review package outline (sent when the audit starts)

1. **Cover note:**
   - exact commit hashes and paths in scope;
   - out-of-scope list;
   - threat model summary;
   - contact channel (owner relays, H11);
   - severity scale and fix-review terms.
2. **Docs:**
   - `docs/decisions.md`;
   - `docs/architecture.md`;
   - `docs/spec/` (E0.9);
   - all ★ ADRs (E1.1, E2.1, E11.1 and the OP-1 to OP-7 resolutions).
3. **Build and test guide:**
   - reproducible build;
   - the emulator (`docker run zaruknowledge/emulator`);
   - known-answer and test vectors (E1.8);
   - fuzzers.
4. **Assurance already done:**
   - formal model results (E10.1);
   - red-team suites and every past break with its regression test (E13);
   - the D-048 review records (they replace consultant sign-offs, HAG-82).
5. **Focus questions:**
   - ZK firm: under-constrained circuits, Fiat–Shamir transcript completeness, soundness parameters against proven bounds.
   - Crypto firm: combiner binding, constant-time behaviour, nonce and suite misuse, downgrade, OHTTP key pinning, and the server never logging identifiers or IPs.
6. **Known issues and open findings**, listed honestly, so audit time is not spent rediscovering them.

## What this pack leaves out (and why)

- **Whether audit reports will be published.** D-022 says open source everything, but it doesn't cover audit reports. Firms ask this up front. Raised as **H5-1**.
- **Whether one firm may both consult and audit.** Raised as **H4-1** (see H4).
- **Whether the first message offers documents** (with or without an NDA). Yours to choose; bracketed in the message.

## Decision for the owner

**Decision: which firms to ask for audit windows.**

| Option | Pros | Cons |
|---|---|---|
| **ZK: zkSecurity and Veridise. Crypto/protocol: Trail of Bits and Quarkslab. Ask all four now; book one per area** | Each has public work closest to our stack: STARK verifiers and recursion; liboqs, ML-DSA and SLH-DSA, HQC. Two per area protects against a long wait at any one firm | Four enquiries for you to send and track |
| One firm for both areas (Trail of Bits has STARK and PQ evidence) | One contract and one report; simpler | One team's blind spots cover everything; contradicts the plan's "a ZK-circuit firm and a crypto/protocol firm" |
| Least Authority for ZK and NCC Group for crypto | Long audit histories; Least Authority audited Plonky3, a likely proving-stack candidate (E2.1) | NCC has no public PQ audit report; E2.1 has not chosen a stack yet |

**Recommendation: ask all four now and book one per area.** Lead time is the risk the plan names for H5, so parallel enquiries are the fastest way to a confirmed window. This does not assume an answer to **H4-1** (may one firm both consult and audit?). Both cases:
- **If H4-1 allows one firm to do both** (with or without separate teams): ask all four as above, whatever you choose in H4.
- **If H4-1 requires strict separation:** leave out any firm you retain under H4. zkSecurity is on the H4 shortlist and in the H4 recommendation; if you retain it there, Veridise is the remaining recommended ZK firm. Trail of Bits is in H4 option 2; if you retain it there, Quarkslab is the remaining recommended crypto/protocol firm. Either way that area loses the two-firm protection described above.
