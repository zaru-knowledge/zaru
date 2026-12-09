# ADR-0010: Never trust TLS

- **Status:** Accepted. This is binding decision D-010.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-010. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-010 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-010, word for word:

> TLS certificates are RSA/ECDSA, so a man-in-the-middle is possible under D-004.

## Decision

D-010, word for word:

> **Never trust TLS.** Every request is end-to-end encrypted and authenticated at the app layer with Zaru keys, and server keys are pinned in the SDK and published in the transparency log. TLS stays only as hygiene.

## Consequences

Each line is traced to the docs; none adds a decision.

- The network attacker in `architecture.md` (Threat model) is an active man-in-the-middle with forged TLS certificates. The defences are app-layer end-to-end encryption, pinned server keys and the signed algorithm policy.
- Gateway keys are pinned and checked against the log (E14.1). Server keys are published in the log ([ADR-0019](0019-key-transparency.md); E4.1).
- `CLAUDE.md` (Non-negotiables): never rely on TLS for confidentiality or authentication.
- Web clients load code from a server. That is a listed residual risk; signed bundles come at M4 (E12.11).
- [docs/threat-model.md](../threat-model.md) records where the docs do not say how far this decision reaches (findings F-05, F-06, F-07 and F-14).
