# Architecture decision records

This log holds recorded owner answers and structural implementation choices (`CLAUDE.md`, Read first). It was seeded by task E0.6 from [decisions.md](../decisions.md) and [architecture.md](../architecture.md).

## How to read it

- **Authority.** This log is last in the order of authority. `decisions.md`, the spec, `architecture.md`, the plan and `product.md` all outrank it. A seeded record restates its source and never changes it. One exception: where a record of an owner answer (Accepted when written) changes what an older binding doc says, the older text does not simply win. Until that doc is edited through the protected-path process, a task touching that point stops and asks the owner (`CLAUDE.md`, stop condition 10). Each restating record lists the answers that change it under "Changed by".
- **Format.** One file per record, `NNNN-short-slug.md`, with Context, Decision and Consequences. Copy [template.md](template.md). The format is recorded in [ADR-0029](0029-adr-log-format.md).
- **Next number:** 0082.
- **Status.** *Proposed*, *Accepted* or *Superseded by NNNN*. Who sets a status is the owner's rule in [ADR-0039](0039-adr-acceptance-and-threat-model-rank.md), as the owner's card stated it: a record of an owner answer is Accepted when written; a record of implementation mechanics when its pull request merges; a ★ record also needs consultant review, now the D-048 review (HAG-82). Records that restate `decisions.md` are Accepted, and records that restate `architecture.md` are Proposed until their pull request merges and they have had the D-048 review: the owner's answer "Keep the split" to entry E0.6-32 ([ADR-0054](0054-status-of-restating-adrs.md)). The orchestrator relayed the first rule as "an owner answer or decision"; "or decision" is the orchestrator's wording, not the owner's (ADR-0039). "Superseded by NNNN" comes from the text of entry E0.6-18, not from the card, and is used as a format ([ADR-0029](0029-adr-log-format.md)). A record changed only in part by a later one keeps its status and names the later record in its status line. Because a record of an owner answer is Accepted as soon as it is written, a recording error would carry Accepted status: every review checks such records word for word against the owner's card.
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
| [0007](0007-hybrid-key-exchange.md) | Key exchange: hybrid ML-KEM-1024 + Classic McEliece (dated note: D-007 changed to HQC-5 on HAG-18) | Accepted | D-007 |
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

These are Proposed. Each becomes Accepted when its pull request has merged and it has had the review that replaced the consultants' (D-048, HAG-82): the owner's answer "Keep the split" to entry E0.6-32 ([ADR-0054](0054-status-of-restating-adrs.md)). `architecture.md` binds meanwhile, except where an owner answer has changed a section: each record lists those answers under "Changed by", and there a task stops and asks the owner (stop condition 10) until `architecture.md` is edited. Whether such a record may become Accepted while it still describes what the owner overruled is not settled by ADR-0054; it is asked in owner-queue entry E0.6-38.

Three sections of `architecture.md` have no record: Threat model, Open protocol problems and Residual risks.

