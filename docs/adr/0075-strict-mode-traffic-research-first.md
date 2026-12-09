# ADR-0075: Whether strict-mode traffic may rest on the key exchange alone: research first

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-36; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)). The question itself stays open until the research returns.
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-36, from the E0.6 red team (S5); answered on the hive ASK board, card HAG-65.

## Context

The strict-mode channel ([ADR-0048](0048-sdks-provide-the-strict-mode-channel.md)) carries app and user data in transit under the two-family key exchange (D-007) alone. Someone who records it and later breaks both families could read it. Pairing faced the same tension and now adds a QR-carried secret ([ADR-0057](0057-pairing-key-exchange-plus-qr-secret.md)).

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:59:05.524Z). The question as the card asked it:

> **May the strict-mode channel between an app and its backend rest on the key exchange alone?** Your D-009 wording (HAG-58) covers a user’s stored data and keys handed to another device. This channel carries app and user data in transit, protected only by the two-family key exchange (D-007). Someone who records it and later breaks both families could read that traffic. No doc raises this.
>
> What I know: a second secret needs something shared in advance, and a first sign-in has none. I have not researched alternatives.

The owner's answer, word for word:

> Do the research to come up with an optimal solution to prevent hackers from accessing or decoding/reading. Determine a road-map for how the flow of this data can best be exchanged for security.

The answer is free text and names no option. The card's options, as the card showed them:

Option 1 (the card recommended it):

> **State it as a limit and ask E0.9 and the consultants**
>
> The docs say channel traffic is safe only while one of the two key-exchange families holds. The spec asks whether a second secret is possible.

Option 2:

> **Accept and close**
>
> D-009 covers stored data and key handover only; D-007 is the protection for traffic.

Option 3:

> **Require a second secret**
>
> Strict mode is not offered until traffic no longer rests on the key exchange alone.

## Consequences

- Research first: an optimal solution that stops attackers reading the traffic, and a road map for how this data is best exchanged (the owner's words). It runs separately; its options come back to the owner.
- Until then the docs make no claim either way. ADR-0057's reading of D-009 ("never through a key exchange alone") covers pairing only and is not cited for this channel.
