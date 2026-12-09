# ADR-0032: Components and what each learns

- **Status:** Accepted. Records `architecture.md` as written by the owner on 2026-12-08.
- **Date:** 2026-12-08
- **Source:** [docs/architecture.md](../architecture.md), Components; What each component learns. Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right.

## Context

Layer isolation ([ADR-0030](0030-guarantees-limits-and-non-goals.md), property 5) needs the system split so that no single component holds enough to break a guarantee.

## Decision

The system has these parts:

- **Rust core**, shared by every SDK: crypto, STARK prover, envelope format, OHTTP client, PIR client and log verifier.
- **OHTTP relay**, run by an independent organization by M4 (D-014). It sees IP addresses but not content.
- **OHTTP gateway**, in the Zaru cloud. It sees content but not IP addresses.
- **Identity service.** Holds the global membership Merkle tree, the revocation set and the nullifier store. In compatibility mode it also runs the OIDC issuer.
- **Vault store.** Append-only padded ciphertext at client-derived addresses.
- **PIR service.** Answers private reads over the vault and over Merkle-path tables.
- **Transparency log.** Publishes membership roots, revocation roots, server keys, the policy list and release hashes, signed with SLH-DSA and later co-signed by witnesses.
- **KMS**, one per cloud.
- **The app's own backend** with the Zaru server SDK, which in strict mode verifies proofs against log-published roots.

What each holds and learns:

| Component | Holds | Learns | Can't learn | If fully breached |
|---|---|---|---|---|
| User device (unlocked) | `k_id`, `k_data`, `s_d` | That user's data | Others' data | That user's data (out of scope) |
| OHTTP relay (independent) | Nothing | Client IPs, request times and sizes | Content, which user, which app | Traffic metadata only |
| OHTTP gateway | Gateway private key | Request contents (already end-to-end encrypted) | IPs, identities | Proofs, ciphertext, nullifiers |
| Identity service | Commitments, revocation set, nullifiers, OIDC signing key (compat) | That some member signed in to app X (compat mode only: `P` and the time) | Which member; anything in strict mode | Attacker mints compat tokens for apps that trust compat mode; ciphertext stays sealed |
| Vault store | Padded ciphertext at random addresses | Write volume per epoch | Content, owner, which record is whose | Encrypted blobs only |
| PIR service | Ciphertext tables | Query load per shard | Which record was read | Encrypted blobs only |
| Transparency log | Public roots and keys, SLH-DSA log key | Nothing private | — | Can try split views; detected by consistency checks and witnesses |
| App backend (strict) | Its own users' pseudonyms | Its own users' sign-ins | Users' activity in other apps | That app's data, as today |

## Consequences

- Each service is its own task: identity (E5), vault (E6), PIR (E11), log (E4), gateway and relay (E14), KMS adapters (E15.2). All start from the privacy-safe service skeleton (E0.4).
- `services/identity`, `services/vault`, `services/pir` and `core/` are protected paths (`CLAUDE.md`, Merge policy).
- The emulator runs every MVP service locally (E9.2).
- The table is the baseline for the anonymity red team (E13.4): anything a component learns beyond its row is a break.
- [docs/threat-model.md](../threat-model.md) records three places where other docs imply a component learns more than its row says (findings F-02 and F-03) or where a boundary is not drawn (finding F-04).
