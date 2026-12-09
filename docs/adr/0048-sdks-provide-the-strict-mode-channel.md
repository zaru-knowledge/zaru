# ADR-0048: In strict mode the SDKs provide the channel to the app backend

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-5; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-5 (finding F-05); answered on the hive ASK board, card HAG-14.

## Context

After the proof is verified, "the backend runs its own session from there" (`architecture.md`, Sign-in). That channel is the app's own TLS, which the D-004 attacker can forge (D-010), and the proof's public values tie it to no channel or key. `product.md` rates strict mode "Full (D-004)".

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:25:19Z). The question as the card asked it:

> **In strict mode, does Zaru protect the session between the app and its own backend?** Today that session is the app own TLS, which the D-004 attacker can forge, and the proof is tied to no channel. A man in the middle could take the proof and present it first. `product.md` rates strict mode as full D-004 security.
>
> This shapes the API that E8.1 freezes.

The owner's answer, word for word:

> In scope: SDKs provide the channel

The option the owner chose, as the card showed it, word for word:

> **In scope: SDKs provide the channel**
>
> The spec ties the proof to a key exchange with the backend. The claim holds. Larger API and server SDK, more high-risk work.

It matches option B of the entry. The entry's further clause "the backend's key must be distributed" is entry text, not shown on the card.

## Consequences

- **Requirement on E0.9 ★.** The specification ties the sign-in proof to a key exchange with the app's backend, and the SDKs provide that channel. The construction, and how the backend's key reaches the client, are for E0.9 and the consultants; the binding primitives (D-005 to D-011) apply.
- E8.1 (the shape of `proveFor`) and E12.3 (the server SDK) grow. The option says: "Larger API and server SDK, more high-risk work."
- `product.md`'s rating of strict mode as "Full (D-004)" stands; the option says "The claim holds". No non-goal is added. The claim rests on the client having the backend's real key; how it gets it is open, research first ([ADR-0074](0074-strict-mode-backend-key-research-first.md)). Whether channel traffic may rest on the key exchange alone is open too ([ADR-0075](0075-strict-mode-traffic-research-first.md)).
- **Asset (from the red team's S4).** The backend's channel key: whoever steals it can pose as the backend to clients, pick challenges (and so link users, threat-model F-09), feed a fake session, and read channel traffic.
- The entry also listed E5.3 and E10.1 as blocked; they now wait on E0.9 for the mechanism, not on the owner.
