# ADR-0035: Vault: write, read, query and sync

- **Status:** Proposed. Records `architecture.md` as written by the owner on 2026-12-08. It becomes Accepted when the pull request that adds it has merged and the consultants have reviewed it ([ADR-0054](0054-status-of-restating-adrs.md)). `architecture.md` binds meanwhile. Open problems OP-4 and OP-5 still apply.
- **Date:** 2026-12-08
- **Source:** [docs/architecture.md](../architecture.md), Vault. Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right, except where a later owner answer, recorded in an Accepted ADR, changes the section. There neither text simply wins: until `architecture.md` is edited, a task touching that point stops and asks the owner (`CLAUDE.md`, stop condition 10).

- **Changed by [ADR-0071](0071-delete-levels-chosen-by-the-developer.md):** the developer chooses what a delete means and Zaru offers secure deletion at several levels; D-013's "append-only" wording is to be changed.

## Context

D-002 requires that the server can't learn what a user reads or writes, or whose data it is. D-009 keeps a user's data under symmetric keys. D-013 chooses PIR reads and anonymous append-only writes. D-018 keeps queries on the client.

## Decision

**Write.**

1. Records are encrypted with per-record keys derived from `k_data` (purely symmetric).
2. Records are padded to size buckets: 4 KB, 64 KB, 1 MB, 16 MB.
3. Records are stored at `addr = SHAKE256("addr" ‖ k_coll ‖ seq)`.
4. Each write carries a STARK rate-limit proof: a membership proof plus a per-epoch slot nullifier. It proves "a valid user, within quota" without saying which one.
5. A delete reveals a per-record delete preimage, which links only that record.

**Read.** Clients compute their own addresses and fetch them by PIR, so the server learns that *some* record in a shard was read. Reads need no authorization, because ciphertext without keys is useless.

**Query.** Client-side only.

**Sync (MVP).** Devices walk the deterministic address sequence. Records carry Lamport clocks inside the ciphertext, and the newest write wins per record.

**Sharing** is post-MVP (E6.5), through PIR-read mailboxes, so the social graph isn't visible.

## Consequences

- The store is E6.1 ★, client collections E6.2, PIR reads E6.3, sync E6.4. Padding and the KDF are E1.4. The rate-limit circuit is E2.4 ★.
- PIR cost against the anonymity set is open problem OP-4. Anonymous quotas and deletion without linking a user's records are open problem OP-5.
- Uniform request sizes and timing are E14.3, measured by the anonymity red team (E13.4).
- [docs/threat-model.md](../threat-model.md) records what the docs leave open here: per-tenant metering and namespaces in `product.md` (F-03), no pseudonym on a write to ban (F-12), no bound on reads (F-13), and no stated position on rollback or withheld records (F-15). The owner answered each on 2026-12-09: [ADR-0042](0042-architecture-stands-on-tenants-and-metering.md), [ADR-0051](0051-bans-belong-to-the-app-only.md), [ADR-0052](0052-cheap-anonymous-limit-on-private-reads.md) and [ADR-0056](0056-integrity-rollback-availability-non-goal-for-mvp.md). Deletion: [ADR-0071](0071-delete-levels-chosen-by-the-developer.md).
