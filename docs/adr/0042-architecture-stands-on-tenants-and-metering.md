# ADR-0042: The architecture stands on tenants and metering

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-3.
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-3 (finding F-03); answered on the hive ASK board, card HAG-23.

## Context

`product.md` counts monthly active pseudonyms "from nullifier volume", says "ciphertext namespaces are per tenant", and meters storage and private reads per developer. `architecture.md` says the vault learns only write volume per epoch, the PIR service only query load per shard, that reads need no authorization, and that in strict mode the backend, not Zaru, stores the nullifier. `architecture.md` ranks above `product.md`.

## Decision

Decided by the owner on 2026-12-09. The answer, word for word:

> The architecture stands

The question as the card asked it:

> **May the vault and PIR (private retrieval) services see which developer a read or write belongs to?** `product.md` meters per developer and counts sign-ins from nullifiers; `architecture.md` says those services see neither, and in strict mode Zaru never sees a nullifier.

The option the owner chose, as the card showed it, word for word:

> **The architecture stands**
>
> Zaru attributes nothing to a tenant; billing meters are redesigned in E0.9. The anonymity set stays global. Billing has no design yet; `product.md` must change.

It matches option A of the entry; the entry's text, which the card did not show in this form (entry text, not owner words):

> **A. The architecture stands.** Zaru attributes no read, write or sign-in to a tenant; the meters in `product.md` are redesigned to fit.

## How it is applied (agent reading, not owner words)

The answer does not change D-003, which outranks this record, so the card's "Zaru attributes nothing to a tenant" is read here as covering what D-003(1) does not already allow in compatibility mode. Since [ADR-0076](0076-no-elliptic-curve-signatures-anywhere.md) compatibility mode as D-012 defines it has no basis, so once D-003 and D-012 are edited the narrowing has nothing left to cover.

## Consequences

- "What each component learns" in `architecture.md` holds as written for the vault store and the PIR service. No tenant-visible leak is added beside D-003.
- The anonymity set stays global. OP-4 and OP-7 are analysed on that basis, and PIR shards (E11.2) are not per tenant.
- E5.6, E6.1 and E9.4 must not attribute a read, a write or a strict-mode sign-in to a tenant. Compatibility mode is narrower: there the issuer sees the app and the time by D-003(1), and `architecture.md` (What each component learns, Identity service) says the same. How the card's wording is read against D-003(1) is under "How it is applied" above.
- `product.md` must change: the per-tenant ciphertext namespaces (Provider architecture) and the three meters (Pricing). It is not edited on this branch; the edits are listed in the [first fix report](../reviews/e0.6-threat-model/2-fix-report.md) and, updated, in the [second fix report](../reviews/e0.6-threat-model/4-fix-report-2.md).
- Billing has no design yet, as the card's option said.
- **Requirement on E0.9 ★.** The option the owner chose on the card reads "billing meters are redesigned in E0.9". The rule was asked in owner-queue entry E0.6-31 and answered with the recommended set ([ADR-0068](0068-metering-rule-web-sealing-and-web-claim.md)): no meter tells a component more than the architecture allows.
