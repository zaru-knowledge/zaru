# ADR-0024: Red team for every high-risk item

- **Status:** Accepted. This is binding decision D-024.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-024. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-024 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-024, word for word:

> Owner requirement.

## Decision

D-024, word for word:

> **Red team:** for every high-risk item, at least 3 independent agents with different attack briefs write tests trying to break it. Any break blocks the merge.

## Consequences

Each line is traced to the docs; none adds a decision.

- Epic E13 implements it: a harness and CI gate (E13.1) and four continuous attack suites (E13.2 to E13.5).
- Attack briefs are written without the implementer's notes. A reproducible break blocks the merge, and once fixed the attack becomes a permanent regression test (`CLAUDE.md`, Merge policy; plan, E13).
- The five guarantees in `architecture.md` are each tested by the red team.
