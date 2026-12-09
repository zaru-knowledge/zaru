# ADR-0006: Zero-knowledge proofs: Keccak-committed STARKs

- **Status:** Accepted. This is binding decision D-006.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-006. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-006 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-006, word for word:

> STARK soundness rests on hashes and coding theory only.

## Decision

D-006, word for word:

> **ZK proofs: STARKs whose commitments use Keccak/SHAKE256,** with parameters set to *proven* (not conjectured) soundness of at least 128 bits. Pairing-based SNARKs (Groth16, KZG-PLONK) and BBS+ are banned.

## Consequences

Each line is traced to the docs; none adds a decision.

- The proving stack is chosen by the E2.1 spike, which produces an ADR with proof size, proving time and memory per platform. The plan names Plonky3 with keccak-air and Winterfell with SHA-3 as examples.
- There is no trusted setup (`architecture.md`, Cryptographic baseline).
- Proofs are expected at 0.2–1 MB (`architecture.md`, Sizes).
- Proving time and memory on mid-range phones and in browser WASM is open problem OP-6, inside the latency budget of [ADR-0026](0026-sign-in-latency.md).
- The red team checks parameters against the proven bounds and looks for under-constrained circuits (E13.3).
