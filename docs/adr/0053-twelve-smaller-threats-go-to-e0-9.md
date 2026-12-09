# ADR-0053: All twelve smaller threats go to E0.9

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-17; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-17 (finding F-17); answered on the hive ASK board, card HAG-34.

## Context

The threat model listed twelve smaller threats that no open problem names. The card asked whether all of them go into the E0.9 scope. After the card was asked (13:57:42Z), the fix pass moved items 8 and 12 into entries of their own, E0.6-25 and E0.6-24 (asked 14:21:20Z); the entry now lists ten items and keeps the numbers.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:26:57Z). The question as the card asked it:

> **Should twelve smaller threats that no open problem names be added to the E0.9 spec scope, each to end as an ADR or a named residual risk?** Examples: how a client proves it is not revoked without revealing its tag, linking at recovery, a deceptive pairing QR code, replacing the log key, PIR resting on lattices alone.
>
> The full list is entry E0.6-17 in `docs/owner-queue.md` on branch `e0.6-threat-model`.

The owner's answer, word for word:

> Add all twelve to E0.9

The option the owner chose, as the card showed it, word for word:

> **Add all twelve to E0.9**
>
> None is lost and the consultants see them together. E0.9 grows.

It matches option A of the entry, which now reads "Add all ten" after the split described above (entry text).

## How it is applied (agent reading, not owner words)

The answer covers all twelve items the card counted, including items 8 and 12, which had become entries E0.6-25 and E0.6-24 by the time it was given. Those entries were answered separately, and their answers set what each item must become.

## Consequences

- All twelve items go into the E0.9 ★ scope as a checklist. Each ends as an ADR or a named residual risk (the card's question).
- The ten items in entry E0.6-17 are on that checklist. Items 12 and 8, which became entries E0.6-24 and E0.6-25, were then answered separately ([ADR-0063](0063-pir-second-assumption-question.md), [ADR-0064](0064-deceptive-pairing-qr-in-scope.md)).
- The entry listed E0.9 and, through it, E2.3, E3.3, E4.2, E5.1, E7.2, E11.1 and E14.1 as blocked; they wait on E0.9.
