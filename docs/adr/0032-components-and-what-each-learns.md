# ADR-0032: Components and what each learns

- **Status:** Proposed. Records `architecture.md` as edited on 2026-12-09 to match the owner's answers (docs sync 1 and docs sync 2). It becomes Accepted when the pull request that adds it has merged and the consultants have reviewed it ([ADR-0054](0054-status-of-restating-adrs.md)). `architecture.md` binds meanwhile.
- **Date:** 2026-12-08; re-synced 2026-12-09 (docs sync 2)
- **Source:** [docs/architecture.md](../architecture.md), Components; What each component learns. Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right, except where a later owner answer, recorded in an Accepted ADR, changes the section. There neither text simply wins: until `architecture.md` is edited, a task touching that point stops and asks the owner (`CLAUDE.md`, stop condition 10). Text marked *(proposed D-0xx)* rests on a row of the proposed batch in `decisions.md` and binds only once the owner approves that row.

- **Folded in by the re-sync:** [ADR-0076](0076-no-elliptic-curve-signatures-anywhere.md) (the identity service issues no tokens), [ADR-0047](0047-one-account-per-app-on-each-device.md) and HAG-63 (the host app row, proposed D-003 (4), D-046), HAG-64 (backend keys recorded in the log for listed apps, proposed D-040), HAG-70 (key-change marks, proposed D-019) and HAG-77 DS-3 (the separate Zaru app after M4). These answers are now part of the Decision below.

## Context

Layer isolation ([ADR-0030](0030-guarantees-limits-and-non-goals.md), property 5) needs the system split so that no single component holds enough to break a guarantee.

## Decision

```
 Device (Flutter app + Zaru core)             Independent party          Zaru cloud (multi-cloud)
 ┌───────────────────────────────┐            ┌──────────────┐           ┌──────────────────────────┐
 │ Rust core: crypto, prover,     │──OHTTP────▶│ OHTTP relay  │──────────▶│ OHTTP gateway            │
 │ envelope, PIR client, log      │ (PQ HPKE)  │ sees IP, not │           │  ├ Identity service      │
 │ verifier                       │            │ content      │           │  ├ Vault store (append)  │
 │ Sealed secrets (hardware AES)  │            └──────────────┘           │  ├ PIR service           │
 └───────────────────────────────┘                                        │  └ Transparency log      │
        │ strict mode: challenge/proof                                    │ KMS (per cloud)          │
        ▼                                                                 └──────────────────────────┘
 App's own backend + Zaru server SDK (verifies proofs against log-published roots)
```

- **Rust core** is shared by every SDK: crypto, STARK prover, envelope format, OHTTP client, PIR client and log verifier.
- **OHTTP relay** is run by an independent organization by M4 (D-014). It sees IP addresses but not content. The gateway sees content but not IPs.
- **Identity service** holds the global membership Merkle tree, the revocation set and the nullifier store. It issues no tokens (compatibility mode is dropped, PLAN-3).
- **Vault store** is append-only padded ciphertext at client-derived addresses.
- **PIR service** answers private reads over the vault and over Merkle-path tables.
- **Transparency log** publishes membership roots, revocation roots, Zaru's server keys, the policy list, release hashes, anonymous key-change marks (from M3) and the backend keys of apps listed on request, signed with SLH-DSA and, from M4, co-signed by witnesses that also sign with SLH-DSA (proposed D-019).
- **Zaru app (optional, developer choice)**: a separate app that holds keys and asks the user before any app uses them (proposed D-046). After M4, once research sizes it (HAG-77 DS-3); the security-chip mode comes in M3.

- **KMS**, one per cloud.

What each holds and learns:

| Component | Holds | Learns | Can't learn | If fully breached |
|---|---|---|---|---|
| User device (unlocked) | `k_id`, `k_data`, `s_d` | That user's data | Others' data | That user's data (out of scope) |
| OHTTP relay (independent) | Nothing | Client IPs, request times and sizes | Content, which user, which app | Traffic metadata only |
| OHTTP gateway | Gateway private key | Request contents (already end-to-end encrypted) | IPs, identities | Proofs, ciphertext, nullifiers |
| Identity service | Commitments, revocation set, nullifiers | That a leaf was enrolled or revoked | Which member signed in, or to which app | Can try to enroll or revoke leaves (OP-2); ciphertext stays sealed |
| Vault store | Padded ciphertext at random addresses | Write volume per epoch | Content, owner, which record is whose | Encrypted blobs only |
| PIR service | Ciphertext tables | Query load per shard | Which record was read | Encrypted blobs only |
| Transparency log | Public roots and keys, key-change marks, listed backend keys, SLH-DSA log key | That *some* account changed keys at a time; which apps chose to be listed | Which account changed keys; unlisted apps | Can try split views; detected by consistency checks and witnesses. Can refuse to record a listed app's key (the app stops within about 7 days) |
| App backend (strict) | Its own users' pseudonyms; its key chain under the developer's master keys | Its own users' sign-ins and the attributes it issued | Users' activity in other apps; which user made an attribute proof (E0.9 designs for this) | That app's data, as today |
| Host app (embeds the SDK) | With default custody, its users' keys for this app | Its users' data in this app | Data in other apps | That app's users' data in that app (proposed D-003 (4)) |

## Consequences

- Each service is its own task: identity (E5), vault (E6), PIR (E11), log (E4), gateway and relay (E14), KMS adapters (E15.2). All start from the privacy-safe service skeleton (E0.4).
- `services/identity`, `services/vault`, `services/pir` and `core/` are protected paths (`CLAUDE.md`, Merge policy).
- The emulator runs every MVP service locally (E9.2).
- The anonymity red team is E13.4: cross-session linkability, split-view roots, size and timing correlation through OHTTP, revocation and enrollment leaks, and nullifier reuse. No doc says that this table defines what counts as a break for that suite.
- [docs/threat-model.md](../threat-model.md) findings F-02, F-03 and F-04 are answered: D-012's strict-mode wording stands, now carried by proposed D-034 ([ADR-0041](0041-strict-mode-wording-stands.md)); Zaru attributes nothing to a tenant (D-030, [ADR-0042](0042-architecture-stands-on-tenants-and-metering.md)); one account per app, on each device ([ADR-0047](0047-one-account-per-app-on-each-device.md)), with the host app trusted with its own account's keys by default (HAG-63, HAG-77 DS-6).
