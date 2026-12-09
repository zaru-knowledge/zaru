# ADR-0063: Whether private reads can rest on a second assumption goes to the PIR spike and the consultants

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-24; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-24 (finding F-24); answered on the hive ASK board, card HAG-46.

## Context

Key exchange rests on two unrelated families, so both must break (D-007). PIR is lattice-based only (D-013, `architecture.md`, Cryptographic baseline). This was item 12 of E0.6-17.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:35:20Z). The question as the card asked it:

> **Is it acceptable that private reads rest on one family of assumptions?** Key exchange uses two unrelated families so both must break (D-007). PIR (private retrieval) is lattice-based only. A later break would show an operator who kept the queries which records were read.

The owner's answer, word for word:

> Ask the PIR spike and the consultants

The option the owner chose, as the card showed it, word for word:

> **Ask the PIR spike and the consultants**
>
> Whether a second assumption can be added to reads and at what cost. One question in a spike already planned.

It matches option B of the entry, which names E11.1 (entry text).

## How it is applied (agent reading, not owner words)

The card says "the PIR spike". The plan's PIR spike is E11.1 ★, which the entry named.

## Consequences

- **Question for E11.1 ★ and the consultants:** whether a second, unrelated assumption can be added to private reads, and at what cost.
- D-013 is unchanged meanwhile; private reads rest on lattices alone until that answer and an owner decision on it.
