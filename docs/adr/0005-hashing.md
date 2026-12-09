# ADR-0005: Hashing: SHAKE256

- **Status:** Accepted. This is binding decision D-005.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-005. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-005 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-005, word for word:

> SHA-3/Keccak uses no number theory and has had 15+ years of public analysis. 512-bit outputs give 256-bit classical collision resistance.

## Decision

D-005, word for word:

> **Hashing: SHAKE256 (FIPS 202),** with 512-bit outputs for long-lived commitments and Merkle trees. Speed is not a criterion.

## Consequences

Each line is traced to the docs; none adds a decision.

- The membership leaf is `C = SHAKE256-512("leaf" ‖ s_d ‖ r)` (`architecture.md`, Sign-in; E2.2).
- KDFs are built on SHAKE256 ([ADR-0009](0009-symmetric-encryption.md); E1.4). Pseudonyms, nullifiers, revocation tags and record addresses are SHAKE256 outputs (`architecture.md`, Sign-in, Vault, Open protocol problems).
- STARK commitments use Keccak ([ADR-0006](0006-zero-knowledge-proofs.md)), which sets the proving cost on phones and in browsers (OP-6; benchmarked in E2.1).
- The library and version are pinned in the E1.1 ADR.
- D-005 gives 512-bit outputs "for long-lived commitments and Merkle trees". `architecture.md` (Cryptographic baseline) gives "512-bit outputs for long-lived values" in the row for hash, commitments, Merkle trees and KDF. The two wordings differ. Neither says which of the pseudonym, nullifier, revocation-tag and address outputs count as long-lived, or how long each is ([docs/threat-model.md](../threat-model.md), findings F-17 and F-26).
