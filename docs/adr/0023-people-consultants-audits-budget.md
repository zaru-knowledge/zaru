# ADR-0023: People, consultants, audits and budget

- **Status:** Accepted. This is binding decision D-023.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-023. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-023 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-023, word for word:

> Owner decision 2026-12-08.

## Decision

D-023, word for word:

> **People:** the owner is the only human. Agents do all engineering. Retained cryptography consultants (at least one ZK specialist and one PQ/protocol specialist) review protocol ADRs and the high-risk items. External audits gate the MVP. **Budget is unlimited;** use agents wherever they can do the work.

## Consequences

Each line is traced to the docs; none adds a decision.

- The owner retains the consultants (H4) and books the audits (H5). The audits are E10.2 ★ and gate M3.
- Consultants review E0.9, every ★ ADR and the audit responses (plan, Agent operating model). ★ tasks need consultant sign-off before merge (`CLAUDE.md`, Merge policy).
- Agents never contact outside parties; the owner is the channel (H11; `CLAUDE.md`, Stop conditions 5).
- An unlimited budget does not remove the approval step: spending still needs the owner (`CLAUDE.md`, Stop conditions 6).
- *Note, 2026-12-10: consultant review is replaced by the D-048 review (HAG-82); read "the consultants" here as that review.*
