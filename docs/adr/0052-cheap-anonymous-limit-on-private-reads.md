# ADR-0052: E0.9 is asked for a cheap anonymous limit on private reads

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-13; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-13 (finding F-13); answered on the hive ASK board, card HAG-30.

## Context

Reads need no authorization (`architecture.md`, Vault), PIR is compute-heavy (`product.md`, Pricing), and the spammer row of the architecture's threat-model table names only writes and sign-ins.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:19:02Z). The question as the card asked it:

> **May anyone send unlimited PIR (private retrieval) reads?** Reads need no authorization and PIR is compute-heavy, so this is a cost and availability attack.

The owner's answer, word for word:

> Ask E0.9 for a cheap anonymous limit

The option the owner chose, as the card showed it, word for word:

> **Ask E0.9 for a cheap anonymous limit**
>
> Proper review as part of OP-5. E0.9 grows.

It matches option C of the entry, which asks for a "cheaper anonymous limit on reads" (entry text).

## Consequences

- E0.9 ★ is asked for a cheap anonymous limit on private reads, reviewed as part of OP-5 (the option's words: "Proper review as part of OP-5").
- Reads stay open until then, with edge DoS protection only.
- Reads carry no STARK proof; the owner did not choose that option.
- The entry listed E11.2, E15.6, E6.3, E8.6 and E0.9 as blocked; they wait on E0.9.
