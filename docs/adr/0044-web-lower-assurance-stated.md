# ADR-0044: What "lower assurance" means on the web is stated

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-7.
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-7 (finding F-07); answered on the hive ASK board, card HAG-25.

## Context

D-016 and `architecture.md` (Residual risks) label the web lower assurance because its code is served by a server, with signed bundles at M4 (E12.11). Until then the code arrives over TLS, which D-010 says never to trust. Web is an MVP platform. The docs did not say which guarantees are withdrawn.

## Decision

Decided by the owner on 2026-12-09. The answer, word for word:

> State it

The question as the card asked it:

> **Which guarantees does Zaru not claim for web clients before signed bundles arrive at M4?** Until then web code arrives over TLS, so the D-004 attacker or a malicious server could serve code that reads the keys. The docs do not say what is withdrawn.

The option the owner chose, as the card showed it, word for word:

> **State it**
>
> On the web, until E12.11, D-002 holds only if the code server and TLS are honest; say so in the SDK label and docs. No schedule change. E3.1 records what WebAuthn PRF rests on.

It matches option A of the entry; the entry's text, which the card did not show in this form (entry text, not owner words):

> **A. State it.** On the web, until E12.11, D-002 holds only if the code server and TLS are honest; say so in the SDK label and docs.

## Consequences

- The statement goes into the SDK label and the docs: E8.10 (labels and the mode guide) and E9.5 (developer threat model).
- No schedule change. E12.11 stays at M4, and web stays an MVP platform (D-016).
- Until E12.11, web users of an MVP app get a weaker promise than users on iOS and Android (entry text: the entry's cons for option A).
- `architecture.md` (Residual risks, Web clients) does not yet carry the statement. It is a protected path and is not edited on this branch; the edit is listed in the [first fix report](../reviews/e0.6-threat-model/2-fix-report.md) and, updated, in the [second fix report](../reviews/e0.6-threat-model/4-fix-report-2.md).
- **Requirement on E3.1 ★.** The option the owner chose on the card reads "E3.1 records what WebAuthn PRF rests on". If that cannot meet D-011, changing or exempting D-011 is a `decisions.md` change, which stop condition 3 sends to the owner.
- What is claimed for the web after signed bundles was asked in owner-queue entry E0.6-31 and answered with the recommended set ([ADR-0068](0068-metering-rule-web-sealing-and-web-claim.md)): the statement stays until E12.11 shows that signed bundles remove the reliance on the code server and TLS. The same answer has E3.1 stop for the owner if WebAuthn PRF cannot meet D-011.
- A lasting rule until E12.11: the proposed `decisions.md` entry is in the [first fix report](../reviews/e0.6-threat-model/2-fix-report.md) for the owner to approve (H7).
