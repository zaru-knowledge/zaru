# ADR-0072: Hash output lengths: the strongest security, with room for the developer to decide

- **Status:** Accepted. Records the owner's answer to part (b) of owner-queue entry E0.6-26; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-26, part (b) (findings F-26 and F-17 item 7); answered on the hive ASK board, card HAG-62.

## Context

D-005 gives 512-bit outputs "for long-lived commitments and Merkle trees"; `architecture.md` gives them "for long-lived values". [ADR-0059](0059-security-levels-count-against-d-004-attacker.md) makes every level count against the D-004 attacker.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:53:52.788Z). The question as the card asked it:

> **Which values should use 512-bit hash outputs?** This is conflict (b): D-005 says long-lived commitments and Merkle trees; `architecture.md` says every long-lived value.
>
> Longer outputs give more margin against your D-004 attacker and cost size: bigger proofs, tokens and stored IDs. For an integrating company the one that matters most is the user ID an app stores for good.
>
> The reviewer corrected one claim in the research: a later change of length is hard but not impossible, because a shorter SHAKE256 output is the start of the longer one. Whatever you pick, the protocol spec (E0.9) confirms each length under your rule that every level counts against the D-004 attacker.

The owner's answer, word for word:

> Whichever answer has the best strong security and allows the end-user developer to decide.

The answer is free text and names no option. The card's options, as the card showed them:

Option 1 (the card recommended it):

> **Anything that binds or that others store**
>
> 512 bits for commitments, trees, user IDs, revocation tags and stored nullifiers. Keys stay 256 bits. D-005 wording is widened to say so; I bring you the text.

Option 2:

> **Commitments and Merkle trees only**
>
> D-005 as written. `architecture.md` is corrected to match. Smallest outputs.

Option 3:

> **Every long-lived value**
>
> The `architecture.md` wording. Largest sizes; D-005 is widened.

Option 4:

> **Let E0.9 set each length**
>
> No rule beyond HAG-40. The consultants propose a table and you approve it.

## How it is applied (agent reading, not owner words)

The answer sets two tests for whatever length rule is adopted: the strongest security, and room for the integrating developer to decide. It does not choose among the card's options, and this record does not pick one. Which values may be left to the developer, if any, and what floor holds for each, are for E0.9 and the consultants to propose under ADR-0059; the result comes back to the owner with the D-005 wording, as the card said ("I bring you the text").

## Consequences

- **Requirement on E0.9 ★.** A table of output lengths, value by value, that meets both tests of the answer, with the floor no developer setting may go below.
- D-005's wording is not changed. The proposal goes to the owner with the E0.9 table (stop condition 3); it is listed in the [second fix report](../reviews/e0.6-threat-model/4-fix-report-2.md). Until then D-005 and `architecture.md` differ and a task that sets a length stops (stop condition 10).
