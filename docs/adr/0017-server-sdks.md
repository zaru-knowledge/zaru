# ADR-0017: Server SDKs in the MVP: Rust and Node

- **Status:** Accepted. This is binding decision D-017.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-017. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-017 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-017, word for word:

> Needed for strict mode (D-012).

## Decision

D-017, word for word:

> **Server SDKs in the MVP: Rust and Node (TypeScript),** both built on the shared Rust core.

## Consequences

Each line is traced to the docs; none adds a decision.

- Delivered as a Rust crate and `@zaru/server` (Node, through WASM) in E12.3, on top of the verifier library (E2.5) and the WASM binding (E1.7b).
- The regression backend uses them (E12.3; E9.1).
- Python, Go and Java server SDKs come at M5 (E12.10).
