# ADR-0012: Two integration modes: strict and compatibility

- **Status:** Accepted. This is binding decision D-012.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-012. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-012 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-012, word for word:

> Keeps "no backend code" possible while being honest that it fails D-004.

## Decision

D-012, word for word:

> **Two integration modes.** *Strict (default):* the app's backend issues a challenge and verifies the STARK itself with the Zaru server SDK. Zaru isn't contacted and learns nothing. *Compatibility:* Zaru issues a standard ES256 compact JWT plus a detached ML-DSA-87 signature. It is documented as "classical security only" and leaks per D-003(1).

## Consequences

Each line is traced to the docs; none adds a decision.

- Both flows are in `architecture.md` (Sign-in) and [ADR-0034](0034-sign-in-design.md). The proof statement is the same in both modes.
- Strict mode needs the server SDKs ([ADR-0017](0017-server-sdks.md); E12.3) and the strict protocol (E5.3). Compatibility mode needs the compat sign-in (E5.2) and the OIDC provider (E5.4).
- The mode is set in `Zaru.init()` (E8.3).
- The compatibility token is valid for 15 minutes and carries `sub = P` (`architecture.md`, Sign-in).
- If the identity service is fully breached, the attacker can mint compatibility tokens for apps that trust that mode (`architecture.md`, What each component learns).
- "Compat mode mistaken for full security" is a key risk in the plan. The mitigation is the label and strict as the default (E5.4, E9.5).
