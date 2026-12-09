# ADR-0003: Accepted limits of full zero knowledge

- **Status:** Accepted. This is binding decision D-003.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-003. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-003 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-003, word for word:

> Standard OIDC and relying-party semantics make these unavoidable. Owner accepted them on 2026-12-08.

## Decision

D-003, word for word:

> **Accepted limits of D-002.** (1) In OIDC compatibility mode the token issuer sees the per-app pseudonym, the app and the time. (2) The app a user signs into knows that user. (3) Abuse can only be rate-limited anonymously or banned per pseudonym, never blocked by identity.

## Consequences

Each line is traced to the docs; none adds a decision.

- Compatibility mode is labelled "classical security only" wherever it appears (`architecture.md`, Sign-in; E5.4; E9.5).
- `architecture.md` (What each component learns) bounds the leaks: the identity service learns `P` and the time in compatibility mode only, and an app backend learns its own users' sign-ins but not their activity in other apps.
- Abuse control is anonymous: rate-limit nullifiers inside STARKs (E2.4) and gateway limits and edge protection that need no identity (E15.6).
- [docs/threat-model.md](../threat-model.md) lists what could widen each limit.
