# Zaru — Implementation Plan

2026-12-08 · Tony Nghieu · v1. It replaces v0 (`docs/archive/`). Decisions are in [decisions.md](decisions.md), design in [architecture.md](architecture.md), product in [product.md](product.md).

**Plan review 1 (2026-12-09).** Edited on the owner's request to simplify the plan while keeping every security promise (card HAG-67). Reasons, the decision rows each change touches, and the owner questions (Q1 to Q6) are in [research/plan-simplification.md](research/plan-simplification.md). In short: compatibility mode leaves the MVP (ADR-0076); zero-knowledge authorization joins it (ADR-0077; confirmed "Yes, M3" on hive card HAG-70); the web releases only with signed bundles ([ADR-0078](adr/0078-no-web-release-until-signed-bundles.md)); E10.5 joins M3 (ADR-0070). Q1 to Q6 are owner-queue entries PLAN-3 to PLAN-8; the owner answered all six on 2026-12-09 and they are under "Answered".

**Docs sync 1 (2026-12-09).** Applies the owner's later answers (cards HAG-63, 64, 65, 67, 70, 75): zero-knowledge authorization confirmed in M3 with the app's own backend as the only issuer; new M3 work for availability against a withholding server (E4.4, E6.6; 7–11 agent-weeks), one-time data keys (E3.5, E6.7; 7–10 agent-weeks) and the backend key chain (E5.9; 5–8 agent-weeks unlisted, 2–4 more for listed); SLH-DSA-only witnesses and a vault fingerprint at M4; independent storage operators after M4. Every new D-entry these rest on was approved on HAG-79 and is in the `decisions.md` table. Sizes are estimates from the research notes, not measurements; red team and the D-048 review come on top unless a row says otherwise. Change list: [reviews/docs-sync-1/0-change.md](reviews/docs-sync-1/0-change.md).

## Goal and definition of done

The MVP is done when a developer can take an existing Flutter app, add one package, replace its sign-in screen, and ship anonymous sign-in, zero-knowledge authorization and private encrypted storage in under an hour. The server must learn neither who signed in nor what was stored or read, and nothing may rest on number theory. Flutter is the proof of concept: every SDK is a thin layer over one Rust core and one language-neutral spec (E12).

**Definition of done (milestone M3)**

