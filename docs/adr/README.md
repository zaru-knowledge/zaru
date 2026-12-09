# Architecture decision records

This log holds recorded owner answers and structural implementation choices (`CLAUDE.md`, Read first). It was seeded by task E0.6 from [decisions.md](../decisions.md) and [architecture.md](../architecture.md).

## How to read it

- **Authority.** This log is last in the order of authority. `decisions.md`, the spec, `architecture.md`, the plan and `product.md` all outrank it. A seeded record restates its source and never changes it.
- **Format.** One file per record, `NNNN-short-slug.md`, with Context, Decision and Consequences. Copy [template.md](template.md). The format is recorded in [ADR-0029](0029-adr-log-format.md).
- **Next number:** 0039.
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
| [0029](0029-adr-log-format.md) | Format of the ADR log | Proposed | E0.6, implementation mechanics |

## Records seeded from architecture.md

| ADR | Title | Status | Source (section) | Open problems that still apply |
|---|---|---|---|---|
| [0030](0030-guarantees-limits-and-non-goals.md) | Guarantees, accepted limits and non-goals | Accepted | Guarantees | — |
| [0031](0031-crypto-baseline-and-agility.md) | Cryptographic baseline and crypto agility | Accepted | Cryptographic baseline | — |
| [0032](0032-components-and-what-each-learns.md) | Components and what each learns | Accepted | Components; What each component learns | — |
| [0033](0033-device-key-hierarchy.md) | Keys on the device | Accepted | Keys on the device | OP-1, OP-2, OP-3 |
| [0034](0034-sign-in-design.md) | Sign-in: global membership tree, proof statement and the two flows | Accepted | Sign-in | OP-1, OP-2, OP-6, OP-7 |
| [0035](0035-vault-design.md) | Vault: write, read, query and sync | Accepted | Vault | OP-4, OP-5 |
| [0036](0036-pairing-a-second-device.md) | Pairing a second device | Accepted | Pairing a second device | OP-2 |
| [0037](0037-recovery-flow.md) | Recovery flow from the printed kit | Accepted | Recovery (MVP) | OP-1, OP-3 |
| [0038](0038-transparency-and-split-view-defence.md) | Transparency log and split-view defence | Accepted | Transparency and split-view defense | — |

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
- [docs/owner-queue.md](../owner-queue.md): open questions for the owner, including those the threat model raised.
