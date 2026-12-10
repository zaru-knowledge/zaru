# ADR-0026: Sign-in latency up to about 60 s is acceptable

- **Status:** Accepted. This is binding decision D-026.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-026. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-026 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-026, word for word:

> Owner: "speed is not an issue".

## Decision

D-026, word for word:

> **Sign-in latency up to about 60 s on mid-range phones is acceptable.** Proving runs in the background with progress shown. Speed never overrides D-005 to D-008.

## Consequences

Each line is traced to the docs; none adds a decision.

- The mobile and web prover runs in the background with progress events and must prove within this budget on reference devices (E2.6).
- Whether the budget can be met is open problem OP-6, measured in E2.1.
- The large sizes in `architecture.md` (Sizes) are accepted under this decision: ~1 MB McEliece public keys, ~30 KB SLH-DSA signatures, 0.2–1 MB STARK proofs. *Note, 2026-12-10: D-007 changed to HQC-5 on HAG-18 (wording pending owner approval); the largest key is now about 7 KB.*
- `CLAUDE.md` (Non-negotiables): speed never overrides security choices.
