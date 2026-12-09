# ADR-0070: E10.5 owns the check that a developer's build verifies SDK files

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-33; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-33 (re-review finding R13), which follows [ADR-0043](0043-client-code-delivery-non-goal.md); answered on the hive ASK board, card HAG-61.

## Context

The owner made client-code delivery a non-goal with a required check: the developer's build verifies SDK artifacts against the release log ([ADR-0043](0043-client-code-delivery-non-goal.md)). No task in the plan owned that check.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:59:43.133Z). The question as the card asked it:

> **Which task in the plan should own the build check you required on HAG-24?** That check makes a developer build verify the SDK files against the release log. No task in the plan has it yet.

The owner's answer, word for word:

> E10.5 owns the check and how each SDK build runs it

The option the owner chose, as the card showed it, word for word:

> **E10.5 owns the check and how each SDK build runs it**
>
> One owner for the whole check. Simplest to track.

It matches option A of the entry.

## Consequences

- E10.5 owns the check and how each SDK build runs it (the option's words).
- The E10.5 row of `docs/implementation-plan.md` must say so. The plan is a protected path and is not edited here; the edit is in the pending-edit list of the [second fix report](../reviews/e0.6-threat-model/4-fix-report-2.md).
- Until witnesses exist (M4), the log the check trusts is run by the same operator that holds the release key; see the threat model, section 7.