- [ ] `flutter pub add zaru_flutter` works on iOS and Android. Web is released only with signed bundles (E12.11, M4; ADR-0078). Until then web builds carry the lower-assurance statement (ADR-0068)
- [ ] `ZaruSignInButton` signs a user in with biometric unlock and a background STARK proof; Zaru can't tell which user
- [ ] Strict mode: a backend verifies sign-in with the Rust or Node server SDK, and Zaru isn't contacted
- [ ] Zero-knowledge authorization: a backend checks with the server SDK that a user holds a role or attribute it issued, without learning which user (ADR-0077; HAG-70 "Yes, M3"; issuer is the app's own backend, PLAN-6)
- [ ] A server that withholds or rolls back records can delay data but cannot make new data readable to a thief, apart from three stated residual risks: uploads within W of a key change; before M4, a split view aimed at one device until witnesses arrive; and a thief holding every account key, met by detection plus re-pairing only. Freshness window W (default 15 minutes, developer-set up to 24 hours), key-change marks in the log, alarm on a mismatched key (D-037)
- [ ] After a device is removed or compromised, or after recovery, the app renews the data key, re-locks older records in the background and prompts a new kit; erase-everything deletes destroy the record's key (D-042)
- [ ] An app trusts its backend's key through the developer's three master keys (any two sign each medium-term key and every master-key change, HAG-77 DS-2), unlisted by default and listed on request (D-040)
- [ ] `Zaru.vault` stores and reads records in three lines; writes are anonymous and rate-limited, reads use PIR
- [ ] All client traffic goes through OHTTP with post-quantum HPKE
- [ ] A second device pairs by QR; a printed recovery kit restores the account on a new device and revokes the old ones
- [ ] `docker run zaruknowledge/emulator` runs the whole stack locally for development and CI
- [ ] The regression app passes every scenario in CI, in strict mode (the only mode in the MVP, ADR-0076), on iOS, Android and Web
- [ ] The red-team suite is green: no open break against crypto, ZK soundness, anonymity or protocol
- [ ] A formal model proves authentication, secrecy and unlinkability for enrollment, sign-in and the strict-mode channel, attribute proofs, pairing and recovery
- [ ] A developer's build verifies the SDK files against the release log (D-031 as approved; E10.5, ADR-0070)
- [ ] External audits of the core, circuits, protocol and services have passed, with all high findings fixed
- [ ] Three outside testers go from zero to signed-in on a sample app in under 60 minutes

**Out of MVP scope** (tracked below): compatibility mode (E5.2, E5.4; dropped for good, PLAN-3), the web release (E12.11, M4; ADR-0078), sharing (E6.5), guardians and recovery operators (E7.3, E7.4), ORAM (E11.3), attribute issuers other than the app's own backend (PLAN-6), user-held data export (HAG-70), the vault fingerprint (E4.5, M4), copies at independent storage operators (E16.2, after M4), migration bridges (E5.7, E8.11), the developer console (E9.4), other client SDKs (E12.4+), FIPS mode, and the second cloud (E15.5, required by M4).

**Reading the tables.** Each task has an ID such as E5.3. **Depends on** lists tasks that must be finished first. **Size:** S is up to 1 week, M is 2–3 weeks, L is 4 weeks or more, for one agent-assisted engineer. ★ marks a high-risk task: it gets the red-team protocol and the D-048 review (see "Agent operating model"). 👤 marks a task only the owner can do.

## Milestones

| Milestone | What works | Gate tasks (all must be done) |
|---|---|---|
| **M0 · Walking skeleton** | The regression app signs in and stores records against the emulator with stubbed crypto. The API is frozen | E0.5, E0.7, E0.8, E8.1, E8.2a, E9.1 (v0) |
| **M1 · Anonymous sign-in, local** | Real STARK sign-in in strict mode against the emulator, on iOS, Android and Web, over OHTTP | E0.9, E1.7a, E1.7b, E2.6, E3.2, E4.2, E5.3, E8.4, E12.3, E13.1, E14.2 |
| **M2 · Private vault, hosted beta** | Anonymous writes and PIR reads, hosted on cloud A, with production signing keys in custody | E5.6, E6.3, E8.5, E8.6, E9.2, E11.2, E15.1, E15.2, E15.3 |
| **M3 · MVP** | Definition of done above | E2.7, E3.3, E3.5, E3.7, E4.4, E5.8, E5.9, E6.4, E6.6, E6.7, E7.2, E8.7, E8.8, E8.9, E8.10, E8.12, E9.3, E9.6, E10.1, E10.2, E10.5, E13.2, E13.3, E13.4, E13.5, E14.3, E15.4, E15.6 |
| **M4 · Public launch** | Independent relay and SLH-DSA witnesses, vault fingerprint (developer option), second cloud, pentest, bounty, signed web bundles and the web release, TypeScript and React SDKs | E4.3, E4.5, E9.4, E10.3, E10.4, E12.2, E12.4, E12.5, E12.11, E14.4, E15.5 |
| **M5 · More frameworks** | React Native, Swift, Kotlin, Vue, Angular, Next.js; Python, Go and Java server SDKs; migration bridges | E5.7, E8.11, E12.6, E12.7, E12.8, E12.9, E12.10 |
| **M6 · Extended privacy** | Sharing, guardians, recovery operators, ORAM (ZK attribute policies moved into M3 as E2.7, E5.8, E8.12) | E6.5, E7.3, E7.4, E11.3 |

**Critical path to M3** (every arrow is a **Depends on** link): E0.6 → E1.1 → E0.9 → E2.2 → E2.3 → E2.7 → E5.8 → E10.2, with E2.1 beside E0.9 (both follow E1.1 and join at E2.2). The SDK chain E2.2 → E2.6 → E8.4 → E8.7 runs beside it, with E5.1 and E5.3 joining at E8.4. Which chain is longer is an estimate; since the attribute circuit, the audit chain likely is, and M3 may slip. The external audit (E10.2) is the longest lead item, so it's booked in week 1 (H5).

## Owner tasks (the only human work)

Agents draft everything here. The owner signs, pays or decides.

| ID | Task | Needed by |
|---|---|---|
| H1 👤 | Register `zaruknowledge.com` (+ `.dev`), GitHub org `zaru-knowledge`, npm org `@zaru`, Docker Hub `zaruknowledge`, a pub.dev verified publisher (via the domain), and the crates.io name `zaru` | Week 1 |
| H2 👤 | Open accounts and billing on two cloud providers; grant agents the sandbox account | Week 1 (second cloud by M4) |
| H3 👤 | Apple Developer and Google Play developer accounts, for device-farm and TestFlight builds | M1 |
| H4 👤 | ~~Retain crypto consultants~~ Replaced on HAG-82 (D-048): no consultants for now; ★ work gets the D-048 review | None now |
| H5 👤 | Book external audits early: a ZK-circuit firm and a crypto/protocol firm | Week 1 (audit runs before M3) |
| H6 👤 | Counsel: trademark search (US, EU, JP), EAR §742.15(b) notice before the first public release, privacy and lawful-access review | Before the repo goes public |
| H7 👤 | Approve ADRs that would change `decisions.md` | As raised |
| H8 👤 | Recruit three outside testers for the 60-minute study (a paid testing service is fine) | M3 |
| H9 👤 | Sign an agreement with an independent OHTTP relay operator | M4 |
| H10 👤 | Sign at least two independent log witnesses | M4 |
| H11 👤 | Act as the channel to auditors and vendors: send the review packages and messages agents draft, and relay the replies back as issues. Agents never contact outside parties directly (owner decision 2026-12-08) | From H5 onward |
| H12 👤 | Approve each public or irreversible action: repo goes public, each first package publish, store submissions, production deploys, DNS changes | As raised |
| H13 👤 | Attend the production key ceremony (KMS root and signing keys) and approve each later rotation | Before M2 production |
| H14 👤 | Incident response: be reachable for security incidents, approve disclosure and advisories, rotate credentials only you hold | From M2 |

**Every other pause** (clarifications, being stuck, doc conflicts) goes through the owner queue described in `CLAUDE.md` → "Stop conditions": GitHub issues labelled `owner-needed`, or `docs/owner-queue.md` before the repo exists.

## E0 — Foundations

Repositories, pipelines, cloud-neutral scaffolding, the protocol spec, and the stubs for the walking skeleton.

| ID | Task | Depends on | Deliverable | Size |
|---|---|---|---|---|
| E0.1 | Monorepo: `core/` (Rust workspace), `circuits/`, `services/`, `sdk/flutter/`, `sdk/server/`, `apps/regression/`, `redteam/`, `infra/`, `docs/` | — | Repo with CODEOWNERS, protected-path list, conventional commits, licence files (D-022) | S |
| E0.2 | CI: Rust, Flutter (iOS, Android, Web), services; signed artifacts, SBOM, reproducibility check; required checks for protected paths | E0.1 | Green CI on every PR; merge policy enforced by checks (see operating model) | M |
| E0.3 | Cloud-neutral infra baseline: OpenTofu, Kubernetes, S3-compatible storage, Postgres; dev, staging and prod on cloud A; agent sandbox | E0.1, H2 | `infra/` modules that don't depend on one provider; sandbox with no prod access | M |
| E0.4 | Service skeleton (Rust, axum): health, metrics, tracing, privacy-safe logging (no IPs or identifiers; a lint enforces the log schema) | E0.2 | Template every service starts from | S |
| E0.5 | Emulator v0: Compose stack of skeletons + Postgres + MinIO, packaged as one image | E0.4 | `docker run zaruknowledge/emulator` boots an empty stack | S |
| E0.6 | Threat model and ADR log, seeded from `decisions.md` and `architecture.md` | — | `docs/adr/0001…`; threat model including the D-004 attacker | S |
| E0.7 | Stub services: fake enroll, sign-in, vault and log endpoints. A build flag excludes them from production, and production servers refuse stub requests | E0.5, E8.1 | Stubs the regression app runs against | S |
| E0.8 | Stub core crate: the frozen API with fake crypto, bound for Dart and WASM | E8.1 | SDK work can start before E1 | S |
| E0.9 ★ | **Protocol specification:** enrollment, sign-in (strict mode, the only mode, ADR-0076), the strict-mode channel, anonymous writes and deletes, pairing, recovery, revocation, zero-knowledge authorization (ADR-0077), the D-007 combiner construction (meeting the requirements D-007 records); resolves OP-1 to OP-7 | E0.6, E1.1 | Spec in `docs/spec/` and the plan for its formal models (sign-in, channel, pairing; built in E10.1), with research notes, agent review and red team, and the spec published for outside comment (D-048). The E10.1 models gate acceptance of the E0.9 ADRs and of anything that builds on them, not E0.9 itself; input to E10.1 and every E2–E7 task. Delivered in four parts that can be reviewed in parallel: (1) enrollment, sign-in, devices, revocation and recovery; (2) vault writes, deletes, quotas and reads; (3) the strict-mode channel and how the client learns the backend's key; (4) zero-knowledge authorization: issuer model, statement, revocation, unlinkability, preferring a design with no signature check inside the circuit; in the MVP the issuer is the app's own backend only (PLAN-6), so part 4 designs against that backend linking a proof to a user. Part 4 carries the sign-in findings over to attribute trees: the attribute leaf is bound to the enrolled account (as F-08), how the challenge and nullifier scope are formed (as F-09), how often issuer roots are published and which root a client uses (as F-10), and a minimum anonymity set per attribute value. Requirements from docs sync 1 (D-entries approved on HAG-79, owner answers on the cards named): part 1 gains data-key epochs from fresh randomness, delivered to remaining devices without resting on the key exchange alone, with lazy re-lock and a kit epoch (D-042, HAG-75; 1.5–2 agent-weeks), and anonymous key-change marks plus the freshness window W (D-037, HAG-70); part 2 gains version vectors in records and destroyable per-record keys for erase-everything deletes (D-042, OP-5; 1 agent-week); part 3 gains the backend key chain (three developer master keys, any two sign each medium-term key and every master-key change, HAG-77 DS-2; medium-term and short-lived backend keys; listed apps recorded in the log, record only; clock floor from log time, bounded) and the channel (fresh D-007 exchange per session, renewals with both families, optional out-of-band secret) (D-040, D-041, HAG-64, HAG-65) | L |

## E1 — Crypto core (Rust)

One library every client and service uses. It wraps proven implementations and never hand-rolls primitives.

| ID | Task | Depends on | Deliverable | Size |
|---|---|---|---|---|
| E1.1 | Library selection ADR: ML-KEM-1024, ML-DSA-87, SLH-DSA-SHAKE-256s, Classic McEliece (6960119 or 6688128; replaced by HQC-5 on HAG-18, so registered and not built; the HQC-5 library is chosen under E1.2 once FIPS 207 is final), SHAKE256, AES-256-GCM-SIV, Argon2id. Records constant-time evidence, licences, versions | E0.6 | ADR with pinned versions | S |
| E1.2 ★ | Hybrid KEM: ML-KEM-1024 + HQC-5 with a SHAKE256 combiner that binds both public keys, both ciphertexts and both secrets in a fixed order and encoding, with its own label and the hybrid id (construction from E0.9); one hybrid id, pinned to the final FIPS 207 parameter set (D-007 as changed on HAG-18; wording approved on HAG-18). The ML-KEM half and the combiner proceed now (agent reading of the HAG-18 answer, pending review: the approved D-007 wording gates only the HQC part; ML-KEM pin on or after 2026-12-23, E1.1-9); the HQC half waits for final FIPS 207 and a library that passes the ADR-0079 checks (a new-dependency question to the owner). Nothing ships with only one key exchange. Until FIPS 207 is final, dev and beta builds may use ML-KEM-1024 alone, clearly marked; production refuses it (HAG-18, "Yes, test builds only"). Public betas may too, contained: "betas may use ML-KEM alone, labelled to users, with separate keys from production, and their data is re-protected with the full pair when HQC ships" (HAG-18, "Betas allowed, contained"). How (agent reading of the HAG-18 answer, pending review): an own test suite id, excluded from production builds by the stub build flag and refused by production gateways, clients and the signed policy list (E1.5); beta builds draw their keys from a key set production never trusts, show users a label that the build uses one key exchange, and re-seal beta data under the hybrid id once it ships (E0.9 specifies the re-protection) | E1.1 | `zaru::kem` with known-answer tests | M |
| E1.3 ★ | Signatures: SLH-DSA-SHAKE-256s only (PLAN-4; D-008). ML-DSA-87 is a registered algorithm id in E1.5 and is not built | E1.1 | `zaru::sig` with known-answer tests | M |
| E1.4 | AEAD, KDF and padding: AES-256-GCM-SIV, SHAKE256 KDF, size buckets | E1.1 | `zaru::aead`, `zaru::kdf`, `zaru::pad` | S |
| E1.5 | Suite IDs and the SLH-DSA-signed policy list; downgrade rejection. Also the algorithm registry: every swappable function (hash, KDF, AEAD, KEM, signature, proof, PIR, OHTTP suite, attribute proof) has an algorithm id behind one interface; the MVP registers one default per function, so later options are added without API changes. The D-007 hybrid id is defined only against the final FIPS 207; a pre-final HQC version gets no id of its own here. The ML-KEM-only test suite id (agent reading of the HAG-18 answer, pending review; see E1.2) is never on a production policy list, and production clients and servers refuse it | E1.2, E1.3 | Versioned envelope format; algorithm registry | M |
| E1.6 | Envelope API: symmetric record sealing; KEM-based sealing for channels | E1.2, E1.4, E1.5 | `seal()` and `open()` | M |
| E1.7a | Dart binding (flutter_rust_bridge) for iOS and Android | E1.6, E0.2 | Builds for iOS and Android | M |
| E1.7b | WebAssembly binding for browsers and Node | E1.6, E0.2 | Builds for web and Node | M |
| E1.7c | C ABI, plus UniFFI for Swift and Kotlin (post-MVP) | E1.6 | Native bindings for E12.8–E12.9 | M |
| E1.8 | Fuzzing in CI, constant-time tests, published cross-implementation test vectors | E1.6 | Test-vector suite; fuzzers in CI | M |

## E2 — Zero-knowledge proofs

The STARK that proves "I'm an enrolled, non-revoked user, and this is my pseudonym for this app" and nothing more.

| ID | Task | Depends on | Deliverable | Size |
|---|---|---|---|---|
| E2.1 ★ | Proving-stack spike: STARK with Keccak commitments (for example Plonky3 with keccak-air, or Winterfell with SHA-3). Proven-soundness parameters ≥128 bits. Benchmarks on mid-range Android, iPhone and browser WASM (OP-6) | E1.1 | ADR with proof size, proving time and memory per platform | M |
| E2.2 ★ | Membership and pseudonym circuit: SHAKE256-512 leaf in the global Merkle tree, `P = SHAKE256("sub"‖k_id‖app_id)`, nullifier `N = SHAKE256("nf"‖s_d‖challenge)` | E2.1, E0.9 | Circuit with property tests | L |
| E2.3 ★ | Revocation non-membership inside the circuit (OP-1) | E2.2 | Circuit extension and tests | M |
| E2.4 ★ | Rate-limit nullifier circuit: per-epoch write slots for anonymous vault writes and abuse limits (OP-5) | E2.2 | Circuit and tests | M |
| E2.5 | Verifier library in Rust, used by services and server SDKs; verifies sign-in proofs and, once E2.7 lands, attribute proofs | E2.2 | `zaru::zk::verify`, under 1 s on a server | M |
| E2.6 | Mobile and web prover: background proving with progress events | E2.2, E1.7a, E1.7b | Proves within the D-026 budget on reference devices | M |
| E2.7 ★ | Attribute circuit for zero-knowledge authorization (ADR-0077): prove that an attribute held in an issuer's published tree meets a policy, with or without revealing the per-app pseudonym, with a per-verifier nullifier and revocation, per E0.9 part 4 | E2.2, E2.3, E0.9 | Circuit with property tests; proves within the D-026 budget on reference devices | L |

## E3 — Device secrets and pairing

| ID | Task | Depends on | Deliverable | Size |
|---|---|---|---|---|
| E3.1 ★ | Platform sealing with hardware-bound symmetric keys: iOS Keychain (`biometryCurrentSet`), Android Keystore/StrongBox AES with user auth (`CryptoObject`), web WebAuthn PRF wrapping key (D-011) | E1.4, E1.7a, E1.7b | Native plugins behind one Dart interface | L |
| E3.2 ★ | Account key hierarchy: `k_id`, `k_data`, device secrets, derivations, rotation (OP-3) | E3.1, E1.6, E0.9 | `AccountKeys` with create, seal, unseal, rotate | M |
| E3.3 ★ | QR pairing: commitment and rendezvous in the QR code, hybrid KEM over OHTTP, short authentication string | E3.2, E14.1 | Phone-to-phone and phone-to-web pairing | M |
| E3.4 | App PIN, idle lock, timed hold on risky actions | E3.2 | Stolen-device protections | M |
| E3.5 ★ | Data-key epochs (D-042, HAG-75 Q1, Q2): `AccountKeys.rotate` draws a new `k_data` from fresh randomness after device removal, suspected compromise and recovery; epoch-tagged records; lazy background re-lock spread out in time; new-kit prompt; delivery to remaining devices per E0.9 part 1 | E3.2, E6.2, E0.9 | Rotation in the core and Dart SDK; regression scenarios (D-025) | M (2–3 agent-weeks; with E0.9 spec, E6.7 and red team the one-time-keys set is 7–10) |
| E3.6 | Spike: Apple's post-quantum keys in the iPhone security chip. Test only; reports strength level and fit with D-007 and D-009; nothing ships without the owner (HAG-63 Q3, card HAG-72) | E3.1 | Spike report | S |
| E3.7 ★ | Key custody option "security chip": the sealing and wrapping keys stay in device hardware with face or fingerprint per use; `k_id` and the `k_data` derivations are unsealed in the app's process while in use, because the chip runs only AES and HMAC (`research/host-app-trust.md` §3, option B); phones only (D-046, HAG-63 Q2). Milestone M3 (HAG-77 DS-3: "Chip mode in M3; Zaru app after M4, once research sizes it and answers your questions about it") | E3.1, E3.2, E8.1 | `KeyCustody` mode with regression scenarios | M (2–3 agent-weeks, agent estimate: no research note sizes it) |
| E3.8 ★ | Key custody option "separate Zaru app": the Zaru app holds keys and asks the user before an app uses them (D-046, HAG-63 Q2; reverses "no new component", HAG-13) | E3.2, E8.1, E0.9 | First a research note that sizes it and answers the owner's HAG-63 questions ("How does a separate Zaru app work and what data does the Zaru app contain? is this secure and useful?"); then the Zaru app for iOS and Android and the SDK hand-off | After M4 (HAG-77 DS-3: "Chip mode in M3; Zaru app after M4, once research sizes it and answers your questions about it"); not sized until that research lands |

## E4 — Transparency log

| ID | Task | Depends on | Deliverable | Size |
|---|---|---|---|---|
| E4.1 | Merkle log service with SLH-DSA-signed heads, carrying membership roots, revocation roots, server keys, the policy list and release hashes | E1.3, E0.4 | API: append, inclusion proof, consistency proof | L |
| E4.2 ★ | Client verification: store the last head, require consistency proofs, refuse roots that aren't consistent (split-view defense); cross-check through two endpoints | E4.1, E1.7a, E1.7b | `zaru::log::verify` | M |
| E4.3 | Witness protocol and a reference witness. Witnesses sign with SLH-DSA-SHAKE-256s only (HAG-64; D-008); few do today, so the task includes a reference witness outside organizations can run as-is, and Zaru may need to recruit or fund them; that question is taken up when M4 is near (HAG-77 DS-5: "Wait until M4 is near") | E4.1, H10 | Heads co-signed by ≥2 independent witnesses, each with SLH-DSA | M (3–5 agent-weeks, agent estimate: no research note sizes it) |
| E4.4 ★ | Freshness window and key-change marks (D-037; research D3, D4): new log entry type for anonymous marks; every client downloads the same marker delta; a device uploads only with a head no older than W (default 15 minutes, developer-set up to 24 hours), otherwise queues writes encrypted on the device; marks appended on data-key renewal (E3.5) and revocation (E7.2) | E4.1, E4.2, E0.9 | Log and client support; regression scenarios for a hidden mark and a stale head | M (3–5 agent-weeks) |
| E4.5 ★ | Vault fingerprint (M4, developer option; D-037, HAG-70 Q2b; research D7): a committed root over the vault logged per epoch, with write receipts, so a device can prove rollback of records it never saw | E4.4, E6.1, E11.2 | One combined root over all vaults, not one per user; the developer chooses whether apps check it (HAG-77 DS-4: "One combined number; developer chooses whether apps check it"); red team covers it | L (6–10 agent-weeks) |

## E5 — Anonymous identity service

| ID | Task | Depends on | Deliverable | Size |
|---|---|---|---|---|
| E5.1 ★ | Enrollment: anonymous leaf insertion over OHTTP, authorized per OP-2; tree roots published to the log | E2.2, E3.2, E4.1, E14.2 | `enroll` endpoint | M |
| E5.2 ★ | Compat sign-in. **Dropped for good** (PLAN-3: "Drop compatibility mode for good"); in strict mode the backend stores the nullifier | — | — | — |
| E5.3 ★ | Strict-mode protocol: backend-issued challenge, proof verified against a log-consistent root; Zaru not contacted | E2.5, E4.2 | Protocol implemented in the core and documented for server SDKs | M |
| E5.4 | OIDC provider (compat). **Dropped for good** (PLAN-3) | — | — | — |
| E5.5 | **Merged into E15.2** (plan review 1): signing-key custody and the rotation runbook now sit with the KMS adapters. With no ES256 key (ADR-0076), what remains to sign is log heads, the policy list, releases and, per E0.9, issuer roots | — | See E15.2 | — |
| E5.6 | Projects: `app_id` registration and its binding to the app (ADR-0061). API keys only if the E0.9 meter design allows them (ADR-0042, ADR-0068). No mode or redirect URIs: there is one mode | E5.1 | Project config. M1 uses a static stub config | M |
| E5.7 | Passkey, social and password migration bridges (post-MVP) | E5.1 | Migration paths from product.md | M |
| E5.8 ★ | Attribute issuance for zero-knowledge authorization (ADR-0077, confirmed on HAG-70): the issuer keeps its attribute tree, signs and publishes roots, and revokes, per E0.9 part 4. In the MVP the issuer is the app's own backend only (PLAN-6: "Only the app`s own backend, in the MVP") | E2.7, E4.1, E12.3 | Issuer library with tests; roots verifiable by clients and server SDKs | M |
| E5.9 ★ | Backend key chain (D-040; HAG-64): offline tooling for the developer's three master keys (any two sign each medium-term key and every master-key change, HAG-77 DS-2), medium-term keys and rotation statements; server SDK renews the backend's D-007 key automatically and presents the chain; client checks signatures, expiries, `app_id` and the bounded clock floor; listed apps also append each key to the log (record only) and the server SDK watches for keys it did not make | E0.9, E5.3, E4.1, E12.3 | Unlisted and listed modes with regression scenarios (rotation, lost master key, expired key, wrong `app_id`, missing log entry) | L (unlisted 5–8 agent-weeks, listed 2–4 more) |

## E6 — Private vault

| ID | Task | Depends on | Deliverable | Size |
|---|---|---|---|---|
| E6.1 ★ | Store: append-only padded ciphertext at client-derived addresses; writes authorized by rate-limit proofs; deletes by preimage reveal (OP-5) | E2.4, E0.4, E14.2 | Vault service on S3-compatible storage | M |
| E6.2 | Client collections: typed records, encrypted names, deterministic addressing, client-side query (D-018) | E1.6, E3.2, E6.1 | `vault.collection("notes")` in the core | M |
| E6.3 | Private reads through PIR | E6.1, E11.2 | Reads reveal only the shard | M |
| E6.4 | Basic multi-device sync: walk the address sequence; newest write wins per record (Lamport clocks inside the ciphertext) | E6.2, E6.3, E3.3 | Changes reach every paired device | M |
| E6.5 | Sharing and revocation through PIR mailboxes (post-MVP) | E6.3 | `share()` and `revoke()` | L |
| E6.6 ★ | Rollback detection on the device (D-037; research D1, D2, D5, D8(a)): high-water marks per collection; hash-chained version vectors inside records; accept a new data key only if it matches the logged mark, alarm otherwise; each device keeps its encrypted copy and re-uploads lost records, spread out in time | E6.2, E6.4, E4.4 | Regression scenarios for rollback, withholding and a mismatched mark | M (4–6.5 agent-weeks; with E4.4 the availability set is 7–11) |
| E6.7 ★ | Destroyable per-record keys for erase-everything deletes (D-042, HAG-75 Q3; ADR-0071): random per-record key wrapped under an erasable key, shape chosen by E0.9 under the D-048 review; the docs say Zaru cannot force a misbehaving server to drop copies | E6.1, E6.2, E0.9 | Delete that destroys the key; tests | M (1.5–2.5 agent-weeks) |

## E7 — Recovery

| ID | Task | Depends on | Deliverable | Size |
|---|---|---|---|---|
| E7.1 | Printed kit: QR code + word list + checksum encoding `k_id` and `k_data`; optional Argon2id passphrase | E3.2 | Kit generator (PDF and on-screen) | S |
| E7.2 ★ | Restore on a new device: revoke every earlier device secret, rotate per OP-3, enroll | E7.1, E2.3, E5.1 | End-to-end recovery test in the regression app | M |
| E7.3 | Guardians (post-MVP) | E7.2 | Guardian flow | M |
| E7.4 | Independent recovery operators (post-MVP) | E7.2 | Operator package and agreements | L |

## E8 — Flutter SDK and drop-in UI

`zaru_flutter`: one pub.dev package that hides every key, proof and protocol behind a few widgets and a small Dart API.

| ID | Task | Depends on | Deliverable | Size |
|---|---|---|---|---|
| E8.1 | Cross-SDK API spec (auth, strict proofs, attribute proofs, vault, drop-in screens), language-neutral; Dart API written against it and frozen | E0.6 | API doc plus the stub package | S |
| E8.2a | Package scaffold over the stub core (E0.8): federated plugin for iOS, Android, Web | E8.1, E0.8 | `zaru_flutter` builds on all targets | S |
| E8.2b | Wire in the real core | E8.2a, E1.7a, E1.7b | Same API, real crypto | M |
| E8.3 | `Zaru.init()`: project ID, emulator flag (strict mode is the only mode, ADR-0076) | E8.2a | One-line setup | S |
| E8.4 | Auth API: `signIn()`, `signOut()`, `currentUser`, `authStateChanges`, proving progress | E8.3, E8.2b, E5.1, E5.3, E2.6, E3.2 | Shaped like `firebase_auth`, on purpose | M |
| E8.5 | Strict API: `proveFor(challenge)`; http and dio interceptors | E8.4, E5.3 | Backend calls carry proofs automatically | S |
| E8.6 | Vault API: `collection()`, `put()`, `get()`, `query()`, `watch()` | E8.3, E8.2b, E6.2, E6.3 | Encrypted records in three lines | M |
| E8.7 | Drop-in widgets: `ZaruSignInButton`, `ZaruSignInScreen`, `ZaruPairDevice`, `ZaruRecoveryKit`, `ZaruSecurityCenter` | E8.4, E3.3, E7.2 | Themeable, Material 3 and Cupertino | L |
| E8.8 ★ | Biometric and PIN prompts bound to hardware keys, never `local_auth` booleans (D-011) | E8.4, E3.4 | Consistent unlock on each platform | M |
| E8.9 | Tests: widget tests, integration tests on device farms, fake sealing for CI | E8.7 | 90% coverage of the public API | M |
| E8.10 | Docs and pub.dev release: quickstart, API reference, integration guide. Released for iOS and Android; web support is published only after E12.11 (ADR-0078): until then the published package declares no web platform, or its web implementation refuses to start | E8.9, E9.3, E9.5, E10.5 | Published 1.0.0-beta | S |
| E8.11 | Migration helpers: `ZaruMigration.fromFirebaseAuth()` (post-MVP) | E8.4, E5.7 | Signed-in users move over without re-registering | M |
| E8.12 ★ | Attribute proof API (ADR-0077): `proveAttribute(policy, challenge)` in Dart, with or without the pseudonym; `verifyAttribute` in the server SDKs (E12.3); regression app scenarios (D-025) | E8.5, E2.7, E5.8 | A backend checks a role or attribute without learning which user | M |

## E9 — Developer platform and regression app

| ID | Task | Depends on | Deliverable | Size |
|---|---|---|---|---|
| E9.1 | **Regression app** (D-025): a dummy Flutter app plus a Node test backend that exercises every public API in strict mode, the only mode in the MVP (ADR-0076). v0 runs against the stubs at M0; it grows with each feature and runs in CI on iOS, Android and Web | E8.2a, E0.7 | `apps/regression/`; CI job required on every PR | M, then continuous |
| E9.2 | Full emulator: every MVP service, OHTTP relay and gateway, PIR, log, test devices | E0.5, E5.1, E5.6, E6.3, E4.1, E14.2 | `docker run zaruknowledge/emulator` matches production APIs | M |
| E9.3 | CLI: `zaru init`, `zaru project create`, `zaru log verify` | E5.6 | Signed binaries for macOS, Linux, Windows | M |
| E9.4 | Developer console: projects, usage, ciphertext-only request view; it offers only choices at or above the security floor (PLAN-8: "Only at or above the floor") | E5.6, E6.1 | Web console (M4) | L |
| E9.5 | Docs site at zaruknowledge.com: quickstart, concepts, developer threat model, integration guide | E8.1, H1 | Docs site | M |
| E9.6 | Usability study: three outside testers, zero to signed-in in under 60 minutes; agents fix every blocker found | E8.10, H8 | Study report with all blockers closed | S |

## E10 — Security assurance

| ID | Task | Depends on | Deliverable | Size |
|---|---|---|---|---|
| E10.1 ★ | Formal model in Tamarin or ProVerif: authentication, secrecy and unlinkability (observational equivalence) for enrollment, strict sign-in and its channel, attribute proofs, pairing and recovery | E0.9 | Machine-checked proofs; runs in CI against spec changes | L |
| E10.2 ★ | External audits: core, circuits (including the attribute circuit), protocol spec, identity, attribute issuance, vault and PIR services | E1.8, E2.3, E2.4, E2.5, E2.7, E5.3, E5.8, E6.3, E7.2, E13.3, H5 | Audit reports with all high findings fixed | L |
| E10.3 | External pentest: services, SDK, emulator, OHTTP deployment | E8.9, E9.2, E15.5 | Pentest report with all high findings fixed | M |
| E10.4 | Public bug bounty | E10.2, E10.3 | Programme live | S |
| E10.5 | Reproducible builds and the signed release log. Owns the check that a developer's build verifies SDK artifacts against the release log, and how each SDK build runs it (ADR-0043, ADR-0070). In M3, because the MVP publishes the SDK (E8.10) | E0.2, E4.1 | Anyone can verify SDK binaries; every SDK build runs the check | M |

## E11 — Private retrieval (PIR)

| ID | Task | Depends on | Deliverable | Size |
|---|---|---|---|---|
| E11.1 ★ | PIR spike: YPIR, SimplePIR and Spiral-family costs at target table sizes; sharding against anonymity set (OP-4). Recommends one scheme as the default behind the PIR algorithm id. Also costs whole-shard download (same privacy over a shard, no lattice assumption) for small tables such as the Merkle-path table; adopting it as a default needs the owner (D-013). Owner on PLAN-7: "Yes, estimate the simpler way too" / note: "it's essentially up to the developer, but both options sound good" | E1.1 | ADR with cost per query and minimum shard size | M |
| E11.2 | PIR service: sharded, autoscaled, cloud-neutral; serves vault reads and Merkle-path tables | E11.1, E6.1 | PIR query endpoint | L |
| E11.3 | Path ORAM for hot collections (post-MVP) | E6.4 | Optional ORAM mode per collection | L |

## E12 — Multi-framework and server SDKs

Every SDK is a thin layer over the Rust core and the shared spec. The conformance suite (E12.2) is built from the regression app's scenarios.

| ID | Task | Depends on | Deliverable | Size |
|---|---|---|---|---|
| E12.1 | Public spec repo: wire format, OHTTP API, naming guide, drop-in screen designs | E1.5, E8.1 | Versioned spec every SDK cites | M |
| E12.2 | Conformance suite: shared vectors plus regression scenarios against the emulator | E12.1, E9.2 | Test kit every SDK must pass | M |
| E12.3 ★ | Server SDKs for strict mode, the only way to verify a sign-in (ADR-0076): Rust crate and `@zaru/server` (Node, via WASM); enforces single-use challenges in the E0.9 challenge format (F-09); attribute verification added once E2.7 lands (E8.12), issuance hooks in E5.8 | E2.5, E5.3, E1.7b | Published packages; regression backend uses them | M |
| E12.4 | TypeScript client SDK `@zaru/sdk` | E1.7b, E5.3, E6.3, E12.1, E3.1, E12.11 | npm package | L |
| E12.5 | React adapter `@zaru/react` | E12.4 | npm package plus example | M |
| E12.6 | Next.js helpers `@zaru/nextjs` | E12.5 | npm package | S |
| E12.7 | Vue and Angular adapters | E12.5 | `@zaru/vue`, `@zaru/angular` | M |
| E12.8 | React Native SDK | E1.7c, E3.1, E12.4 | `@zaru/react-native` | L |
| E12.9 | Native Swift and Kotlin SDKs | E1.7c, E3.1, E12.1 | Swift Package and Maven artifact | L |
| E12.10 | Server SDKs for Python, Go and Java | E12.3 | Published packages | M |
| E12.11 | Signed web bundle delivery (Flutter web and TypeScript): subresource integrity plus release-log entries. Gates every web release (ADR-0078) | E10.5, E8.2b | Web clients verifiable like native ones; web support published | M |

## E13 — Red team (D-024)

Independent agents try to break what the other agents build. Each ★ task gets at least 3 attack agents with different briefs. Briefs are written without the implementer's notes, so attackers aren't anchored to the builder's assumptions. A reproducible break blocks the merge until it's fixed and the attack becomes a permanent regression test.

| ID | Task | Depends on | Deliverable | Size |
|---|---|---|---|---|
| E13.1 | Harness: `redteam/` layout, attack-brief templates, findings format, CI gate on protected paths | E0.2 | Red-team check required for protected-path PRs | S |
| E13.2 ★ | Primitive attacks: NIST ACVP and known-answer vectors, differential tests against independent implementations, timing tests (dudect-style), misuse cases (nonce reuse, wrong suite, truncated ciphertext), fuzzing | E1.6 | Continuous suite; zero open breaks | M |
| E13.3 ★ | ZK soundness attacks: detect under-constrained circuits, witness mutation, forged proofs, Fiat–Shamir transcript gaps, parameter checks against proven bounds; covers the attribute circuit (E2.7) from its first PR | E2.2 | Continuous suite; zero open breaks | M |
| E13.4 ★ | Anonymity attacks: cross-session linkability (statistical indistinguishability of transcripts), split-view roots, size and timing correlation through OHTTP, revocation and enrollment leaks, nullifier reuse, linking through attribute proofs | E5.3, E6.3, E14.2 | Continuous suite; zero open breaks | M |
| E13.5 ★ | Protocol attacks: replay, downgrade, pairing man-in-the-middle, recovery-kit misuse, stolen-device scenarios (OP-2, OP-3), backend impersonation on the strict-mode channel (including a stolen master key and listed-app refusal), attribute issuance and revocation misuse, hidden key changes and rollback (E4.4, E6.6), data-key renewal and record-key destruction (E3.5, E6.7; 1–1.5 agent-weeks for these briefs) | E5.3, E3.3, E7.2, E5.8 | Continuous suite; zero open breaks | M |

## E14 — Network privacy

| ID | Task | Depends on | Deliverable | Size |
|---|---|---|---|---|
| E14.1 ★ | OHTTP client in the core with post-quantum HPKE (the D-007 KEM); gateway keys pinned and checked against the log | E1.2, E1.7a, E1.7b | `zaru::net` | M |
| E14.2 | OHTTP gateway, plus a self-run relay on a separate cloud account (labelled "not independent") for dev and beta | E14.1, E0.4 | Every client call goes through OHTTP, emulator included; until FIPS 207 is final, dev and beta may use ML-KEM-1024 alone (D-007, HAG-18), through the ML-KEM-only test suite of E1.2 (agent reading of the HAG-18 answer, pending review) | M |
| E14.3 | Uniform traffic: fixed request and response sizes, batching, timing jitter, cover-traffic policy | E14.2 | Measured by E13.4 | M |
| E14.4 | Move to an independent relay operator | E14.2, H9 | Production traffic relayed by a third party | S |

## E15 — Multi-cloud operations

| ID | Task | Depends on | Deliverable | Size |
|---|---|---|---|---|
| E15.1 | Continuous deployment to cloud A: dev, staging, prod | E0.3, E0.4 | Hosted environments | M |
| E15.2 | KMS adapter per cloud; ADR confirming SLH-DSA-SHAKE-256s support per provider (ML-DSA-87 is not built, PLAN-4). Absorbs E5.5: custody of the production signing keys (log heads, policy list, releases, issuer roots per E0.9) as the owner answers owner-queue entry H2-1, otherwise an ADR, and the rotation runbook | E0.3, E1.3 | `zaru::kms` adapters; private signing keys never leave the custody boundary (KMS per D-020, or what the owner's H2-1 answer sets), with no plaintext export; rotation runbook | M |
| E15.3 | Observability with no identifiers or IPs; SLOs; alerting; incident runbooks agents can follow | E15.1 | Dashboards and runbooks | M |
| E15.4 | Backups and disaster recovery for the log, membership tree, nullifier store and ciphertext | E15.1 | Restore drill passed | M |
| E15.5 | Second cloud, active-active | E15.1, E15.2, H2 | Survives the loss of one cloud | L |
| E15.6 | Abuse controls: anonymous rate limits (E2.4) at the gateway; edge DoS protection that doesn't need identity | E14.2, E2.4 | Load test passed | M |

## E16 — Post-MVP privacy features

| ID | Task | Depends on | Deliverable | Size |
|---|---|---|---|---|
| E16.1 | ZK attribute policies. **Merged into the MVP** (ADR-0077, plan review 1) as E2.7, E5.8 and E8.12, all in M3 | — | See E2.7, E5.8, E8.12 | — |
| E16.2 | Copies at independent storage operators, after M4 (D-047; HAG-70 Q5; research D9). Each operator, contract and cost goes to the owner first (stop condition 6) | E15.5, E4.5 | Client writes to several operators and reads from any | L (3–6 agent-weeks, plus contracts) |

## Parallel tracks

| Track | Epics | Starts after |
|---|---|---|
| Spec and assurance | E0.6 → E0.9 → E10.1 | Day 1 |
| Crypto | E1 → E2, E14.1 | E0.6 |
| Devices | E3 | E1.4, E1.7 |
| Services | E4, E5, E6, E11 | E0.4, then their crypto dependencies |
| Flutter and regression app | E8, E9.1 | E8.1 immediately; real wiring after E1.7a/b |
| Red team | E13 | Alongside each ★ task, from its first PR |
| Operations | E15 | E0.3 |

## Agent operating model

Standing rules live in `CLAUDE.md`. In brief:

- **Agents do all engineering:** code, tests, infra, docs and ADRs. A task is done when its Deliverable exists and every required check is green.
- **Merge policy.**
  - See the Merge policy in `CLAUDE.md`: `.github/protected-paths` holds the light-review list, and every other path is protected.
- **Never assume (D-028).** If the docs don't settle a question, agents stop and ask the owner. Agents decide alone only on reversible implementation mechanics inside an already-specified design.
- **Stop conditions:**
  - clarifications;
  - H-tasks and changes to `decisions.md`;
  - irreversible or public actions;
  - outside contact;
  - money;
  - credentials;
  - security incidents;
  - being stuck after 3 materially different attempts;
  - conflicting docs.

  All of these pause the affected task and raise an `owner-needed` request with options, pros and cons, and a recommendation. Other unblocked tasks continue. Blockers are never worked around. See `CLAUDE.md`.
- **The D-048 review** (HAG-82; replaces consultant review) covers E0.9, every ★ ADR and the audit responses: a research note per design question; independent agent review and a red team, with crypto expertise from a Claude Skill or an agent specialised in crypto red-teaming; machine-checked models (Tamarin or ProVerif, E10.1) for sign-in, channel and pairing, which gate acceptance of the E0.9 ADRs and anything built on them; and the spec published for outside comment. The outside audit (H5; runs before M3, D-023) comes before production launch. Any change to the crypto red-team skill (`.claude/skills/crypto-redteam/`) gets the ★ gates (HAG-82: "Yes, treat skill changes as high-risk"). (Wording approved on HAG-82.)

## Key risks

| Risk | Mitigation | Task |
|---|---|---|
| Keccak STARK too slow or memory-hungry on phones or in browsers | Benchmark first; background proving; recursion or splitting; D-026 latency budget | E2.1, E2.6 |
| Protocol gaps (revocation, stolen-device enrollment) found late | Spec and formal model before code; D-048 review; red team | E0.9, E10.1, E13.5 |
| PIR cost against anonymity set | Spike with a cost model; minimum shard size | E11.1 |
| Split-view deanonymization before witnesses exist | Two-endpoint cross-check; red-team attack; witnesses at M4 | E4.2, E13.4, E4.3 |
| No independent relay at beta | Labelled self-run relay until M4; relay contract is an owner task | E14.2, H9 |
| Audit lead time | Book in week 1 | H5 |
| ZK authorization grows M3 (ADR-0077, confirmed on HAG-70; about 15–22 agent-weeks in all) | Design with no signature check inside the circuit; issuer is the app's own backend (PLAN-6), with a minimum group size; tell the audit firms the added scope at booking | E0.9, E2.7, H5 |
| Docs sync 1 adds about 21–36 agent-weeks to M3 (E3.5, E3.7, E4.4, E5.9, E6.6, E6.7 and their E0.9 and red-team parts) | Spec parts reviewed in parallel; sizes re-checked once E0.9 lands; audit firms told the added scope | E0.9, H5 |
| No witness signs with SLH-DSA at M4 | Reference witness outside parties can run; recruiting or funding goes to the owner when M4 is near (HAG-77 DS-5: "Wait until M4 is near"), as part of H10 | E4.3, H10 |
| Flutter web loads server-delivered code | No web release until signed bundles exist (ADR-0078); web builds before then carry the lower-assurance statement (ADR-0068); signed bundles at M4 | E12.11 |
| Small early anonymity set | One global tree; published set-size metrics | E5.1 |
