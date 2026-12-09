# ADR-0076: No elliptic-curve signatures anywhere in Zaru

- **Status:** Accepted. Records the owner's answer to owner-queue entry PLAN-1; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)). Changes in part [ADR-0046](0046-rsa-and-elliptic-curves-banned-outright.md): its exception for the compat-mode ES256 token ends.
- **Date:** 2026-12-09
- **Source:** owner-queue entry PLAN-1, from the plan review the owner asked for on 2026-12-09; answered on the hive ASK board, card HAG-68. Bears on D-003(1), D-008, D-012, [ADR-0046](0046-rsa-and-elliptic-curves-banned-outright.md) and plan tasks E5.4 and E5.5.

## Context

Compatibility mode lets a backend accept a standard OIDC token with no new code. D-012 defines it as "a standard ES256 compact JWT plus a detached ML-DSA-87 signature", documented as "classical security only". It is the only part of Zaru that uses an elliptic-curve signature, and ADR-0046 kept it as one of two exceptions to the ban (the other is TLS).

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T15:12:47.399Z). The question as the card asked it:

> **Should compatibility mode stay in the first release?** It lets a backend accept a standard sign-in token (OIDC) with no new code. It is the only part of Zaru that uses an elliptic-curve signature (ES256), it is documented as classical security only, and it is why Zaru sees the per-app pseudonym, the app and the time (D-003, limit 1). You have since banned elliptic curves outright (HAG-15), with this token kept as an exception.
>
> Without it there is one sign-in mode, strict, where Zaru is not contacted at all. The cost: a developer must add the Zaru server SDK (Rust or Node) to their backend to verify a sign-in.

The owner's answer, word for word:

> No elliptic-curve signatures in Zaru at all. We must be quantum secure.

The answer is free text and names no option. The card's options, as the card showed them:

Option 1 (the card recommended it):

> **Move it out of the first release**
>
> Strict mode only for now. Compatibility can return later as an option behind the same SDK interface. D-012 and the plan change; the wording comes to you.

Option 2:

> **Drop it for good**
>
> No classical-security path, ever. Developers always verify with a Zaru server SDK.

Option 3:

> **Keep it in the first release**
>
> As planned: two modes, with the token labelled classical security only.

## How it is applied (agent reading, not owner words)

- The ES256 exception of ADR-0046 ends for good: no elliptic-curve signature anywhere in Zaru, including the compat-mode token.
- The TLS exception of ADR-0046 is untouched. The answer speaks of signatures, and TLS is kept as hygiene only (D-010); whether a TLS stack's own elliptic-curve use is affected is not read into the answer.
- Compatibility mode as D-012 defines it (a standard ES256 compact JWT plus a detached ML-DSA-87 signature) cannot exist without ES256. Whether a different compatibility path may return later, for example with a post-quantum signature alone, is not settled by the answer and goes to the owner with the D-012 wording.
- The answer names none of the card's options, so this record does not say whether compatibility mode is deferred or dropped for good.

## Consequences

- No task may build or pin an ES256 signer. E5.4 (OIDC provider, "ES256 compact JWT plus a detached ML-DSA-87 signature") cannot be built as written, and E5.5 holds no ES256 key.
- Edits this implies, none made here: D-003 (limit 1 exists only for compatibility mode), D-008 (tokens), D-012 (two integration modes), `architecture.md` (Cryptographic baseline :46, Identity service and the compat sign-in flow, Non-goals, Residual risks), plan E5.4, E5.5 and milestone M2 ("OIDC compatibility"). `decisions.md` changes need the owner's approval (stop condition 3). The list is in the [second fix report](../reviews/e0.6-threat-model/4-fix-report-2.md). Until those docs change, a task that touches compatibility mode stops (stop condition 10).
- Strict mode becomes the only sign-in mode in the docs' current terms. Its open questions stay open: [ADR-0074](0074-strict-mode-backend-key-research-first.md) and [ADR-0075](0075-strict-mode-traffic-research-first.md).
