# ADR-0058: What the kit passphrase is worth goes to E0.9 and the consultants

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-19; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-19 (finding F-19); answered on the hive ASK board, card HAG-44.

## Context

D-004 gives the attacker "unlimited memory". The kit's optional passphrase is hardened only by Argon2id, a memory-hard function (general knowledge; the docs give only the name and the RFC). No doc said what the passphrase is worth against that attacker.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:37:20Z). The question as the card asked it:

> **Against your D-004 attacker holding a recovery kit, does Zaru claim the optional passphrase protects the account?** The passphrase is hardened only by Argon2id, whose cost to an attacker comes from memory, and D-004 gives the attacker unlimited memory.

The owner's answer, word for word:

> Ask E0.9 and the consultants

The option the owner chose, as the card showed it, word for word:

> **Ask E0.9 and the consultants**
>
> They say what the passphrase is worth and which parameters to use; the claim is worded to match. E7.1 waits.

It matches option C of the entry.

## Consequences

- **Question for E0.9 ★ and the consultants:** what the kit passphrase is worth against the D-004 attacker and which Argon2id parameters to use. The claim is worded to match (the option's words).
- No claim is made for the passphrase until then (the option: "the claim is worded to match"). E7.1 waits, as the option says.
