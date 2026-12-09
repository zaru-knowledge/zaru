# ADR-0013: Private reads use PIR; writes are anonymous and append-only

- **Status:** Accepted. This is binding decision D-013.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-013. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-013 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-013, word for word:

> D-002 requires it.

## Decision

D-013, word for word:

> **Private reads use PIR** (lattice-based, YPIR/SimplePIR family) and are part of the MVP. Writes are append-only to client-derived random addresses, authorized by anonymous rate-limit proofs. ORAM is post-MVP.

## Consequences

Each line is traced to the docs; none adds a decision.

- The PIR service answers private reads over the vault and over Merkle-path tables (`architecture.md`, Components). The scheme and its cost are chosen by the E11.1 spike ADR; the service is E11.2; vault reads are E6.3.
- Sharding the store shrinks the anonymity set to one shard: open problem OP-4.
- Writes carry a STARK rate-limit proof with a per-epoch slot nullifier (E2.4; E6.1). Anonymous quotas and deletion are open problem OP-5.
- ORAM is task E11.3, post-MVP.
- The write, read, query and sync flows are in [ADR-0035](0035-vault-design.md).
