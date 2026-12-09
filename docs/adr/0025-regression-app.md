# ADR-0025: Regression app

- **Status:** Accepted. This is binding decision D-025.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-025. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-025 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-025, word for word:

> Owner decision 2026-12-08.

## Decision

D-025, word for word:

> **Regression app:** a dummy Flutter app plus test backend in `apps/regression/` that exercises every public API in both modes. It runs in CI against the emulator from M0 onwards. The "Murmur" social demo is dropped.

## Consequences

Each line is traced to the docs; none adds a decision.

- Built as E9.1 in `apps/regression/`, with a Node test backend. Version 0 runs against the stubs at M0.
- Every public API change also updates the regression app, which must stay green on iOS, Android and Web (`CLAUDE.md`, How to work a task).
- The conformance suite for other SDKs is built from its scenarios (E12.2).
