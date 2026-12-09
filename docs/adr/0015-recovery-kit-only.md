# ADR-0015: Recovery: the printed kit is the only backup in the MVP

- **Status:** Accepted. This is binding decision D-015.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-015. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-015 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-015, word for word:

> Owner decision 2026-12-08.

## Decision

D-015, word for word:

> **Recovery: a printed recovery kit is the only backup in the MVP.** No guardians, no recovery operators. Losing every device and the kit means the account is lost, by design.

## Consequences

Each line is traced to the docs; none adds a decision.

- The kit encodes `k_id` and `k_data` and can optionally be encrypted under an Argon2id-hardened passphrase (`architecture.md`, Keys on the device; E7.1).
- The restore flow is in `architecture.md` (Recovery) and [ADR-0037](0037-recovery-flow.md), built in E7.2 ★.
- Guardians and recovery operators are post-MVP (E7.3, E7.4).
- The kit's power to revoke every device depends on open problem OP-1. What a holder of `k_id` can still do is open problem OP-3.
- "Users lose all devices and the kit" is a listed product risk. The mitigation is kit creation during onboarding, and reminders (`product.md`, Risks).
