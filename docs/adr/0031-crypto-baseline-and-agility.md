# ADR-0031: Cryptographic baseline and crypto agility

- **Status:** Proposed. Records `architecture.md` as edited on 2026-12-09 to match the owner's answers (docs sync 1 and docs sync 2). It becomes Accepted when the pull request that adds it has merged and the consultants have reviewed it ([ADR-0054](0054-status-of-restating-adrs.md)). *Note, 2026-12-10: consultant review is replaced by the D-048 review (HAG-82); read "the consultants" here as that review.* `architecture.md` binds meanwhile.
- **Date:** 2026-12-08; re-synced 2026-12-09 (docs sync 2)
- **Source:** [docs/architecture.md](../architecture.md), Cryptographic baseline. Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right, except where a later owner answer, recorded in an Accepted ADR, changes the section. There neither text simply wins: until `architecture.md` is edited, a task touching that point stops and asks the owner (`CLAUDE.md`, stop condition 10).

- **Folded in by the re-sync:** [ADR-0046](0046-rsa-and-elliptic-curves-banned-outright.md) (banned outright), [ADR-0076](0076-no-elliptic-curve-signatures-anywhere.md) (no ES256 token; TLS is the only classical piece), [ADR-0059](0059-security-levels-count-against-d-004-attacker.md) (the floor), HAG-67 Q2 (SLH-DSA as the one signature, D-008) and the owner's swappable-algorithm rule (D-044). These answers are now part of the Decision below.

## Context

D-005 to D-009 choose the hash, proof system, key exchange, signatures and symmetric cipher ([ADR-0005](0005-hashing.md) to [ADR-0009](0009-symmetric-encryption.md)). The architecture adds the remaining functions, the banned list, the security floor and a way to change suites later.

## Decision

| Function | Primitive | Standard | Number-theory free? |
|---|---|---|---|
| Hash, commitments, Merkle trees, KDF | SHAKE256, 512-bit outputs for long-lived values (conflict with D-005 open: ADR-0072, owner-queue E0.6-26 (b)) | FIPS 202 | Yes |
| Zero-knowledge proofs | STARK with Keccak commitments; ≥128-bit proven soundness | Transparent, no trusted setup | Yes (hashes + Reed–Solomon proximity) |
| Key exchange | ML-KEM-1024 + HQC-5, SHAKE256 combiner, one hybrid id (D-007 as changed on HAG-18; wording pending owner approval); Classic McEliece registered, not built | FIPS 203; FIPS 207 (not final; the HQC half waits for it) | Yes |
| Signatures (every one Zaru makes, and log witnesses) | SLH-DSA-SHAKE-256s only (D-008). ML-DSA-87 keeps a registered algorithm id and is not built | FIPS 205 | Yes (hash only) |
| Symmetric encryption | AES-256-GCM-SIV | RFC 8452 | Yes |
| Passphrase hardening (kit only) | Argon2id | RFC 9106 | Yes |
| Private reads | LWE-based PIR (YPIR / SimplePIR family) | Research, production-tested | Yes |
| OHTTP encapsulation | HPKE with the hybrid KEM above | RFC 9458 + custom KEM | Yes |

**Banned:** RSA, finite-field and elliptic-curve DH/DSA, even as an extra layer (ADR-0046, ADR-0076), pairings, Groth16, KZG, BBS+, and any trusted-setup ceremony. One classical piece remains, and it is not load-bearing: TLS (hygiene only, D-010).

**Crypto agility:** one algorithm per job, behind an algorithm id, so another can be added or swapped later (D-044; registry in E1.5). Every ciphertext, proof and key carries a suite ID. Clients reject any suite missing from the SLH-DSA-signed policy list published in the transparency log.

**Security floor:** every stated level counts against the D-004 attacker (D-036). Developers choose among options per use case, but every option the SDK offers meets the floor; weaker ones are never offered (D-045).

**Sizes, accepted per D-026:**
- HQC-5 public keys are 7,237 bytes; ciphertexts are 14,421 bytes (HQC specification v5.1, Table 9; provisional until FIPS 207 is final; D-007 as changed on HAG-18; wording pending owner approval).
- SLH-DSA-256s signatures are ~30 KB.
- STARK proofs are expected at 0.2–1 MB.

## Consequences

- Suite IDs, the algorithm-id registry, the signed policy list and downgrade rejection are E1.5. The envelope format carries the suite ID (E1.5, E1.6).
- The libraries, versions and constant-time evidence are pinned in the E1.1 ADR ([ADR-0079](0079-crypto-library-selection.md)). Primitives are wrapped, never hand-rolled (`CLAUDE.md`, Non-negotiables).
- The PIR scheme is chosen by the E11.1 spike ADR.
- Suites can be rotated through the signed policy list if lattice or code cryptanalysis advances (`architecture.md`, Residual risks).
- The hash row keeps `architecture.md`'s wording and marks its conflict with D-005 as open: [ADR-0072](0072-hash-output-lengths-best-security-developer-choice.md) leaves the lengths to E0.9's table (owner-queue E0.6-26 (b)).
- The signature row rests on D-008, approved on HAG-79.
