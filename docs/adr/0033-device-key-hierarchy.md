# ADR-0033: Keys on the device

- **Status:** Proposed. Records `architecture.md` as edited on 2026-12-09 to match the owner's answers (docs sync 1 and docs sync 2). It becomes Accepted when the pull request that adds it has merged and the consultants have reviewed it ([ADR-0054](0054-status-of-restating-adrs.md)). `architecture.md` binds meanwhile. The derivation of the device secret is still open (OP-1).
- **Date:** 2026-12-08; re-synced 2026-12-09 (docs sync 2)
- **Source:** [docs/architecture.md](../architecture.md), Keys on the device. Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right, except where a later owner answer, recorded in an Accepted ADR, changes the section. There neither text simply wins: until `architecture.md` is edited, a task touching that point stops and asks the owner (`CLAUDE.md`, stop condition 10). Text marked *(proposed D-0xx)* rests on a row of the proposed batch in `decisions.md` and binds only once the owner approves that row.

- **Folded in by the re-sync:** [ADR-0047](0047-one-account-per-app-on-each-device.md) (one `k_id` per app on each device), HAG-75 (data-key epochs, kit reprint, per-record destroyable keys, no rotation of `P`; proposed D-042, D-015), HAG-63 and HAG-77 DS-3 and DS-6 (key custody; proposed D-046, D-003 (4)). These answers are now part of the Decision below.

## Context

Plaintext and long-term secrets exist only on the user's device ([ADR-0030](0030-guarantees-limits-and-non-goals.md)). D-009 keeps a user's own data under symmetric keys only. D-011 requires hardware-bound symmetric sealing. D-015 makes the printed kit the only backup.

## Decision

| Key | Derived from | Used for | Rotates |
|---|---|---|---|
| Identity key `k_id` (256-bit) | Generated at account creation, one per app on each device (ADR-0047) | The app's user id `P = SHAKE256("sub" ‖ k_id ‖ app_id)` | Never: `P` does not rotate (HAG-75 Q4; proposed D-042) |
| Data key `k_data` (256-bit), in epochs | Fresh randomness at account creation and at each renewal | Collection keys → per-record keys (SHAKE256 KDF); record addresses | New epoch after a device is removed or compromised, and after recovery; older records re-locked in the background; a new kit is prompted (proposed D-042) |
| Per-record key (erase-everything delete level only) | Fresh randomness per record, stored only wrapped under an erasable key | One record | Destroyed on delete (proposed D-042; shape chosen by E0.9 and the consultants) |
| Device secret `s_d` | Derived per device and epoch from the account keys (exact derivation per OP-1) | Leaf commitment in the membership tree | When any device is revoked |
| Sealing key | Hardware-bound AES-256 (Keychain / Keystore / WebAuthn PRF) | Seals the keys above at rest | Per platform policy |

The printed recovery kit encodes `k_id` and the current `k_data` epoch (D-015). It can optionally be encrypted under an Argon2id-hardened passphrase. After each data-key renewal the app prompts a new kit; an older kit opens only data written before that renewal (proposed D-015).

**Key custody (developer choice, proposed D-046).** One interface with three modes, all at or above the floor:

| Mode | Where the keys live | Who can read a user's data in this app |
|---|---|---|
| Default: in the app, hardware-sealed | The app's own storage, sealed by device hardware (D-011) | The user, and the app itself (proposed D-003 (4)) |
| Security chip | The sealing and wrapping keys stay in the phone's hardware, and each use needs face or fingerprint. The chip runs only AES and HMAC, so `k_id` and the `k_data` derivations are unsealed in the app's process while in use ([host-app-trust.md](../research/host-app-trust.md) §3, option B) | The user; the app can read keys and data while they are unsealed for use and could copy them then, but cannot unseal them without the user (phones only) |
| Separate Zaru app | The Zaru app, which asks the user before an app uses its keys | The user, per approval |

A spike (E3.6) tests Apple's post-quantum keys in the iPhone security chip, the only route under study to keep more of the work inside the chip; nothing ships from it without the owner (HAG-63 Q3). Design notes: [research/host-app-trust.md](../research/host-app-trust.md).

## Consequences

- Built as `AccountKeys` with create, seal, unseal and renew (E3.2 ★), on top of platform sealing (E3.1 ★). The kit generator is E7.1. Security-chip mode is E3.7 (M3); the separate Zaru app is E3.8 (after M4, research first).
- `k_id` never rotates, so whoever extracts it keeps it. What that person can still do is open problem OP-3; data-key epochs limit what a stolen `k_data` opens to records written before the renewal.
- Because `s_d` is derived from the account keys, the kit can revoke every device (OP-1). How a new device's enrollment is authorized is open problem OP-2.
- `sdk/**/keys` is a protected path (`CLAUDE.md`, Merge policy).
- Finding F-04 of [docs/threat-model.md](../threat-model.md) is answered in both parts: one account per app, on each device ([ADR-0047](0047-one-account-per-app-on-each-device.md)); and by default the host app can read its own users' keys and data in that app, with stronger custody a developer option (HAG-63; HAG-77 DS-6: "Correct").
