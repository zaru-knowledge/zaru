# ADR-0036: Pairing a second device

- **Status:** Proposed. Records `architecture.md` as edited on 2026-12-09 to match the owner's answers (docs sync 1 and docs sync 2). It becomes Accepted when the pull request that adds it has merged and the consultants have reviewed it ([ADR-0054](0054-status-of-restating-adrs.md)). `architecture.md` binds meanwhile.
- **Date:** 2026-12-08; re-synced 2026-12-09 (docs sync 2)
- **Source:** [docs/architecture.md](../architecture.md), Pairing a second device. Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right, except where a later owner answer, recorded in an Accepted ADR, changes the section. There neither text simply wins: until `architecture.md` is edited, a task touching that point stops and asks the owner (`CLAUDE.md`, stop condition 10). Text marked *(proposed D-0xx)* rests on a row of the proposed batch in `decisions.md` and binds only once the owner approves that row.

- **Folded in by the re-sync:** [ADR-0057](0057-pairing-key-exchange-plus-qr-secret.md) and D-009 as approved on HAG-58 (a secret carried only in the QR code), [ADR-0064](0064-deceptive-pairing-qr-in-scope.md) (a deceptive QR code is in scope) and [ADR-0047](0047-one-account-per-app-on-each-device.md) (a pairing per app). These answers are now part of the Decision below.

## Context

A second device needs the account keys. A Classic McEliece public key (~1 MB, D-007) doesn't fit in a QR code, and no server may handle account keys.

## Decision

A Classic McEliece public key doesn't fit in a QR code, so:
1. The new device shows a QR code holding a 32-byte commitment to its ephemeral hybrid public key, a rendezvous address and a short authentication string seed.
2. The keys travel over OHTTP through the rendezvous mailbox.
3. The existing device checks them against the QR commitment, confirms the short authentication string, and sends `k_id` and `k_data` under a key derived from the hybrid channel and a secret carried only in the QR code (ADR-0057; D-009 as approved on HAG-58).
4. The new device enrolls its own leaf.

No server ever handles account keys.

## Consequences

- Built in E3.3 ★ for phone-to-phone pairing (phone-to-web follows the web release, M4), on the hybrid KEM (E1.2) and the OHTTP client (E14.1). The widget is `ZaruPairDevice` (E8.7).
- The new device's enrollment is authorized per open problem OP-2 (E5.1).
- The red team attacks pairing man-in-the-middle and deceptive QR codes (E13.5). The formal model covers pairing (E10.1).
- Findings F-16 and F-25 of [docs/threat-model.md](../threat-model.md) are answered ([ADR-0057](0057-pairing-key-exchange-plus-qr-secret.md), [ADR-0064](0064-deceptive-pairing-qr-in-scope.md)).
