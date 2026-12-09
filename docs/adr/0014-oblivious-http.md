# ADR-0014: All client traffic goes through Oblivious HTTP

- **Status:** Accepted. This is binding decision D-014.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-014. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-014 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-014, word for word:

> Hides IP addresses from Zaru. A relay Zaru runs itself gives no non-collusion guarantee.

## Decision

D-014, word for word:

> **All client traffic goes through Oblivious HTTP (OHTTP)** with post-quantum HPKE (the D-007 KEM). The relay must be run by an independent organization by public launch (M4). Before that, a self-run relay on a separate cloud account is allowed and labelled "not independent".

## Consequences

Each line is traced to the docs; none adds a decision.

- The relay sees IP addresses but not content. The gateway sees content but not IP addresses (`architecture.md`, Components).
- The client is `zaru::net` with post-quantum HPKE (E14.1 ★). HPKE uses the hybrid KEM of [ADR-0007](0007-hybrid-key-exchange.md), listed in `architecture.md` as "RFC 9458 + custom KEM".
- Until M4 the relay is self-run on a separate cloud account and labelled "not independent" (E14.2). The move to an independent operator is E14.4 and needs owner task H9.
- Every client call goes through OHTTP, the emulator included (E14.2; E9.2).
- Uniform traffic (fixed sizes, batching, timing jitter, cover traffic) is E14.3. Traffic analysis by a global observer stays a residual risk (`architecture.md`, Residual risks).
