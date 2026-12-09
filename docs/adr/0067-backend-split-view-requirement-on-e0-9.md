# ADR-0067: Protecting a strict-mode backend against a split view is a requirement on E0.9

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-29; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-29 (finding F-29); answered on the hive ASK board, card HAG-48.

## Context

The backend verifies "against a log-consistent root". The checks that make a root consistent are stated for clients only, and no doc says a backend's requests for roots go through OHTTP.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:37:51Z). The question as the card asked it:

> **Must the server SDK run the same log checks as the client, and must a backend log fetches be hidden from Zaru?** A backend is not anonymous, so a server could show one backend its own view of the log. The checks are stated for clients only.

The owner's answer, word for word:

> A requirement on E0.9

The option the owner chose, as the card showed it, word for word:

> **A requirement on E0.9**
>
> The spec states which log checks the server SDK runs and whether its fetches go through OHTTP. Decided with the HAG-22 work.

It matches option A of the entry.

## Consequences

- **Requirement on E0.9 ★.** The spec states which log checks the server SDK runs and whether its fetches go through OHTTP, decided with the E0.6-2 work ([ADR-0041](0041-strict-mode-wording-stands.md)).
- E12.3 and E5.3 ★ build what E0.9 states.
