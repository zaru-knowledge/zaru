# ADR-0062: Joint re-enrollment after a revocation goes to E0.9 under OP-1

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-23; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-23 (finding F-23); answered on the hive ASK board, card HAG-45.

## Context

`s_d` rotates "When any device is revoked", and the leaf commits to `s_d`, so the remaining devices then need new leaves (an inference). Enrollments made close together may link those devices. OP-1's notes did not name this.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:35:07Z). The question as the card asked it:

> **When one device is revoked and the others re-enroll, must the spec keep those enrollments from linking the devices to each other?** Enrollments made close together may link them. No open problem names this.

The owner's answer, word for word:

> Add it to E0.9 under OP-1

The option the owner chose, as the card showed it, word for word:

> **Add it to E0.9 under OP-1**
>
> Not lost; the consultants see it with the rest of revocation.

It matches option A of the entry.

## Consequences

- **Named item for E0.9 ★ under OP-1**, beside the revocation items of E0.6-17 ([ADR-0053](0053-twelve-smaller-threats-go-to-e0-9.md)).
