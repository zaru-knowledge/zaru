# ADR-0056: Integrity, rollback and availability are a non-goal for the MVP; E0.9 is asked about detection

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-15; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-15 (finding F-15); answered on the hive ASK board, card HAG-32.

## Context

D-002 and the five properties cover secrecy and anonymity. A server can withhold the newest write, serve an older one, refuse an enrollment or drop requests; a relay can drop or delay them. This was neither a guarantee nor a non-goal.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:34:55Z). The question as the card asked it:

> **Is a user promised that records are not withheld, rolled back or lost by a malicious server or relay?** Today this is neither a guarantee nor a non-goal. Content cannot be forged, but a server can serve an older write and the client cannot tell.

The owner's answer, word for word:

> Non-goal for the MVP; ask E0.9 about detection

The option the owner chose, as the card showed it, word for word:

> **Non-goal for the MVP; ask E0.9 about detection**
>
> Honest wording now, and E0.9 checks whether rollback detection is cheap enough to add.

It matches the entry's recommendation: option A for the MVP wording, and ask E0.9 whether option B is cheap enough.

## Consequences

- Zaru promises nothing, for the MVP, about records being withheld, rolled back or lost by a malicious server or relay. This is to be stated as a non-goal (the option: "Honest wording now").
- **Question for E0.9 ★:** whether rollback detection is cheap enough to add.
- Withholding can also hurt secrecy, not only availability: a server that withholds the record announcing a `k_data` rotation (E3.2), or revocation state, keeps honest devices writing under keys a thief holds. The answer speaks of records "withheld, rolled back or lost" and does not say whether the non-goal covers those secrecy effects. Until the owner answers owner-queue entry E0.6-37, no task may cite this non-goal for them; they are listed for E0.9 under OP-3.
- `architecture.md` (Guarantees, Non-goals) does not yet carry it. It is a protected path; the proposed text is in the [second fix report](../reviews/e0.6-threat-model/4-fix-report-2.md).
