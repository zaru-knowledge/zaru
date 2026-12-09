# ADR-0043: Client-code delivery by stores, registries and operating systems is a non-goal, with a required check

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-6.
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-6 (finding F-06); answered on the hive ASK board, card HAG-24.

## Context

`architecture.md` (Cryptographic baseline) says two classical pieces remain, TLS and the compat ES256 signature, and neither is load-bearing. Apps reach users through app stores, and SDKs reach developers through package registries. Both rest on classical signatures and TLS, and they decide what code runs. The log carries release hashes (D-019) and E10.5 lets anyone verify SDK binaries, but no doc said who must, and delivery was not among the non-goals.

## Decision

Decided by the owner on 2026-12-09. The answer, word for word:

> Non-goal, plus a required check

The question as the card asked it:

> **Does Zaru claim anything about the integrity of client code as delivered by app stores, package registries and operating systems?** Those rest on classical signatures and decide what code runs. The docs neither claim it nor list it as a non-goal.

The option the owner chose, as the card showed it, word for word:

> **Non-goal, plus a required check**
>
> The developer build verifies SDK artifacts against the release log. Closes the path from Zaru to the developer, not from the store to the user. Tooling work.

It matches option B of the entry, which builds on option A; their text, which the card did not show in this form (entry text, not owner words):

> **A. Declare it a non-goal** and say so beside the other three.

> **B. A, plus a required check:** the developer's build verifies SDK artifacts against the release log.

## Consequences

- Zaru claims nothing about the integrity of client code as delivered by app stores, package registries and operating systems. This is a fourth non-goal, to be stated beside the other three in `architecture.md` (Guarantees). That doc is a protected path and is not edited on this branch; the edit is listed in the [first fix report](../reviews/e0.6-threat-model/2-fix-report.md) and, updated, in the [second fix report](../reviews/e0.6-threat-model/4-fix-report-2.md).
- Property 2, "no number-theory dependence", then carries that caveat (entry text: the card's option did not mention it). The owner gave no wording for it.
- **Required check.** The developer's build verifies SDK artifacts against the release log. The entry listed E10.5, E9.3 (`zaru log verify`), E9.5 and E12.11 as the tasks this bears on. Which task makes the developer's build run the check was asked in owner-queue entry E0.6-33; the owner answered that E10.5 owns it ([ADR-0070](0070-e10-5-owns-the-sdk-build-check.md)).
- Until witnesses exist (M4) the operator holds both the release key (D-020) and the log, so the check verifies against a log only the operator controls (threat model, section 7).
- The check closes the path from Zaru to the developer. It does not cover delivery from the app store to the user.
- This answer covers delivery only. The build pipeline, third-party dependencies and the release-signing key were a separate finding ([docs/threat-model.md](../threat-model.md), F-27); the owner answered "In scope" ([ADR-0065](0065-build-pipeline-dependencies-release-key-in-scope.md)).
- A lasting rule: the proposed `decisions.md` entry is in the [first fix report](../reviews/e0.6-threat-model/2-fix-report.md) for the owner to approve (H7).
