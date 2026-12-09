# ADR-0002: Full zero knowledge, both ways

- **Status:** Accepted. This is binding decision D-002.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-002. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-002 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-002, word for word:

> The core product promise.

## Decision

D-002, word for word:

> **Full zero knowledge, both ways.** The server must not learn who signed in, what they read or write, or whose data it is. Clients and outsiders can never read data they have no keys for.

## Consequences

Each line is traced to the docs; none adds a decision.

- `architecture.md` (Guarantees) turns this into five properties, each tested by the red team (E13): no server-side plaintext, no number-theory dependence, anonymous sign-in, private access, layer isolation.
- The mechanisms are STARK sign-in ([ADR-0034](0034-sign-in-design.md)), PIR reads and anonymous writes ([ADR-0013](0013-private-reads-and-anonymous-writes.md), [ADR-0035](0035-vault-design.md)), OHTTP ([ADR-0014](0014-oblivious-http.md)) and client-side encryption ([ADR-0009](0009-symmetric-encryption.md)).
- The accepted limits are in [ADR-0003](0003-accepted-limits.md). The non-goals are in [ADR-0030](0030-guarantees-limits-and-non-goals.md).
- `CLAUDE.md` (Non-negotiables) follows from it: the server must never learn identities or IP addresses, and never logs identifiers, pseudonyms, nullifiers, IPs or per-user timing.
- The formal model (E10.1) must prove authentication, secrecy and unlinkability for enrollment, sign-in, pairing and recovery.
- [docs/threat-model.md](../threat-model.md) maps each clause of this decision to the mechanism that upholds it and the open problem that still threatens it.
