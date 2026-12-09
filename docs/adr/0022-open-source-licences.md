# ADR-0022: Open source everything

- **Status:** Accepted. This is binding decision D-022.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-022. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-022 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-022, word for word:

> A "verify, don't trust" product needs public code. AGPL stops closed hosted forks.

## Decision

D-022, word for word:

> **Open source everything.** Apache-2.0 for the core, circuits and SDKs; AGPL-3.0 for the services.

## Consequences

Each line is traced to the docs; none adds a decision.

- Licence files are part of the monorepo task (E0.1). `CLAUDE.md` (Naming) repeats the split.
- Making a repo public is a stop condition and needs the owner each time (`CLAUDE.md`, Stop conditions 4; H12). Counsel's export notice comes before the first public release (H6).
- Reproducible builds and the signed release log let anyone verify the SDK binaries (E10.5).
