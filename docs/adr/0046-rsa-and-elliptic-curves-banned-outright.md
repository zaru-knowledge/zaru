# ADR-0046: RSA and elliptic curves are banned outright

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-1; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)). **Changed in part by [ADR-0076](0076-no-elliptic-curve-signatures-anywhere.md):** the exception for the compat-mode ES256 token ends; the TLS exception stands.
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-1 (finding F-01); answered on the hive ASK board, card HAG-15.

## Context

`architecture.md` (Cryptographic baseline) bans RSA, finite-field and elliptic-curve DH/DSA "as a sole protection", and D-011 says hardware P-256 keys are "never the only protection". Both read as allowing them as an extra layer. `CLAUDE.md` (Non-negotiables) says "No RSA, no finite-field or elliptic-curve DH/DSA" and names TLS and the compat-mode ES256 token as the only classical pieces allowed. Entry E0.6-1 asked which reading holds.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:25:00Z). The question as the card asked it:

> **May RSA or elliptic-curve crypto be used as an extra layer that nothing depends on, or is it banned outright?** `architecture.md` and D-011 read as allowing an extra layer; `CLAUDE.md` allows only TLS and the compat ES256 token.
>
> Blocks library selection (E1.1) and whether a Secure Enclave or StrongBox P-256 key may be used at all (E3.1).

The owner's answer, word for word:

> Banned outright
>
> Note: We must assume that current day popular encryption methods are obsolete and have to rely on stronger encryption; thereby banning outright.

The option the owner chose, as the card showed it, word for word:

> **Banned outright**
>
> Except TLS and the compat token. One rule a lint can check, matches D-007. No hardware P-256 key even as a second layer; one line in `architecture.md` needs fixing.

It matches option A of the entry.

## How it is applied (agent reading, not owner words)

The chosen option names two exceptions, TLS and the compat token; the owner's note does not mention them. This record reads the note as the owner's reason for the choice and keeps the two exceptions the option names. Removing either would change D-010 and D-012 and needs the owner.

## Consequences

- No RSA and no elliptic-curve or finite-field DH/DSA anywhere, apart from TLS and the compat-mode ES256 token, as the chosen option names. The option says this is "One rule a lint can check". Since [ADR-0076](0076-no-elliptic-curve-signatures-anywhere.md) the only exception left is TLS.
- E3.1: no Secure Enclave or StrongBox P-256 key, even as a second layer (the option's own words: "No hardware P-256 key even as a second layer").
- E1.1 may pin no library for these algorithms, apart from the TLS stack that D-010 keeps as hygiene. (Before ADR-0076 the compat ES256 signer of E5.4 and E5.5 was a second exception; it is no longer.) A lint for this rule must allow TLS. Other questions still bear on E1.1 (for example E0.6-19, E0.6-20 and owner-queue entry H4-2).
- `architecture.md` (Cryptographic baseline, "as a sole protection") needs fixing, as the option says. D-011's wording "never the only protection" also reads as allowing an extra layer; changing it is a `decisions.md` change for the owner to approve (stop condition 3). Neither doc is edited on this branch; the proposed text is in the [second fix report](../reviews/e0.6-threat-model/4-fix-report-2.md).
