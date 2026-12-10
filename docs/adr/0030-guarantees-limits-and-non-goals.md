# ADR-0030: Guarantees, accepted limits and non-goals

- **Status:** Proposed. Records `architecture.md` as edited on 2026-12-09 to match the owner's answers (docs sync 1 and docs sync 2). It becomes Accepted when the pull request that adds it has merged and the consultants have reviewed it ([ADR-0054](0054-status-of-restating-adrs.md)). `architecture.md` binds meanwhile.
- **Date:** 2026-12-08; re-synced 2026-12-09 (docs sync 2)
- **Source:** [docs/architecture.md](../architecture.md), Guarantees. Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right, except where a later owner answer, recorded in an Accepted ADR, changes the section. There neither text simply wins: until `architecture.md` is edited, a task touching that point stops and asks the owner (`CLAUDE.md`, stop condition 10). Text marked *(proposed D-0xx)* rests on a row of the proposed batch in `decisions.md` and binds only once the owner approves that row.

- **Folded in by the re-sync:** [ADR-0043](0043-client-code-delivery-non-goal.md) (client-code non-goal), [ADR-0044](0044-web-lower-assurance-stated.md) and [ADR-0078](0078-no-web-release-until-signed-bundles.md) (web), [ADR-0056](0056-integrity-rollback-availability-non-goal-for-mvp.md) (availability only, now narrowed by proposed D-037), [ADR-0076](0076-no-elliptic-curve-signatures-anywhere.md) (no elliptic-curve signatures, so compatibility mode and accepted limit (1) are gone), and HAG-77 DS-6 ("Correct", confirming limit (4)). These answers are now part of the Decision below.

## Context

D-002 promises full zero knowledge both ways, D-003 accepts its limits, and D-004 sets the attacker. The architecture has to turn those into properties that can be tested.

## Decision

Plaintext and long-term secrets exist only on a user's unlocked device. Every layer beyond the device holds only ciphertext, commitments or proofs. Nothing load-bearing rests on number theory, so an attacker who can factor and solve discrete logs gains nothing (D-004).

These five properties are each tested by the red team (E13):

1. **No server-side plaintext.** No Zaru service, operator or admin holds a key that decrypts user data. Compromising the whole cloud yields ciphertext only.
2. **No number-theory dependence.** Every key exchange, signature, proof and hash uses lattice-, code- or hash-based constructions, or symmetric crypto.
3. **Anonymous sign-in.** Zaru can't tell which user signed in, and it doesn't learn that a sign-in happened at all: strict mode, the only mode, never contacts Zaru (proposed D-034).
4. **Private access.** Zaru can't tell which records a user reads (PIR) or whose records are written (anonymous, rate-limited, append-only writes at random addresses). IP addresses are hidden by an OHTTP relay.
5. **Layer isolation.** Each component holds its own keys. Breaking one component (by bug, insider or cryptanalysis) decrypts nothing else.

**Accepted limits** (D-003): the app a user signs into knows that user. By default the app that embeds the SDK can read its own users' keys and decrypted data in that app, and nothing in other apps; developers may choose stronger key custody (proposed D-003 (4), D-046). Abuse is limited anonymously or banned per pseudonym by the app, never blocked by identity. Compatibility mode, and the limit it carried, are dropped for good (PLAN-3; proposed D-012).

Example: a notes app embeds the SDK with the default custody. A bug in that app could leak its users' notes from that app. It cannot reach the same users' data in a fitness app built on Zaru, because each app has its own account keys (proposed D-033).

**Non-goals:** protecting a device that is compromised while unlocked; hiding that Zaru is being used from a network observer; the integrity of client code as delivered by app stores, package registries and operating systems (D-031, with the build check in E10.5); and, for the MVP, records withheld, rolled back or lost by a malicious server or relay. That last non-goal covers availability only: such a server may delay or hide data, but must never make new data readable by someone else, apart from the residual risks stated under Vault (proposed D-037).

## Consequences

- The red-team suites map to the properties: primitives (E13.2), ZK soundness (E13.3), anonymity (E13.4), protocol (E13.5).
- `architecture.md` (Residual risks) lists what stays: lattice and code cryptanalysis, endpoint compromise, traffic analysis, side channels, web clients, the host app, recorded channel traffic, the freshness window, log time as a clock, and colluding witnesses. Compatibility mode is no longer a residual risk: it is dropped.
- [docs/threat-model.md](../threat-model.md) maps D-002 and D-003, clause by clause, to these properties (findings F-02, F-06, F-07 and F-15, all answered: [ADR-0041](0041-strict-mode-wording-stands.md), [ADR-0043](0043-client-code-delivery-non-goal.md), [ADR-0044](0044-web-lower-assurance-stated.md), [ADR-0056](0056-integrity-rollback-availability-non-goal-for-mvp.md)).
- Limit (4) and the host-app row rest on proposed D-003 (4) and D-046. Until the owner approves them, D-003 as the table states it binds, and a task that depends on the difference stops and asks.
