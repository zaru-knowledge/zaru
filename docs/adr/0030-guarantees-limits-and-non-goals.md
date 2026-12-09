# ADR-0030: Guarantees, accepted limits and non-goals

- **Status:** Accepted. Records `architecture.md` as written by the owner on 2026-12-08.
- **Date:** 2026-12-08
- **Source:** [docs/architecture.md](../architecture.md), Guarantees. Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right.

## Context

D-002 promises full zero knowledge both ways, D-003 accepts three limits, and D-004 sets the attacker. The architecture has to turn those into properties that can be tested.

## Decision

Plaintext and long-term secrets exist only on a user's unlocked device. Every layer beyond the device holds only ciphertext, commitments or proofs.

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
