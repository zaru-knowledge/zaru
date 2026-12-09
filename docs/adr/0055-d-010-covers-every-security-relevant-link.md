# ADR-0055: D-010 covers every security-relevant link

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-14; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-14 (finding F-14); answered on the hive ASK board, card HAG-31.

## Context

D-010 says every request is encrypted and authenticated at the app layer, and `CLAUDE.md` says "Never rely on TLS for confidentiality or authentication (D-010)" with no limit of scope. `architecture.md` describes app-layer protection for client traffic only. D-020 puts signing keys in each cloud's KMS, and no doc says how a call to the KMS is authenticated without TLS.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:34:40Z). The question as the card asked it:

> **Does D-010 apply to a service call to the KMS (key management service), calls between services, and a backend fetch of log roots?** If a signing request to the KMS rests on TLS, the D-004 attacker on that path could get a forged log head signed.
>
> Note: `CLAUDE.md` says "never rely on TLS for confidentiality or authentication" with no scope limit, so the client-traffic-only option would contradict it as written and that line would need changing.

The owner's answer, word for word:

> Every security-relevant link

The option the owner chose, as the card showed it, word for word:

> **Every security-relevant link**
>
> The E15.2 ADR must show each KMS call is authenticated without relying on TLS, or that KMS cannot hold the key. Consistent with D-004. May rule out a provider KMS.

It matches option A of the entry.

## Consequences

- D-010 covers every security-relevant link: calls to the KMS, calls between services and to storage, and a backend's fetch of log roots (the links the entry listed).
- The E15.2 ADR must show each KMS call is authenticated without relying on TLS, or that KMS cannot hold the key. The option says this "May rule out a provider KMS".
- The `CLAUDE.md` non-negotiable stands as written; no scope is added to it or to D-010.
- Bears on owner-queue entry H2-1 (no managed KMS supports SLH-DSA-SHAKE-256s).
