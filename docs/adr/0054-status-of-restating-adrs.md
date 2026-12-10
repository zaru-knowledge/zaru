# ADR-0054: Status of ADRs that restate an existing doc: keep the split

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-32; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-32 (re-review findings R3 and R4); answered on the hive ASK board, card HAG-54.

## Context

The rule in [ADR-0039](0039-adr-acceptance-and-threat-model-rank.md) names three kinds of record: an owner answer, implementation mechanics, and ★ records. Records 0001 to 0028 restate rows of `decisions.md`, and records 0030 to 0038 restate sections of `architecture.md`; neither fits the three kinds. The branch had marked 0001 to 0028 Accepted and 0030 to 0038 Proposed, as an agent reading. The independent re-review (findings R3 and R4) asked that the owner settle it.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:30:28Z). The question as the card asked it:

> **What status should ADRs (architecture decision records) have when they only restate an existing doc?** Your rule (HAG-20) covers three kinds: your answers, mechanics, and high-risk ones. Two groups on the threat-model branch fit none of them:
>
> - `0001` to `0028` restate rows of `docs/decisions.md`. The branch marks them Accepted.
> - `0030` to `0038` restate sections of `docs/architecture.md`. The branch marks them Proposed until the pull request merges and the consultants review.
>
> That split is an agent reading, so it needs your say. Either way `decisions.md` and `architecture.md` stay the binding texts.

The owner's answer, word for word:

> Keep the split

The option the owner chose, as the card showed it, word for word:

> **Keep the split**
>
> Restated decisions are Accepted, since you already decided them. Restated architecture stays Proposed until merge and consultant review, since the protocol is not yet reviewed.

## Consequences

- Records 0001 to 0028 (restating `decisions.md`) are Accepted. Records 0030 to 0038 (restating `architecture.md`) are Proposed until their pull request merges and the consultants have reviewed them. These were already the statuses on this branch; none changes.
- `decisions.md` and `architecture.md` stay the binding texts; the records restate them and never outrank them.
- [ADR-0039](0039-adr-acceptance-and-threat-model-rank.md) and the log's README now cite this answer instead of an agent reading.
- *Note, 2026-12-10: consultant review is replaced by the D-048 review (HAG-82); read "the consultants" here as that review.*
