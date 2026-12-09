# ADR-0066: Colluding witnesses are an accepted risk; E4.3 says whether the cross-check stays

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-28; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-28 (finding F-28); answered on the hive ASK board, card HAG-47.

## Context

From M4, "at least two independent witnesses co-sign heads"; until M4, clients cross-check heads through two separate endpoints (`architecture.md`, Transparency). No doc said what holds if the witnesses collude, or whether the cross-check goes on after M4.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:37:32Z). The question as the card asked it:

> **After M4, is a split view signed by Zaru together with its witnesses an accepted risk, and does the two-endpoint cross-check stay on?** No doc says what holds if witnesses collude.

The owner's answer, word for word:

> Accept, and E4.3 says whether the cross-check stays

The option the owner chose, as the card showed it, word for word:

> **Accept, and E4.3 says whether the cross-check stays**
>
> Also says what the witness agreements (H10) must require. Keeps a check that does not rest on the witnesses.

It matches option B of the entry.

## Consequences

- After M4, a split view signed by Zaru together with colluding witnesses is an accepted risk.
- **Requirement on E4.3.** It says whether the two-endpoint cross-check stays on after M4, and what the witness agreements (H10) must require (the option's words).
- `architecture.md` (Residual risks) does not yet name this risk; the proposed text is in the [second fix report](../reviews/e0.6-threat-model/4-fix-report-2.md).
