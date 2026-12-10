# ADR-0038: Transparency log and split-view defence

- **Status:** Proposed. Records `architecture.md` as written by the owner on 2026-12-08. It becomes Accepted when the pull request that adds it has merged and the consultants have reviewed it ([ADR-0054](0054-status-of-restating-adrs.md)). *Note, 2026-12-10: consultant review is replaced by the D-048 review (HAG-82); read "the consultants" here as that review.* `architecture.md` binds meanwhile.
- **Date:** 2026-12-08
- **Source:** [docs/architecture.md](../architecture.md), Transparency and split-view defense. Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right, except where a later owner answer, recorded in an Accepted ADR, changes the section. There neither text simply wins: until `architecture.md` is edited, a task touching that point stops and asks the owner (`CLAUDE.md`, stop condition 10).

No owner answer has changed this section so far.

## Context

A server that shows one user a unique tree root or key can deanonymize that user or substitute keys (D-019). D-010 needs server keys published somewhere clients can check.

## Decision

Every membership root, revocation root, gateway key, OIDC key, policy list and release hash goes into an append-only Merkle log with SLH-DSA-signed heads. Clients:

- keep the last head they verified;
- require consistency proofs;
- refuse to prove against a root they can't link to the head everyone else sees.

From M4, at least two independent witnesses co-sign heads. Without witnesses, a server that shows a single user a unique root could identify that user. Until M4, clients cross-check heads through two separate endpoints, and the red team (E13.4) attacks this directly.

## Consequences

- The log service is E4.1, client verification E4.2 ★, witnesses E4.3 with owner task H10.
- If the log is fully breached, the attacker can try split views; consistency checks and witnesses detect them (`architecture.md`, What each component learns).
- The log key is an SLH-DSA key held in KMS where supported ([ADR-0020](0020-signing-keys-in-cloud-kms.md)).
- Release hashes in the log are the base for reproducible builds (E10.5) and signed web bundles (E12.11).
- The docs do not say who runs the two endpoints, how many roots may be logged, or how a log key is replaced ([docs/threat-model.md](../threat-model.md), findings F-10 and F-17). Nor do they say what holds if the witnesses collude after M4 (F-28), or what protects a strict-mode backend against a split view aimed at it (F-29). The owner answered each on 2026-12-09: [ADR-0049](0049-root-publication-open-problem-for-e0-9.md), [ADR-0053](0053-twelve-smaller-threats-go-to-e0-9.md), [ADR-0066](0066-colluding-witnesses-accepted-cross-check-to-e4-3.md) and [ADR-0067](0067-backend-split-view-requirement-on-e0-9.md).
