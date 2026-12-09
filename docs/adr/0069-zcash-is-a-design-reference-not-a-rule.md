# ADR-0069: Zcash is a design reference, not a rule

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-30, part (2); a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-30 part (2), which follows the answers to E0.6-9 ([ADR-0045](0045-nullifier-linking-owner-answer.md)); answered on the hive ASK board, card HAG-60.

## Context

Answering the nullifier question (E0.6-9, card HAG-26), the owner wrote "Zaru is inspired by ZCash". Part (1) of E0.6-30 was settled by the second answer on HAG-26. Part (2) asked whether the Zcash reference holds beyond the nullifier. Zcash's own proof systems are built on elliptic curves, which D-004 and [ADR-0046](0046-rsa-and-elliptic-curves-banned-outright.md) ban.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:55:43.852Z). The question as the card asked it:

> **Should "inspired by Zcash" be written down as a rule for zero-knowledge design, beyond the sign-in nullifier?** You said it when answering the nullifier question (HAG-26), and it is settled there. No doc says it for anything else.
>
> One caution: Zcash is built on elliptic curves, which you have banned outright. Only its structure can carry over, never its cryptography. A broad rule could be misread by an agent as permission to copy a Zcash mechanism.

The owner's answer, word for word:

> A design reference, not a rule
>
> Note: ZCash is purely a soft role-model for zero-knowledge transactions. Zaru operates differently than ZCash and we need to (1) always be cryptographically secure from quantum related hacking and the chance of computational efficiency with large number and prime number compute and (2) be able to develop for developers to help aid in code integration for secure and private authentication, authorization, and data CRUD operations.

The option the owner chose, as the card showed it, word for word:

> **A design reference, not a rule**
>
> For zero-knowledge questions, agents and consultants look at how Zcash structures it first. The approved primitives always win, and nothing is adopted without the consultants.

It is the option the card recommended. The entry's own options for part (2) (a standing rule, or this question only) were not the card's options; the entry now quotes the card's.

## Consequences

- For zero-knowledge questions, agents and consultants look at how Zcash structures it first (the option's words). The approved primitives always win, and nothing is adopted without the consultants.
- Zcash is a design reference only, never a source of cryptography: the owner's note says Zaru must "always be cryptographically secure from quantum related hacking and the chance of computational efficiency with large number and prime number compute". D-004 to D-009 and ADR-0046 are unchanged.
- It is not a rule. No task may cite Zcash as a reason to adopt a mechanism; the mechanism must stand on the binding docs and the consultants' review.
- The owner's note also names the aim of developer integration "for secure and private authentication, authorization, and data CRUD operations"; it adds no task here.
- No `decisions.md` entry is proposed, because the option says "not a rule".
