# ADR-0057: Pairing: key exchange plus a secret in the QR code; both must fall

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-16; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-16 (finding F-16); answered on the hive ASK board, card HAG-33.

## Context

D-009 says a user's own data is encrypted "with symmetric keys only, never through a KEM". In pairing the existing device "sends `k_id` and `k_data` over the hybrid channel" (`architecture.md`, Pairing). The card was asked twice: the owner's first answer asked for more work, an investigation followed ([docs/research/pairing-k-data.md](../research/pairing-k-data.md), merged into `main` and brought into this branch), and the card then asked again.

## Decision

Decided by the owner on 2026-12-09. The card asked twice. Each question as it was asked, and the owner's answer to it, word for word, in order:

**Ask 1** (asked 2026-12-09T13:57:42Z):

> **Is it acceptable that pairing sends `k_data` over the hybrid KEM channel?** D-009 says user data is never encrypted through a KEM. Someone who recorded a pairing and later breaks both KEM families would get `k_data` and every record under it.

Answer 1 (answered 2026-12-09T14:27:31Z):

> User data should be encrypted everywhere. Investigate more.

This answer is free text and names no option.

**Ask 2** (asked 2026-12-09T14:36:23Z):

> **How should pairing a second device protect the account keys?** The research you asked for is done and passed an independent review. Today the keys travel under the key exchange alone, so someone who records a pairing and later breaks both key-exchange algorithms gets every record.
>
> The choice also settles how D-009 is read: user data never goes through a key exchange *at all*, or never through a key exchange *alone*.
>
> For the first option, the reviewer found two things the spec must then guarantee: no path may ever skip the QR secret, and a QR code shown on a computer screen can leak through screen sharing. Which device shows the code is left to the protocol spec; if the trusted device shows it, that also helps against a deceptive QR code (your HAG-41 answer), but the new device then needs a camera.
>
> Full text: `docs/research/pairing-k-data.md` on branch `research-pairing-kdata`.

Answer 2 (answered 2026-12-09T14:37:10Z):

> Key exchange plus a secret in the QR code; both must fall

That answer chose this option, as the card showed it, word for word:

> **Key exchange plus a secret in the QR code; both must fall**
>
> A 256-bit secret travels only in the QR code and is mixed in with SHAKE256. A recording is useless without the code. D-009 is read as 'never through a key exchange alone'; I bring you the exact wording.

The card's second ask was a follow-up of its own; its options are not the entry's options.

## How it is applied (agent reading, not owner words)

The second answer chose an option, so it settles the entry. The first answer, "User data should be encrypted everywhere", is read as the aim the chosen option serves. The option's own text says D-009 is then read as "never through a key exchange alone" and that the exact wording is brought to the owner. The reading the owner chose applies now, so the chosen design does not break D-009; only the text of `decisions.md` waits for the owner to approve its wording. The reading is the option's, and the option is about pairing: it covers account keys handed to another device under the key exchange plus a 256-bit secret that travels only in the QR code. It is not a general licence: whether any other flow (the strict-mode channel, sharing mailboxes in E6.5) may put user data under a key exchange plus some other secret is not settled here ([ADR-0075](0075-strict-mode-traffic-research-first.md)).

## Consequences

- **Requirement on E0.9 ★ and E3.3 ★.** Pairing protects the account keys with the key exchange and a secret carried only in the QR code, so that both must fall. The option says: "A 256-bit secret travels only in the QR code and is mixed in with SHAKE256."
- The second ask named two things the spec must then guarantee: no path may ever skip the QR secret, and a QR code shown on a computer screen can leak through screen sharing. Which device shows the code is left to the protocol spec.
- For pairing, D-009 is read as "never through a key exchange alone", per the option, with the 256-bit QR-carried secret as the second protection. No other flow may cite this reading. The exact wording goes to the owner for approval (stop condition 3). `decisions.md` is not changed here.
