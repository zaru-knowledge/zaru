# ADR-0036: Pairing a second device

- **Status:** Proposed. Records `architecture.md` as written by the owner on 2026-12-08. It becomes Accepted when the pull request that adds it has merged and the consultants have reviewed it ([ADR-0054](0054-status-of-restating-adrs.md)). `architecture.md` binds meanwhile. Open problem OP-2 still applies.
- **Date:** 2026-12-08
- **Source:** [docs/architecture.md](../architecture.md), Pairing a second device. Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right, except where a later owner answer, recorded in an Accepted ADR, changes the section. There neither text simply wins: until `architecture.md` is edited, a task touching that point stops and asks the owner (`CLAUDE.md`, stop condition 10).

- **Changed by [ADR-0057](0057-pairing-key-exchange-plus-qr-secret.md):** besides the key exchange, a 256-bit secret travels only in the QR code and is mixed in with SHAKE256, so both must fall.
- **Changed by [ADR-0064](0064-deceptive-pairing-qr-in-scope.md):** a deceptive QR code is in scope.
- **Changed by [ADR-0047](0047-one-account-per-app-on-each-device.md):** a pairing per app.

## Context

A second device needs the account keys. A Classic McEliece public key (~1 MB, D-007) doesn't fit in a QR code, and no server may handle account keys.

## Decision

1. The new device shows a QR code holding a 32-byte commitment to its ephemeral hybrid public key, a rendezvous address and a short authentication string seed.
2. The keys travel over OHTTP through the rendezvous mailbox.
3. The existing device checks them against the QR commitment, confirms the short authentication string, and sends `k_id` and `k_data` over the hybrid channel.
4. The new device enrolls its own leaf.

No server ever handles account keys.

## Consequences

- Built in E3.3 ★ for phone-to-phone and phone-to-web pairing, on the hybrid KEM (E1.2) and the OHTTP client (E14.1). The widget is `ZaruPairDevice` (E8.7).
- The new device's enrollment is authorized per open problem OP-2 (E5.1).
- The red team attacks pairing man-in-the-middle (E13.5). The formal model covers pairing (E10.1).
- The account keys cross a KEM-protected channel here, which bears on D-009 ([docs/threat-model.md](../threat-model.md), finding F-16). A QR code that a user is tricked into scanning is not covered by the commitment or the authentication string (finding F-25). The owner answered both: pairing adds a secret carried only in the QR code ([ADR-0057](0057-pairing-key-exchange-plus-qr-secret.md)), and a deceptive QR code is in scope ([ADR-0064](0064-deceptive-pairing-qr-in-scope.md)).
