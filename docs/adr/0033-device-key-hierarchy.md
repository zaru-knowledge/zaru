# ADR-0033: Keys on the device

- **Status:** Proposed. Records `architecture.md` as written by the owner on 2026-12-08. It becomes Accepted when the pull request that adds it has merged and the consultants have reviewed it ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md), cautious reading). `architecture.md` binds meanwhile. The derivation of the device secret is still open (OP-1).
- **Date:** 2026-12-08
- **Source:** [docs/architecture.md](../architecture.md), Keys on the device. Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right.

## Context

Plaintext and long-term secrets exist only on the user's device ([ADR-0030](0030-guarantees-limits-and-non-goals.md)). D-009 keeps a user's own data under symmetric keys only. D-011 requires hardware-bound symmetric sealing. D-015 makes the printed kit the only backup.

## Decision

| Key | Derived from | Used for | Rotates |
|---|---|---|---|
| Identity key `k_id` (256-bit) | Generated at account creation | Per-app pseudonyms `P = SHAKE256("sub" ‖ k_id ‖ app_id)` | Never. Rotating it changes every app's `sub` |
| Data root key `k_data` (256-bit) | Generated at account creation | Collection keys → per-record keys (SHAKE256 KDF); record addresses | After device compromise (E3.2) |
| Device secret `s_d` | Derived per device and epoch from the account keys (exact derivation per OP-1) | Leaf commitment in the membership tree | When any device is revoked |
| Sealing key | Hardware-bound AES-256 (Keychain / Keystore / WebAuthn PRF) | Seals the keys above at rest | Per platform policy |

The printed recovery kit encodes `k_id` and `k_data`. It can optionally be encrypted under an Argon2id-hardened passphrase.

## Consequences

- Built as `AccountKeys` with create, seal, unseal and rotate (E3.2 ★), on top of platform sealing (E3.1 ★). The kit generator is E7.1.
- `k_id` never rotates, so whoever extracts it keeps it. What that person can still do, and what rotating `k_data` costs, is open problem OP-3.
- Because `s_d` is derived from the account keys, the kit can revoke every device (OP-1). How a new device's enrollment is authorized is open problem OP-2.
- `sdk/**/keys` is a protected path (`CLAUDE.md`, Merge policy).
- The docs do not say whether one account's keys serve several apps on a device, or what the host app may see of them ([docs/threat-model.md](../threat-model.md), finding F-04).
