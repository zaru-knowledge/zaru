# ADR-0004: Threat model: the number-theory breaker

- **Status:** Accepted. This is binding decision D-004.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-004. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-004 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-004, word for word:

> Owner requirement.

## Decision

D-004, word for word:

> **Threat model: an attacker with fast factoring and discrete log and unlimited memory.** That covers quantum computers and classical breakthroughs. Nothing load-bearing may rest on number theory (RSA, finite-field or elliptic-curve DH/DSA, pairings).

## Consequences

Each line is traced to the docs; none adds a decision.

- `architecture.md` (Cryptographic baseline) bans "RSA, finite-field and elliptic-curve DH/DSA as a sole protection, pairings, Groth16, KZG, BBS+, and any trusted-setup ceremony". Whether "as a sole protection" allows RSA or elliptic curves as an extra layer is not settled ([docs/threat-model.md](../threat-model.md), finding F-01; owner-queue entry E0.6-1). The primitive choices are [ADR-0005](0005-hashing.md) to [ADR-0009](0009-symmetric-encryption.md) and [ADR-0011](0011-hardware-keys.md).
- Two classical pieces remain and neither is load-bearing: TLS (hygiene only, [ADR-0010](0010-never-trust-tls.md)) and the ES256 signature on compatibility-mode tokens ([ADR-0012](0012-two-integration-modes.md)).
- `architecture.md` (Threat model) adds that this attacker records all traffic, and must not get any key, plaintext or forgeable credential.
- Protecting compatibility-mode tokens against this attacker is a stated non-goal (`architecture.md`, Guarantees).
- A red-team break or audit finding that needs a different primitive is a stop condition (`CLAUDE.md`, Stop conditions 3).
- [docs/threat-model.md](../threat-model.md) expands this attacker and every other actor.
