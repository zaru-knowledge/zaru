# ADR-0043: Client-code delivery by stores, registries and operating systems is a non-goal, with a required check

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-6.
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-6 (finding F-06); answered on the hive ASK board, card HAG-24.

## Context

`architecture.md` (Cryptographic baseline) says two classical pieces remain, TLS and the compat ES256 signature, and neither is load-bearing. Apps reach users through app stores, and SDKs reach developers through package registries. Both rest on classical signatures and TLS, and they decide what code runs. The log carries release hashes (D-019) and E10.5 lets anyone verify SDK binaries, but no doc said who must, and delivery was not among the non-goals.

## Decision

Decided by the owner on 2026-12-09. The answer, word for word:

> Non-goal, plus a required check

That is option B of the entry, which builds on option A. Their text, word for word:

> **A. Declare it a non-goal** and say so beside the other three.

> **B. A, plus a required check:** the developer's build verifies SDK artifacts against the release log.

## Consequences

- Zaru claims nothing about the integrity of client code as delivered by app stores, package registries and operating systems. This is a fourth non-goal, to be stated beside the other three in `architecture.md` (Guarantees). That doc is a protected path and is not edited on this branch; the edit is listed in the E0.6 fix report.
- Property 2, "no number-theory dependence", then carries that caveat. The owner accepted it with the option.
- **Required check.** The developer's build verifies SDK artifacts against the release log. The entry listed E10.5, E9.3 (`zaru log verify`), E9.5 and E12.11 as the tasks this bears on. Which task makes the developer's build run the check is not settled here.
- The check closes the path from Zaru to the developer. It does not cover delivery from the app store to the user.
- This answer covers delivery only. The build pipeline, third-party dependencies and the release-signing key are a separate open finding ([docs/threat-model.md](../threat-model.md), F-27; owner-queue entry E0.6-27).
- A lasting rule: the proposed `decisions.md` entry is in the E0.6 fix report for the owner to approve.
