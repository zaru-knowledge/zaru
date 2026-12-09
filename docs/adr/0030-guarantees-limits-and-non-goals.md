# ADR-0030: Guarantees, accepted limits and non-goals

- **Status:** Proposed. Records `architecture.md` as written by the owner on 2026-12-08. It becomes Accepted when the pull request that adds it has merged and the consultants have reviewed it ([ADR-0054](0054-status-of-restating-adrs.md)). `architecture.md` binds meanwhile.
- **Date:** 2026-12-08
- **Source:** [docs/architecture.md](../architecture.md), Guarantees. Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right, except where a later owner answer, recorded in an Accepted ADR, changes the section. There neither text simply wins: until `architecture.md` is edited, a task touching that point stops and asks the owner (`CLAUDE.md`, stop condition 10).

- **Changed by [ADR-0043](0043-client-code-delivery-non-goal.md):** client-code delivery by stores, registries and operating systems becomes a fourth non-goal, with a required check.
- **Changed by [ADR-0044](0044-web-lower-assurance-stated.md):** on the web, until E12.11, D-002 holds only if the code server and TLS are honest.
- **Changed by [ADR-0056](0056-integrity-rollback-availability-non-goal-for-mvp.md):** integrity, rollback and availability are a non-goal for the MVP.
- **Changed by [ADR-0076](0076-no-elliptic-curve-signatures-anywhere.md):** no elliptic-curve signatures anywhere; the compat-mode ES256 token, and with it accepted limit (1) and the third non-goal as written, no longer have a basis.

## Context

D-002 promises full zero knowledge both ways, D-003 accepts three limits, and D-004 sets the attacker. The architecture has to turn those into properties that can be tested.

## Decision

Plaintext and long-term secrets exist only on a user's unlocked device. Every layer beyond the device holds only ciphertext, commitments or proofs. Nothing load-bearing rests on number theory, so an attacker who can factor and solve discrete logs gains nothing (D-004).

Five properties, each tested by the red team (E13):

1. **No server-side plaintext.** No Zaru service, operator or admin holds a key that decrypts user data. Compromising the whole cloud yields ciphertext only.
2. **No number-theory dependence.** Every key exchange, signature, proof and hash uses lattice-, code- or hash-based constructions, or symmetric crypto.
3. **Anonymous sign-in.** Zaru can't tell which user signed in. In strict mode it doesn't learn that a sign-in happened at all.
4. **Private access.** Zaru can't tell which records a user reads (PIR) or whose records are written (anonymous, rate-limited, append-only writes at random addresses). IP addresses are hidden by an OHTTP relay.
5. **Layer isolation.** Each component holds its own keys. Breaking one component (by bug, insider or cryptanalysis) decrypts nothing else.

**Accepted limits** (D-003): in compatibility mode the issuer sees the per-app pseudonym, the app and the time. The app a user signs into knows that user. Abuse is limited anonymously, never blocked by identity.

**Non-goals:** protecting a device that is compromised while unlocked; hiding that Zaru is being used from a network observer; protecting compatibility-mode tokens against the D-004 attacker.

## Consequences

- The red-team suites map to the properties: primitives (E13.2), ZK soundness (E13.3), anonymity (E13.4), protocol (E13.5).
- `architecture.md` (Residual risks) lists what stays: lattice and code cryptanalysis, endpoint compromise, traffic analysis, side channels, web clients, compatibility mode.
- [docs/threat-model.md](../threat-model.md) maps D-002 and D-003, clause by clause, to these properties, and records where the docs leave a guarantee unstated (findings F-02, F-06, F-07 and F-15).
- On 2026-12-09 the owner answered three of those. D-012's strict-mode wording stands ([ADR-0041](0041-strict-mode-wording-stands.md)). The integrity of client code as delivered by app stores, package registries and operating systems becomes a fourth non-goal, with a required check ([ADR-0043](0043-client-code-delivery-non-goal.md)). The web's lower assurance is to be stated ([ADR-0044](0044-web-lower-assurance-stated.md)). `architecture.md` has not yet been changed to match; that edit goes through the protected-path process.
