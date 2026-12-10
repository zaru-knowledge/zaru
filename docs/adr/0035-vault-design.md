# ADR-0035: Vault: write, read, query, sync and withholding

- **Status:** Proposed. Records `architecture.md` as edited on 2026-12-09 to match the owner's answers (docs sync 1 and docs sync 2). It becomes Accepted when the pull request that adds it has merged and the consultants have reviewed it ([ADR-0054](0054-status-of-restating-adrs.md)). `architecture.md` binds meanwhile.
- **Date:** 2026-12-08; re-synced 2026-12-09 (docs sync 2)
- **Source:** [docs/architecture.md](../architecture.md), Vault. Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right, except where a later owner answer, recorded in an Accepted ADR, changes the section. There neither text simply wins: until `architecture.md` is edited, a task touching that point stops and asks the owner (`CLAUDE.md`, stop condition 10). Text marked *(proposed D-0xx)* rests on a row of the proposed batch in `decisions.md` and binds only once the owner approves that row.

- **Folded in by the re-sync:** [ADR-0071](0071-delete-levels-chosen-by-the-developer.md) (delete levels), [ADR-0056](0056-integrity-rollback-availability-non-goal-for-mvp.md) and HAG-70 (availability only, freshness window, key-change marks; proposed D-037), HAG-75 (per-record destroyable keys; proposed D-042), HAG-70 availability Q4 and Q5 (no export in the MVP, independent operators after M4; proposed D-015, D-047) and HAG-77 DS-4 (one combined vault fingerprint). These answers are now part of the Decision below.

## Context

D-002 requires that the server can't learn what a user reads or writes, or whose data it is. D-009 keeps a user's data under symmetric keys. D-013 chooses PIR reads and anonymous writes. D-018 keeps queries on the client.

## Decision

**Write.**
1. Records are encrypted with per-record keys derived from the current `k_data` epoch, or, at the erase-everything delete level, with a random per-record key (purely symmetric, D-009).
2. Records are padded to size buckets (4 KB, 64 KB, 1 MB, 16 MB).
3. Records are stored at `addr = SHAKE256("addr" ‖ k_coll ‖ seq)`.
4. Each write carries a STARK rate-limit proof: a membership proof plus a per-epoch slot nullifier (E2.4). It proves "a valid user, within quota" without saying which one.
5. A delete reveals a per-record delete preimage, which links only that record.

**Read.** Clients compute their own addresses and fetch them by PIR, so the server learns that *some* record in a shard was read. Reads need no authorization, because ciphertext without keys is useless.

**Query.** Client-side only (D-018).

**Sync (MVP).** Devices walk the deterministic address sequence. Records carry Lamport clocks inside the ciphertext, and the newest write wins per record.

**Withholding and rollback (MVP: availability only, proposed D-037).** The server may delay or hide records; it must never get a device to write new data under a key a thief holds, apart from the residual risks below. In M3:
- *Freshness window W.* A device uploads only while it holds a signed log head no older than W; otherwise writes wait, encrypted, on the device. W defaults to 15 minutes; the developer may set up to 24 hours.
- *Key-change marks.* Each data-key renewal or revocation appends an anonymous mark to the public log. Outsiders see only "some account changed keys at 14:02"; the user's other devices look for the next mark.
- *Alarm.* A device accepts a new data key only if it matches the logged mark; otherwise it stops uploading and tells the user to re-pair or restore from the kit.
- *Device-side checks.* High-water marks and hash-chained version vectors inside records detect rollback of anything a device has seen; each device keeps its own encrypted copy and re-uploads lost records.

Example: a user removes a stolen phone at 14:00 and the app renews `k_data`. If the server hides that mark from the user's tablet, the tablet's head goes stale after W and it stops uploading, so the thief's copy of the old key opens nothing written after the renewal (writes inside W are the stated exception).

Residual risks, stated (research §4):
- within W, a device may still upload under a key changed less than W ago;
- before M4, a server that singles out one device can show it a split view of the log without the mark, until witnesses arrive;
- against a thief holding every account key, the M3 defence is detection plus re-pairing; prevention for devices the thief never touched is later work.

Later: a vault fingerprint in the log at M4, one combined root over all vaults that the developer chooses whether apps check (HAG-77 DS-4), proves rollback of records a device never saw; copies at independent storage operators after M4 (proposed D-047). No user-held data export in the MVP (proposed D-015). Design: [research/availability-rollback.md](../research/availability-rollback.md).

**Sharing (post-MVP, E6.5).** Through PIR-read mailboxes, so the social graph isn't visible.

## Consequences

- The store is E6.1 ★, client collections E6.2, PIR reads E6.3, sync E6.4. Padding and the KDF are E1.4. The rate-limit circuit is E2.4 ★. The M3 availability set (freshness window, key-change marks, alarm, device-side checks) and the vault fingerprint (E4.5 ★, M4) are planned in `implementation-plan.md`.
- PIR cost against the anonymity set is open problem OP-4. Anonymous quotas and deletion without linking a user's records are open problem OP-5. D-013's wording on deletes waits on E0.9 ([ADR-0071](0071-delete-levels-chosen-by-the-developer.md)).
- Uniform request sizes and timing are E14.3, measured by the anonymity red team (E13.4).
- [docs/threat-model.md](../threat-model.md) findings F-03, F-12, F-13 and F-15 are answered ([ADR-0042](0042-architecture-stands-on-tenants-and-metering.md), [ADR-0051](0051-bans-belong-to-the-app-only.md), [ADR-0052](0052-cheap-anonymous-limit-on-private-reads.md), [ADR-0056](0056-integrity-rollback-availability-non-goal-for-mvp.md)).
