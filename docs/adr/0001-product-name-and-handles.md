# ADR-0001: Product name and handles

- **Status:** Accepted. This is binding decision D-001.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-001. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-001 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-001, word for word:

> The name comes from the three wise monkeys (Mizaru, Kikazaru, Iwazaru). The "-zaru" suffix is the classical Japanese negative ("does not see"), so it fits zero knowledge. Known risk: in modern Japanese ザル also means "colander" or "full of holes". The tagline tells the three-monkeys story.

## Decision

D-001, word for word:

> The product is named **Zaru**. Handles: GitHub `zaru-knowledge`, Docker Hub `zaruknowledge` (Docker Hub allows no hyphens), npm scope `@zaru`, pub.dev `zaru_flutter`, crates.io `zaru` (`zaru-core` is taken by another project), domain `zaruknowledge.com`.

## Consequences

Each line is traced to the docs; none adds a decision.

- The package, organization, image and domain names are fixed as listed. `CLAUDE.md` (Naming) repeats them, and adds the emulator image `zaruknowledge/emulator` (E0.5).
- Registering the handles is owner task H1. The trademark search is owner task H6.
- D-001 records the "colander" reading as a "Known risk". `product.md` (Risks) gives the mitigation: lead with the three-monkeys story.
