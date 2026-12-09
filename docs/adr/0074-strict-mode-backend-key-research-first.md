# ADR-0074: How a strict-mode client learns its backend's key: research first

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-35; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)). The question itself stays open until the research returns.
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-35, from the E0.6 red team (S4); answered on the hive ASK board, card HAG-64.

## Context

The owner put the strict-mode channel in scope: the SDKs provide it and the proof is tied to a key exchange with the backend ([ADR-0048](0048-sdks-provide-the-strict-mode-channel.md)). That holds only if the client has the backend's real key. The red team found that each known route has a cost: a key shipped in the app rests on store delivery, a non-goal ([ADR-0043](0043-client-code-delivery-non-goal.md)); a key fetched from Zaru's log tells Zaru which app a client uses, against [ADR-0041](0041-strict-mode-wording-stands.md) and [ADR-0042](0042-architecture-stands-on-tenants-and-metering.md), and opens a split view of backend keys.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:58:09.035Z). The question as the card asked it:

> **In strict mode, how does the user’s app learn its backend’s public key?** You put the app-to-backend channel in scope (HAG-14), and `product.md` rates strict mode as full security against your attacker. That holds only if the client has the backend’s real key; otherwise the attacker can pose as the backend. The red team found that each known route has a cost, and the list of requirements for the protocol spec (E0.9) leaves the question out.

The owner's answer, word for word:

> Using red team's findings, do more research to determine what the best answer is for a secure means of public key handling; is this something that is modular that the developer can determine how to handle? Is this something easy to just encrypt and have a specific ZK handshake?

The answer is free text and names no option. The card's options, as the card showed them:

Option 1 (the card recommended it):

> **Requirement on E0.9; no full rating until designed**
>
> The spec and the consultants design it. Until then the docs do not claim full security for strict mode.

Option 2:

> **Ship the key inside the app**
>
> Simple, but it then rests on app-store delivery, which you made a non-goal (HAG-24).

Option 3:

> **Fetch the key from Zaru’s log**
>
> Tamper-evident, but Zaru learns which app a client uses, against your HAG-23 answer.

## Consequences

- Research first, using the red team's findings: a secure means of public-key handling, whether it can be modular so the developer decides how to handle it, and whether a specific zero-knowledge handshake fits (the owner's questions). It runs separately; its options come back to the owner.
- How the backend's key reaches the client is added to the E0.9 requirement list in the threat model, section 9.
- Until the owner answers on the research, the docs make no claim either way on whether strict mode's "Full (D-004)" rating in `product.md` holds against an attacker who poses as the backend. ADR-0048's "The claim holds" is the option's text and rests on the channel design this question leaves open.
