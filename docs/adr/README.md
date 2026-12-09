# Architecture decision records

This log holds recorded owner answers and structural implementation choices (`CLAUDE.md`, Read first). It was seeded by task E0.6 from [decisions.md](../decisions.md) and [architecture.md](../architecture.md).

## How to read it

- **Authority.** This log is last in the order of authority. `decisions.md`, the spec, `architecture.md`, the plan and `product.md` all outrank it. A seeded record restates its source and never changes it.
- **Format.** One file per record, `NNNN-short-slug.md`, with Context, Decision and Consequences. Copy [template.md](template.md). The format is recorded in [ADR-0029](0029-adr-log-format.md).
- **Next number:** 0046.
- **Status.** *Proposed*, *Accepted* or *Superseded by NNNN*. The owner's rule is in [ADR-0039](0039-adr-acceptance-and-threat-model-rank.md): a record of an owner answer or decision is Accepted when written; a record of implementation mechanics is Accepted when its pull request merges; a ★ record also needs consultant review; a replaced record is marked "Superseded by NNNN".
- **Before you write one.** If the docs don't settle a question, ask the owner first (D-028). An ADR records the owner's answer, or a structural choice of implementation mechanics. It is never a way to settle a question the docs leave open.

## Records seeded from decisions.md

Record `00NN` restates decision `D-0NN`, with the decision and its reason copied word for word.

| ADR | Title | Status | Source |
|---|---|---|---|
| [0001](0001-product-name-and-handles.md) | Product name and handles | Accepted | D-001 |
| [0002](0002-full-zero-knowledge-both-ways.md) | Full zero knowledge, both ways | Accepted | D-002 |
| [0003](0003-accepted-limits.md) | Accepted limits of full zero knowledge | Accepted | D-003 |
| [0004](0004-threat-model-number-theory-breaker.md) | Threat model: the number-theory breaker | Accepted | D-004 |
| [0005](0005-hashing.md) | Hashing: SHAKE256 | Accepted | D-005 |
| [0006](0006-zero-knowledge-proofs.md) | Zero-knowledge proofs: Keccak-committed STARKs | Accepted | D-006 |
| [0007](0007-hybrid-key-exchange.md) | Key exchange: hybrid ML-KEM-1024 + Classic McEliece | Accepted | D-007 |
| [0008](0008-signatures.md) | Signatures: SLH-DSA-SHAKE-256s, ML-DSA-87 where size forces it | Accepted | D-008 |
| [0009](0009-symmetric-encryption.md) | Symmetric encryption: AES-256-GCM-SIV | Accepted | D-009 |
| [0010](0010-never-trust-tls.md) | Never trust TLS | Accepted | D-010 |
| [0011](0011-hardware-keys.md) | Hardware keys are never the only protection | Accepted | D-011 |
| [0012](0012-two-integration-modes.md) | Two integration modes: strict and compatibility | Accepted | D-012 |
| [0013](0013-private-reads-and-anonymous-writes.md) | Private reads use PIR; writes are anonymous and append-only | Accepted | D-013 |
| [0014](0014-oblivious-http.md) | All client traffic goes through Oblivious HTTP | Accepted | D-014 |
| [0015](0015-recovery-kit-only.md) | Recovery: the printed kit is the only backup in the MVP | Accepted | D-015 |
| [0016](0016-mvp-client-platforms.md) | MVP client platforms: iOS, Android, Web | Accepted | D-016 |
| [0017](0017-server-sdks.md) | Server SDKs in the MVP: Rust and Node | Accepted | D-017 |
| [0018](0018-client-side-queries.md) | Vault queries run on the client | Accepted | D-018 |
| [0019](0019-key-transparency.md) | Key transparency: a real minimal log from M1 | Accepted | D-019 |
| [0020](0020-signing-keys-in-cloud-kms.md) | Signing keys live in each cloud's KMS | Accepted | D-020 |
| [0021](0021-multi-cloud.md) | Multi-cloud for resilience | Accepted | D-021 |
| [0022](0022-open-source-licences.md) | Open source everything | Accepted | D-022 |
| [0023](0023-people-consultants-audits-budget.md) | People, consultants, audits and budget | Accepted | D-023 |
| [0024](0024-red-team.md) | Red team for every high-risk item | Accepted | D-024 |
| [0025](0025-regression-app.md) | Regression app | Accepted | D-025 |
| [0026](0026-sign-in-latency.md) | Sign-in latency up to about 60 s is acceptable | Accepted | D-026 |
| [0027](0027-source-of-truth.md) | The source of truth is this repo's docs | Accepted | D-027 |
| [0028](0028-agents-never-assume.md) | Agents never assume; they ask the owner | Accepted | D-028 |

