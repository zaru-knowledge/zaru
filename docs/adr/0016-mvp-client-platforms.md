# ADR-0016: MVP client platforms: iOS, Android, Web

- **Status:** Accepted. This is binding decision D-016.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-016. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-016 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-016, word for word:

> Flutter is the proof of concept. Other SDKs follow (E12).

## Decision

D-016, word for word:

> **MVP client platforms: iOS, Android, Web (Flutter).** macOS, Windows and Linux are out. Web is labelled lower assurance.

## Consequences

Each line is traced to the docs; none adds a decision.

- The core is bound for Dart on iOS and Android (E1.7a) and for WebAssembly (E1.7b). Sealing is per platform, with WebAuthn PRF on the web (E3.1).
- The web is labelled lower assurance because its code is served by a server. Signed web bundles come at M4 (E12.11; `architecture.md`, Residual risks).
- The regression app must stay green on iOS, Android and Web ([ADR-0025](0025-regression-app.md); `CLAUDE.md`).
- Proving in browser WASM is part of open problem OP-6.
