# ADR-0020: Signing keys live in each cloud's KMS

- **Status:** Accepted. This is binding decision D-020.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-020. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-020 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-020, word for word:

> Managed, no HSM cluster to run.

## Decision

D-020, word for word:

> **Signing keys live in each cloud's KMS** where it supports ML-DSA-87 / SLH-DSA. An ADR confirms support per provider before use.

## Consequences

Each line is traced to the docs; none adds a decision.

- KMS adapters and the ADR confirming ML-DSA-87 and SLH-DSA support per provider are E15.2. E5.5 keeps the identity service's signing keys in KMS, with an ADR where SLH-DSA is not supported.
- The production key ceremony is owner task H13, and the owner approves each later rotation.
- `architecture.md` (Components) shows one KMS per cloud.
