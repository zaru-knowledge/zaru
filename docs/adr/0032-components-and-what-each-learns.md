# ADR-0032: Components and what each learns

- **Status:** Proposed. Records `architecture.md` as written by the owner on 2026-12-08. It becomes Accepted when the pull request that adds it has merged and the consultants have reviewed it ([ADR-0054](0054-status-of-restating-adrs.md)). `architecture.md` binds meanwhile.
- **Date:** 2026-12-08
- **Source:** [docs/architecture.md](../architecture.md), Components; What each component learns. Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right, except where a later owner answer, recorded in an Accepted ADR, changes the section. There neither text simply wins: until `architecture.md` is edited, a task touching that point stops and asks the owner (`CLAUDE.md`, stop condition 10).

- **Changed by [ADR-0076](0076-no-elliptic-curve-signatures-anywhere.md):** the identity service no longer issues an ES256 compatibility-mode token.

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
- The anonymity red team is E13.4: cross-session linkability, split-view roots, size and timing correlation through OHTTP, revocation and enrollment leaks, and nullifier reuse. No doc says that this table defines what counts as a break for that suite.
- [docs/threat-model.md](../threat-model.md) records three places where other docs imply a component learns more than its row says (findings F-02 and F-03) or where a boundary is not drawn (finding F-04). The owner answered F-02 and F-03 on 2026-12-09: D-012's wording stands ([ADR-0041](0041-strict-mode-wording-stands.md)), and the architecture stands against per-tenant metering ([ADR-0042](0042-architecture-stands-on-tenants-and-metering.md)). F-04: one account per app, on each device ([ADR-0047](0047-one-account-per-app-on-each-device.md)); whether the host app is trusted with its own account's keys is open, research first ([ADR-0073](0073-host-app-trust-research-first.md)).
