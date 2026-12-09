# ADR-0042: The architecture stands: Zaru attributes no read, write or sign-in to a tenant

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-3.
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-3 (finding F-03); answered on the hive ASK board, card HAG-23.

## Context

`product.md` counts monthly active pseudonyms "from nullifier volume", says "ciphertext namespaces are per tenant", and meters storage and private reads per developer. `architecture.md` says the vault learns only write volume per epoch, the PIR service only query load per shard, that reads need no authorization, and that in strict mode the backend, not Zaru, stores the nullifier. `architecture.md` ranks above `product.md`.

## Decision

Decided by the owner on 2026-12-09. The answer, word for word:

> The architecture stands

That is option A of the entry. Its text, word for word:

> **A. The architecture stands.** Zaru attributes no read, write or sign-in to a tenant; the meters in `product.md` are redesigned to fit.

## Consequences

- "What each component learns" in `architecture.md` holds as written for the vault store and the PIR service. No tenant-visible leak is added beside D-003.
- The anonymity set stays global. OP-4 and OP-7 are analysed on that basis, and PIR shards (E11.2) are not per tenant.
- E5.6, E6.1 and E9.4 must not attribute a read, a write or a strict-mode sign-in to a tenant.
- `product.md` must change: the per-tenant ciphertext namespaces (Provider architecture) and the three meters (Pricing). It is not edited on this branch; the edits are listed in the E0.6 fix report.
- Billing has no design yet. The owner accepted that with option A.
- Not answered: which task redesigns the meters, and under what rule. The entry's recommendation named E0.9 and a rule; the answer chose option A and did not mention either. Raised as owner-queue entry E0.6-31.
