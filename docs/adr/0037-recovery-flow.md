# ADR-0037: Recovery flow from the printed kit

- **Status:** Proposed. Records `architecture.md` as edited on 2026-12-09 to match the owner's answers (docs sync 1 and docs sync 2). It becomes Accepted when the pull request that adds it has merged and the consultants have reviewed it ([ADR-0054](0054-status-of-restating-adrs.md)). `architecture.md` binds meanwhile.
- **Date:** 2026-12-08; re-synced 2026-12-09 (docs sync 2)
- **Source:** [docs/architecture.md](../architecture.md), Recovery (MVP). Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right, except where a later owner answer, recorded in an Accepted ADR, changes the section. There neither text simply wins: until `architecture.md` is edited, a task touching that point stops and asks the owner (`CLAUDE.md`, stop condition 10). Text marked *(proposed D-0xx)* rests on a row of the proposed batch in `decisions.md` and binds only once the owner approves that row.

- **Folded in by the re-sync:** [ADR-0047](0047-one-account-per-app-on-each-device.md) (a recovery kit per app) and HAG-75 (a new data-key epoch and a new kit after recovery; proposed D-042, D-015). These answers are now part of the Decision below.

## Context

D-015 makes the printed kit the only backup in the MVP. The kit holds `k_id` and the current `k_data` epoch ([ADR-0033](0033-device-key-hierarchy.md)).

## Decision

1. The user restores `k_id` and `k_data` from the printed kit on a new device.
2. The client derives every earlier device secret and publishes their revocation tags.
3. It starts a new `k_data` epoch from fresh randomness, prompts a new kit (proposed D-042, D-015), and enrolls the new device.

Losing every device and the kit means the account is lost (D-015).

## Consequences

- Built in E7.2 ★ (restore, revoke, renew, enroll), on the kit (E7.1), revocation non-membership (E2.3) and enrollment (E5.1). The widget is `ZaruRecoveryKit` (E8.7).
- The revocation tag is `SHAKE256("rev" ‖ s_d)` with non-membership proved in the circuit, a candidate direction under open problem OP-1.
- The red team attacks recovery-kit misuse and stolen-device scenarios (E13.5). The formal model covers recovery (E10.1).
- The kit alone is enough to restore the account (step 1), and its passphrase is optional (`architecture.md`, Keys on the device). An older kit opens only data written before the renewal that followed it (proposed D-015).
- Findings F-17 and F-21 of [docs/threat-model.md](../threat-model.md) went to E0.9 ([ADR-0053](0053-twelve-smaller-threats-go-to-e0-9.md), [ADR-0060](0060-key-holder-lockout-under-op-3.md)).