| ADR | Title | Status | Source (section) | Open problems that still apply |
|---|---|---|---|---|
| [0030](0030-guarantees-limits-and-non-goals.md) | Guarantees, accepted limits and non-goals | Proposed | Guarantees | — |
| [0031](0031-crypto-baseline-and-agility.md) | Cryptographic baseline and crypto agility | Proposed | Cryptographic baseline | — |
| [0032](0032-components-and-what-each-learns.md) | Components and what each learns | Proposed | Components; What each component learns | — |
| [0033](0033-device-key-hierarchy.md) | Keys on the device | Proposed | Keys on the device | OP-1, OP-2, OP-3 |
| [0034](0034-sign-in-design.md) | Sign-in: global membership tree, proof statement and strict mode | Proposed | Sign-in | OP-1, OP-2, OP-6, OP-7 |
| [0035](0035-vault-design.md) | Vault: write, read, query, sync and withholding | Proposed | Vault | OP-4, OP-5 |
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
| [0042](0042-architecture-stands-on-tenants-and-metering.md) | The architecture stands on tenants and metering | Accepted | E0.6-3 | 2026-12-09 |
| [0043](0043-client-code-delivery-non-goal.md) | Client-code delivery by stores, registries and operating systems is a non-goal, with a required check | Accepted | E0.6-6 | 2026-12-09 |
| [0044](0044-web-lower-assurance-stated.md) | What "lower assurance" means on the web is stated | Accepted | E0.6-7 | 2026-12-09 |
| [0045](0045-nullifier-linking-owner-answer.md) | Nullifier linking: the owner's answers, recorded as given | Accepted | E0.6-9 | 2026-12-09 |
| [0046](0046-rsa-and-elliptic-curves-banned-outright.md) | RSA and elliptic curves are banned outright | Accepted | E0.6-1 | 2026-12-09 |
| [0047](0047-one-account-per-app-on-each-device.md) | One account per app, on each device | Accepted | E0.6-4 | 2026-12-09 |
| [0048](0048-sdks-provide-the-strict-mode-channel.md) | In strict mode the SDKs provide the channel to the app backend | Accepted | E0.6-5 | 2026-12-09 |
| [0049](0049-root-publication-open-problem-for-e0-9.md) | How membership roots are published is an open problem for E0.9 | Accepted | E0.6-10 | 2026-12-09 |
| [0050](0050-one-account-per-device-goal-for-e0-9.md) | One account per physical device is a goal for E0.9, enforced only if a clean design exists | Accepted | E0.6-11 | 2026-12-09 |
| [0051](0051-bans-belong-to-the-app-only.md) | Bans belong to the app only | Accepted | E0.6-12 | 2026-12-09 |
| [0052](0052-cheap-anonymous-limit-on-private-reads.md) | E0.9 is asked for a cheap anonymous limit on private reads | Accepted | E0.6-13 | 2026-12-09 |
| [0053](0053-twelve-smaller-threats-go-to-e0-9.md) | All twelve smaller threats go to E0.9 | Accepted | E0.6-17 | 2026-12-09 |
| [0054](0054-status-of-restating-adrs.md) | Status of ADRs that restate an existing doc: keep the split | Accepted | E0.6-32 | 2026-12-09 |
| [0055](0055-d-010-covers-every-security-relevant-link.md) | D-010 covers every security-relevant link | Accepted | E0.6-14 | 2026-12-09 |
| [0056](0056-integrity-rollback-availability-non-goal-for-mvp.md) | Integrity, rollback and availability are a non-goal for the MVP; E0.9 is asked about detection | Accepted | E0.6-15 | 2026-12-09 |
| [0057](0057-pairing-key-exchange-plus-qr-secret.md) | Pairing: key exchange plus a secret in the QR code; both must fall | Accepted | E0.6-16 | 2026-12-09 |
| [0058](0058-kit-passphrase-question-for-e0-9.md) | What the kit passphrase is worth goes to E0.9 and the consultants | Accepted | E0.6-19 | 2026-12-09 |
| [0059](0059-security-levels-count-against-d-004-attacker.md) | Every security level counts against the D-004 attacker | Accepted | E0.6-20 | 2026-12-09 |
| [0060](0060-key-holder-lockout-under-op-3.md) | Lockout by whoever holds the account keys is named under OP-3 for E0.9 | Accepted | E0.6-21 | 2026-12-09 |
| [0061](0061-app-id-binding-requirement-on-e0-9.md) | What binds `app_id` to the calling app is a requirement on E0.9 | Accepted | E0.6-22 | 2026-12-09 |
| [0062](0062-joint-re-enrollment-under-op-1.md) | Joint re-enrollment after a revocation goes to E0.9 under OP-1 | Accepted | E0.6-23 | 2026-12-09 |
| [0063](0063-pir-second-assumption-question.md) | Whether private reads can rest on a second assumption goes to the PIR spike and the consultants | Accepted | E0.6-24 | 2026-12-09 |
| [0064](0064-deceptive-pairing-qr-in-scope.md) | A deceptive pairing QR code is in scope | Accepted | E0.6-25 | 2026-12-09 |
| [0065](0065-build-pipeline-dependencies-release-key-in-scope.md) | The build pipeline, dependencies and the release key are in scope | Accepted | E0.6-27 | 2026-12-09 |
| [0066](0066-colluding-witnesses-accepted-cross-check-to-e4-3.md) | Colluding witnesses are an accepted risk; E4.3 says whether the cross-check stays | Accepted | E0.6-28 | 2026-12-09 |
| [0067](0067-backend-split-view-requirement-on-e0-9.md) | Protecting a strict-mode backend against a split view is a requirement on E0.9 | Accepted | E0.6-29 | 2026-12-09 |
| [0068](0068-metering-rule-web-sealing-and-web-claim.md) | Metering rule, web sealing and the web claim after signed bundles: the recommended set | Accepted | E0.6-31 | 2026-12-09 |
| [0069](0069-zcash-is-a-design-reference-not-a-rule.md) | Zcash is a design reference, not a rule | Accepted | E0.6-30 (2) | 2026-12-09 |
| [0070](0070-e10-5-owns-the-sdk-build-check.md) | E10.5 owns the check that a developer's build verifies SDK files | Accepted | E0.6-33 | 2026-12-09 |
| [0071](0071-delete-levels-chosen-by-the-developer.md) | Deletion: the developer chooses what delete means, and Zaru offers secure deletion at several levels | Accepted | E0.6-26 (a) | 2026-12-09 |
| [0072](0072-hash-output-lengths-best-security-developer-choice.md) | Hash output lengths: the strongest security, with room for the developer to decide | Accepted | E0.6-26 (b) | 2026-12-09 |
| [0073](0073-host-app-trust-research-first.md) | Whether the host app is trusted with its users' keys: research first | Accepted | E0.6-34 | 2026-12-09 |
| [0074](0074-strict-mode-backend-key-research-first.md) | How a strict-mode client learns its backend's key: research first | Accepted | E0.6-35 | 2026-12-09 |
| [0075](0075-strict-mode-traffic-research-first.md) | Whether strict-mode traffic may rest on the key exchange alone: research first | Accepted | E0.6-36 | 2026-12-09 |
| [0076](0076-no-elliptic-curve-signatures-anywhere.md) | No elliptic-curve signatures anywhere in Zaru (changes ADR-0046 in part) | Accepted | PLAN-1 | 2026-12-09 |
| [0077](0077-zero-knowledge-authorization-early.md) | Zero-knowledge authorization is to be got right early | Accepted | PLAN-2 | 2026-12-09 |
| [0078](0078-no-web-release-until-signed-bundles.md) | No web release until signed bundles exist; ask the consultants about app delivery | Accepted | HAG-51 (ask 2) | 2026-12-09 |
| [0079](0079-crypto-library-selection.md) | Cryptographic library selection and pinned versions | Accepted (owner 2026-12-09); H4-2 answered on HAG-18 (ML-KEM pin on or after 2026-12-23; HQC waits for final FIPS 207) | E1.1 | 2026-12-09 |
| [0080](0080-stand-in-merge-gates.md) | Stand-in merge gates until CI, the regression app and the red-team harness exist | Accepted | HAG-7 | 2026-12-09 |
| [0081](0081-service-log-guarantee-and-check-scope.md) | Service logs: a runtime guarantee, and build checks for accidents only | Proposed (Accepted on merge of PR #8) | E0.4 fix 2 | 2026-12-10 |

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
