# ADR-0065: The build pipeline, dependencies and the release key are in scope

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-27; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-27 (finding F-27); answered on the hive ASK board, card HAG-43.

## Context

The docs name controls (signed artifacts, an SBOM and a reproducibility check in E0.2; reproducible builds and a signed release log in E10.5; pinned crypto libraries; a key ceremony) but no attacker they answer. The required check of [ADR-0043](0043-client-code-delivery-non-goal.md) trusts the release log.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:35:30Z). The question as the card asked it:

> **Does Zaru claim anything against an attacker who controls the CI pipeline, a third-party dependency or the release-signing key?** The docs name controls (signed artifacts, reproducible builds, the release log) but no attacker they answer, and not who must reproduce a build before its hash enters the log. Your answer on HAG-24 relies on that log.

The owner's answer, word for word:

> In scope

The option the owner chose, as the card showed it, word for word:

> **In scope**
>
> E0.2 and E10.5 must state who reproduces a build, how dependencies are controlled and which key signs releases. More work and one more red-team suite.

It matches option A of the entry.

## Consequences

- The CI pipeline, third-party dependencies and the release-signing key are inside the threat model.
- **Requirement on E0.2 and E10.5.** They must state who reproduces a build, how dependencies are controlled and which key signs releases (the option's words).
- One more red-team suite, as the option says. The required check of [ADR-0043](0043-client-code-delivery-non-goal.md) then rests on a log with a stated defence.
