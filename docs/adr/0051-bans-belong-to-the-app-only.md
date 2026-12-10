# ADR-0051: Bans belong to the app only

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-12; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-12 (finding F-12); answered on the hive ASK board, card HAG-29.

## Context

D-003(3) allows a ban per pseudonym. `architecture.md` describes no ban, and a vault write carries a proof that names no pseudonym.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:17:55Z). The question as the card asked it:

> **Who applies the per-pseudonym ban that D-003 allows, and does it reach vault abuse?** The architecture describes no ban, and a vault write names no pseudonym, so there is nothing there to ban.

The owner's answer, word for word:

> Bans belong to the app only

The option the owner chose, as the card showed it, word for word:

> **Bans belong to the app only**
>
> Zaru never bans; vault abuse is bounded by quota alone. Zaru stays blind and nothing new is built.

It matches option A of the entry.

## Consequences

- Zaru never bans. A ban per pseudonym (D-003(3)) is applied by the app, which knows the pseudonym.
- Vault abuse is bounded by quota alone. Nothing new is built, and Zaru stays blind, as the option says.
- Entry E0.6-26 (c) (whether `architecture.md` gains the ban that D-003(3) names) stays open; this answer says who applies a ban, not which doc's wording is corrected. *Note: (c) settled 2026-12-10 when D-003 was approved on HAG-79.*
- The quota bounds one account; how many accounts exist is [ADR-0050](0050-one-account-per-device-goal-for-e0-9.md).
