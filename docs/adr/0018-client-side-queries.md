# ADR-0018: Vault queries run on the client

- **Status:** Accepted. This is binding decision D-018.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-018. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-018 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-018, word for word:

> Encrypted indexes leak access patterns.

## Decision

D-018, word for word:

> **Vault queries run on the client** (fetch, decrypt, filter). No encrypted or blind indexes.

## Consequences

Each line is traced to the docs; none adds a decision.

- Query is client-side only (`architecture.md`, Vault). It is built in E6.2 and exposed as `query()` in E8.6.
- Developers who expect server-side search and analytics will not get them. That is a listed product risk, met with client-side query and clear docs (`product.md`, Risks).
