# ADR-0068: Metering rule, web sealing and the web claim after signed bundles: the recommended set

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-31; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-31 (follows E0.6-3 and E0.6-7); answered on the hive ASK board, card HAG-50.

## Context

The answers to E0.6-3 ([ADR-0042](0042-architecture-stands-on-tenants-and-metering.md)) and E0.6-7 ([ADR-0044](0044-web-lower-assurance-stated.md)) left three points that the entries' recommendations or questions had carried: who redesigns the meters and under what rule, how the web sealing key (WebAuthn PRF) meets D-011, and what is claimed for the web after signed bundles. The independent re-review (finding R2) noted that the options the owner chose on those two cards already named E0.9 for the meters and E3.1 for WebAuthn PRF.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:41:03Z). The question as the card asked it:

> **Three follow-ups to your answers on HAG-23 and HAG-25:**
>
> 1. Who redesigns the billing meters, and under what rule?
> 2. How does the web sealing key (WebAuthn PRF) meet D-011?
> 3. What is claimed for the web after signed bundles arrive?
>
> Recommended set: (1) E0.9 designs the meters under the rule that no meter tells a component more than the architecture allows; (2) E3.1 records what WebAuthn PRF rests on and stops for you if it cannot meet D-011; (3) the lower-assurance statement stays until E12.11 shows signed bundles remove the reliance on the code server and TLS.

The owner's answer, word for word:

> The recommended set

The option the owner chose, as the card showed it, word for word:

> **The recommended set**
>
> As listed above.

It matches options 1A, 2A and 3A of the entry. The option's detail, "As listed above.", points to the set in the card's question.

## Consequences

- **Requirement on E0.9 ★.** E0.9 designs the meters under the rule that no meter tells a component more than the architecture allows (the card's wording). The entry's recommendation had worded the rule as "no meter may tell a component more than its row in the table" (entry text).
- **Requirement on E3.1 ★.** E3.1 records what WebAuthn PRF rests on and stops for the owner if it cannot meet D-011 (the card's wording).
- The lower-assurance statement of [ADR-0044](0044-web-lower-assurance-stated.md) stays until E12.11 shows that signed bundles remove the reliance on the code server and TLS (the card's wording). It does not lapse at M4 by itself.
- The entry listed E5.6, E9.4, E3.1 ★, E12.4, E12.11, E8.10 and E9.5 as blocked; they now wait on E0.9, E3.1 or E12.11 for the work, not on the owner.
