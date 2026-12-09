# ADR-0027: The source of truth is this repo's docs

- **Status:** Accepted. This is binding decision D-027.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-027. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-027 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-027, word for word:

> Agents work from the repo.

## Decision

D-027, word for word:

> **Source of truth is this repo's `docs/`.** The Claude Docs originals (System Design, Developer Platform Plan, Implementation Plan v0) are archived history.

## Consequences

Each line is traced to the docs; none adds a decision.

- `CLAUDE.md` (Read first) sets the order of authority: `decisions.md`, `docs/spec/`, `architecture.md`, `implementation-plan.md`, `product.md`, `docs/adr/`.
- The earlier plan is kept in `docs/archive/` as history only.
- This ADR log lives in `docs/adr/` for the same reason.
