# ADR-0037: Recovery flow from the printed kit

- **Status:** Proposed. Records `architecture.md` as written by the owner on 2026-12-08. It becomes Accepted when the pull request that adds it has merged and the consultants have reviewed it ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md), cautious reading). `architecture.md` binds meanwhile. Open problems OP-1 and OP-3 still apply.
- **Date:** 2026-12-08
- **Source:** [docs/architecture.md](../architecture.md), Recovery (MVP). Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right.

## Context

D-015 makes the printed kit the only backup in the MVP. The kit holds `k_id` and `k_data` ([ADR-0033](0033-device-key-hierarchy.md)).

## Decision

1. The user restores `k_id` and `k_data` from the printed kit on a new device.
2. The client derives every earlier device secret and publishes their revocation tags.
3. It rotates `k_data`, where OP-3 allows, and enrolls the new device.

Losing every device and the kit means the account is lost.

## Consequences

- Built in E7.2 ★ (restore, revoke, rotate, enroll), on the kit (E7.1), revocation non-membership (E2.3) and enrollment (E5.1). The widget is `ZaruRecoveryKit` (E8.7).
- The revocation tag is `SHAKE256("rev" ‖ s_d)` with non-membership proved in the circuit, a candidate direction under open problem OP-1.
- The red team attacks recovery-kit misuse and stolen-device scenarios (E13.5). The formal model covers recovery (E10.1).
- The kit alone is enough to restore the account (step 1), and its passphrase is optional (`architecture.md`, Keys on the device).
- Publishing several revocation tags together, followed by one enrollment, may link those devices to each other and to the new leaf. That sits inside OP-1 but its notes do not name it ([docs/threat-model.md](../threat-model.md), finding F-17).
- Step 2 works for whoever holds the account keys, not only the owner. No doc says what stops a thief who holds them from revoking the owner's devices (finding F-21).
