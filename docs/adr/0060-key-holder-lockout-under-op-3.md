# ADR-0060: Lockout by whoever holds the account keys is named under OP-3 for E0.9

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-21; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-21 (finding F-21); answered on the hive ASK board, card HAG-42.

## Context

Recovery restores `k_id` and `k_data` from the kit, then derives every earlier device secret and publishes their revocation tags. The same steps work for a thief who holds a stolen kit or extracted keys. OP-3's notes did not name lockout.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:34:13Z). The question as the card asked it:

> **Is lockout by a thief who holds a stolen recovery kit an accepted risk, or must the spec prevent or limit it?** The kit alone can revoke every device. The same steps work for a thief, and no doc says who prevails if both hold the keys.

The owner's answer, word for word:

> Name it under OP-3 for E0.9

The option the owner chose, as the card showed it, word for word:

> **Name it under OP-3 for E0.9**
>
> The spec must say what a holder of the account keys can do to the owner devices and what the owner can do in return.

It matches option A of the entry.

## Consequences

- **Named item for E0.9 ★ under OP-3.** The spec must say what a holder of the account keys can do to the owner's devices and what the owner can do in return (the option's words).
- No remedy is chosen now. The entry's option C (revoking needs more than the kit) is not adopted.
