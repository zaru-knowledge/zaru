# ADR-0064: A deceptive pairing QR code is in scope

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-25; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-25 (finding F-25); answered on the hive ASK board, card HAG-41.

## Context

The existing device scans a QR code, checks the keys against its commitment, confirms the short authentication string and sends the account keys. Those checks stop a man-in-the-middle, not a QR code the user is tricked into scanning. This was item 8 of E0.6-17.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:34:00Z). The question as the card asked it:

> **Is a deceptive pairing QR code inside what pairing must defend against?** The current checks stop a man in the middle. They do not stop an attacker who gets the user to scan the attacker own QR code: the checks pass and the attacker receives the whole account.

The owner's answer, word for word:

> In scope

The option the owner chose, as the card showed it, word for word:

> **In scope**
>
> A requirement on E0.9 and E3.3: the spec says what the existing device must show or require before it sends the keys. Design and UX work under high-risk review.

It matches option A of the entry.

## Consequences

- **Requirement on E0.9 ★ and E3.3 ★.** The spec says what the existing device must show or require before it sends the keys (the option's words). Design and UX work under high-risk review.
- The second ask on E0.6-16 noted that if the trusted device shows the QR code, that also helps here ([ADR-0057](0057-pairing-key-exchange-plus-qr-secret.md)). Which device shows it is left to the protocol spec.
