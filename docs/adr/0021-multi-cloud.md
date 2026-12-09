# ADR-0021: Multi-cloud for resilience

- **Status:** Accepted. This is binding decision D-021.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-021. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-021 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-021, word for word:

> Owner preference. Staging it limits operations risk.

## Decision

D-021, word for word:

> **Multi-cloud for resilience.** Cloud-neutral from day one (containers, Kubernetes, OpenTofu, S3-compatible storage, Postgres). One cloud for the hosted beta (M2), active-active on a second cloud by M4.

## Consequences

Each line is traced to the docs; none adds a decision.

- The cloud-neutral baseline is E0.3. Deployment to cloud A is E15.1. The second cloud, active-active, is E15.5 and needs owner task H2.
- The second cloud is outside the MVP and required by M4 (plan, Out of MVP scope).