## Record of the log's own format

| ADR | Title | Status | Source |
|---|---|---|---|
| [0029](0029-adr-log-format.md) | Format of the ADR log | Proposed until its pull request merges | E0.6, implementation mechanics |

## Records seeded from architecture.md

These are Proposed. The owner's rule does not name a record that restates `architecture.md`, so the most cautious reading is used ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)): each becomes Accepted when its pull request has merged and the consultants have reviewed it. `architecture.md` binds meanwhile.

Three sections of `architecture.md` have no record: Threat model, Open protocol problems and Residual risks.

| ADR | Title | Status | Source (section) | Open problems that still apply |
|---|---|---|---|---|
| [0030](0030-guarantees-limits-and-non-goals.md) | Guarantees, accepted limits and non-goals | Proposed | Guarantees | — |
| [0031](0031-crypto-baseline-and-agility.md) | Cryptographic baseline and crypto agility | Proposed | Cryptographic baseline | — |
| [0032](0032-components-and-what-each-learns.md) | Components and what each learns | Proposed | Components; What each component learns | — |
| [0033](0033-device-key-hierarchy.md) | Keys on the device | Proposed | Keys on the device | OP-1, OP-2, OP-3 |
| [0034](0034-sign-in-design.md) | Sign-in: global membership tree, proof statement and the two flows | Proposed | Sign-in | OP-1, OP-2, OP-6, OP-7 |
| [0035](0035-vault-design.md) | Vault: write, read, query and sync | Proposed | Vault | OP-4, OP-5 |
| [0036](0036-pairing-a-second-device.md) | Pairing a second device | Proposed | Pairing a second device | OP-2 |
| [0037](0037-recovery-flow.md) | Recovery flow from the printed kit | Proposed | Recovery (MVP) | OP-1, OP-3 |
| [0038](0038-transparency-and-split-view-defence.md) | Transparency log and split-view defence | Proposed | Transparency and split-view defense | — |

## Records of owner answers

Each records an answer the owner gave to an entry in [owner-queue.md](../owner-queue.md), and is Accepted when written.

| ADR | Title | Status | Answers | Answered |
|---|---|---|---|---|
| [0039](0039-adr-acceptance-and-threat-model-rank.md) | Who accepts an ADR, and where the threat model ranks | Accepted | E0.6-18 | 2026-12-09 |
| [0040](0040-proof-must-tie-identity-key-to-leaf.md) | The sign-in proof must tie `k_id` to the enrolled leaf | Accepted | E0.6-8 | 2026-12-09 |
| [0041](0041-strict-mode-wording-stands.md) | D-012's strict-mode wording stands, and the spec must make it true | Accepted | E0.6-2 | 2026-12-09 |
| [0042](0042-architecture-stands-on-tenants-and-metering.md) | The architecture stands: Zaru attributes no read, write or sign-in to a tenant | Accepted | E0.6-3 | 2026-12-09 |
| [0043](0043-client-code-delivery-non-goal.md) | Client-code delivery by stores, registries and operating systems is a non-goal, with a required check | Accepted | E0.6-6 | 2026-12-09 |
| [0044](0044-web-lower-assurance-stated.md) | What "lower assurance" means on the web is stated | Accepted | E0.6-7 | 2026-12-09 |
| [0045](0045-nullifier-linking-owner-answer.md) | Nullifier linking: the owner's answer, recorded as given | Accepted | E0.6-9 | 2026-12-09 |

## ADRs the docs already call for

None of these is written yet. Each takes the next free number when its task produces it.

| Subject | Called for by |
|---|---|
| Library selection, with pinned versions, licences and constant-time evidence | E1.1 |
| Proving stack, with proof size, proving time and memory per platform (OP-6) | E2.1 ★ |
| PIR scheme, cost per query and minimum shard size (OP-4) | E11.1 ★ |
| KMS support for ML-DSA-87 and SLH-DSA, per provider | D-020, E15.2, E5.5 |
| Resolution of each open problem, OP-1 to OP-7 | `architecture.md` (Open protocol problems), E0.9 ★ |
| Each owner answer to an `owner-needed` request that does not become a `decisions.md` entry | `CLAUDE.md` (How to raise a request) |

## Related

- [docs/threat-model.md](../threat-model.md): the threat model, also from E0.6.
- [docs/owner-queue.md](../owner-queue.md): questions for the owner, open and answered, including those the threat model raised.
