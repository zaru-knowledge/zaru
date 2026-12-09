# ADR-0019: Key transparency: a real minimal log from M1

- **Status:** Accepted. This is binding decision D-019.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-019. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-019 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-019, word for word:

> A server that shows one user a unique tree root can deanonymize them (split-view attack).

## Decision

D-019, word for word:

> **Key transparency: a real minimal log from M1;** independent witnesses by M4. The log carries membership-tree roots, revocation roots, server keys, the policy list and release hashes. Clients refuse roots they can't prove consistent.

## Consequences

Each line is traced to the docs; none adds a decision.

- The log and the client checks are in `architecture.md` (Transparency and split-view defense) and [ADR-0038](0038-transparency-and-split-view-defence.md).
- The log service is E4.1, client verification is E4.2 ★, and the witness protocol is E4.3, which needs owner task H10.
- Until M4 there are no witnesses. Clients cross-check heads through two separate endpoints, and the red team attacks this directly (E13.4). The plan lists this as a key risk.
- Strict-mode backends verify proofs against a log-consistent root (E5.3). The CLI offers `zaru log verify` (E9.3).
