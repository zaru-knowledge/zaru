# Research: plan simplification (plan review 1)

2026-12-09 · Plan review the owner asked for (hive card HAG-67) · Branch `plan-review-1` from `main` at `4eafe2a` · Status: **research and proposed plan edits; decides nothing that the owner has not decided**

## 0. What the owner asked, and what this review may change

The owner's words, said in chat on 2026-12-09 (quoted from the orchestrator's record of that chat):

> "infrastructure as a service for developers to utilize to aid in zero-knowledge authentication, authorization, and data CRUD operations"

> "I trust your judgement to edit the plan appropriate and to question for (1) reducing complexity while (2) ensuring security between entities intact and (3) that systems can be customizable for the end developer using the various Zaru features."

> "if 1 type of algorithm is ideal enough, then let's use this for all, rather than mix and match; because we can potentially squeeze in more options or swap out options later so long as the code is written in a structured object oriented way."

Limits this review keeps (the orchestrator's reading of the grant, card HAG-67): the grant covers `docs/implementation-plan.md` (order, staging, merging tasks). Any change to a `decisions.md` row, and anything that lowers a security promise, goes to the owner as a question (section 8). The plan is a protected path, so this branch needs the second review and the red team before it merges.

Owner answers this review applies (word for word, from the cards):

| Card | Owner answer | Recorded in |
|---|---|---|
| HAG-68 | "No elliptic-curve signatures in Zaru at all. We must be quantum secure." | [ADR-0076](../adr/0076-no-elliptic-curve-signatures-anywhere.md) |
| HAG-69 (ask 2) | "zero knowledge is important to be to get correct earlier" | [ADR-0077](../adr/0077-zero-knowledge-authorization-early.md) |
| HAG-51 (ask 2) | "No web release until signed bundles exist; Ask the consultants what more can be done for app delivery" | [ADR-0078](../adr/0078-no-web-release-until-signed-bundles.md), with the question and both chosen options word for word. It changes D-032 as approved; D-031 stays; the app-delivery question is on the [H4 consultant list](../owner/H4-crypto-consultants.md). |
| HAG-61 | "E10.5 owns the check and how each SDK build runs it" | [ADR-0070](../adr/0070-e10-5-owns-the-sdk-build-check.md) |
| HAG-62 | "Whichever answer has the best strong security and allows the end-user developer to decide." | [ADR-0072](../adr/0072-hash-output-lengths-best-security-developer-choice.md) |
| HAG-49 (ask 2) | "Determine the best solution such that the developer can determine what their definition of delete. Zaru as a system as a whole can attempt to securely delete at various levels." | [ADR-0071](../adr/0071-delete-levels-chosen-by-the-developer.md) |
| HAG-59 | "Flip: protected by default" | owner-queue E0.1-12 (CLAUDE.md change is its own task) |

Inputs read but not decided: `docs/research/strict-channel.md` (branch `research-strict-channel-key`) and `docs/research/host-app-trust.md` (branch `research-host-app-trust`). Both were under review when this note was written and have since been reviewed and merged (`main` `de9646d`). Where this review uses them, it says "research candidate".

The pending edits that ADR-0069 to ADR-0077 and [fix report 2](../reviews/e0.6-threat-model/4-fix-report-2.md) list are not redone here. Of the plan items in that list, this branch applies only the ones the brief names: item 6 (E10.5), item 12 (compatibility mode) and item 13 (zero-knowledge authorization). Items 1 to 5 and 7 to 11 stay pending for the docs-sync pass; none of the edits here touch the same words.

Terms used here:
- **MVP (M3):** milestone M3 in the plan. This doc never says "first release".
- **Algorithm id:** the suite ID every ciphertext, proof and token carries, checked against the SLH-DSA-signed policy list (`architecture.md`, Crypto agility; task E1.5).
- **PIR (private information retrieval):** a way to read a record from a server without the server learning which record.
- **ZK authorization:** a user proves a role or attribute without revealing which user they are.

## 1. Summary

- **Compatibility mode leaves the MVP.** With no ES256 (HAG-68) it cannot exist as D-012 defines it. Its tasks (E5.2, E5.4) are deferred, not deleted, until the owner words D-012. E5.5 merges into E15.2. Strict mode is the one sign-in mode in the MVP.
- **ZK authorization moves into the MVP (M3)** as three new tasks (E2.7 ★, E5.8 ★, E8.12 ★) and replaces E16.1. M3 placement is the agent reading of ADR-0077, pending the owner's confirmation on hive card HAG-70 (last question). It adds, as an estimate, 8 to 12 agent-weeks for the three new tasks (15 to 22 in all with design, formal model and red team), one more circuit and one issuer protocol to the audit, and three more red-team briefs. The reading fits **if** E0.9 can use a hash-based attribute tree rather than verifying a signature inside the circuit (section 4).
- **Web releases only once signed bundles exist** (HAG-51, [ADR-0078](../adr/0078-no-web-release-until-signed-bundles.md)). Web development and the regression app on web continue; the web release moves to M4 with E12.11, as the chosen option said. D-016 must be reworded by the owner. (The owner has since answered PLAN-5: "Web at M4 with signed bundles; reword D-016"; D-016 is in the `decisions.md` table, approved on HAG-79.)
- **E10.5 moves into the MVP (M3).** The owner made the build check required (D-031, approved) and gave it to E10.5; the MVP publishes the SDK (E8.10), so the check has to exist by then.
- **One default per function, behind an algorithm id** (section 3). E1.5 becomes the registry. The two KEM families stay together because the mix *is* the protection (D-007).
- **One signature scheme is possible**: SLH-DSA-SHAKE-256s alone, once compatibility mode is gone (section 5). It is a D-008 change and is tied to H2-1 (no managed KMS holds SLH-DSA-SHAKE-256s). It is gated on the strict channel authenticating the backend by KEM decapsulation (ADR-0074, research). Owner question.
- **PIR stays in the MVP.** A read without PIR would tell Zaru which records each anonymous user reads, link a user's records to one another, and, for the Merkle-path fetch, which device signs in (section 6). Deferring it would lower D-002 and D-013; this review does not recommend it.

## 2. Per epic: keep, merge, defer or cut

"Cut" here never deletes a row: a row that leaves is marked deferred or merged, so the history stays traceable.

| Epic | Verdict | What changes | Why |
|---|---|---|---|
| E0 Foundations | **Keep** | E0.9 delivered in four reviewable parts (sign-in and devices; vault; strict-mode channel and backend key; ZK authorization) so consultant review can run in parallel. "(strict and compat)" removed | E0.9 is on the critical path and now carries 23 requirements plus ZK authorization; one monolithic review is the largest schedule risk |
| E1 Crypto core | **Keep** | E1.5 becomes the algorithm registry: every swappable function has an id, and the MVP registers one per function. E1.3 builds ML-DSA-87 only if the owner keeps it (Q2). E1.7c stays post-MVP | Delivers the owner's "structured" swap point once, in the core, instead of per SDK |
| E2 Zero-knowledge proofs | **Keep, grow** | New E2.7 ★ attribute circuit. E2.5 verifies attribute proofs too | ZK authorization in the MVP (ADR-0077) |
| E3 Device secrets and pairing | **Keep** | No change here. Host-app key custody (research candidate `KeyCustody`) waits for the owner's answer on that research | Pending items 2 and 11 of fix report 2 are applied by the docs-sync pass |
| E4 Transparency log | **Keep** | Log entries may also carry attribute-issuer roots (per E0.9) | The log is already the trust anchor; reuse beats a second one |
| E5 Anonymous identity service | **Merge and defer** | E5.2 (compat sign-in) and E5.4 (OIDC provider) deferred until the owner words D-012. E5.5 merged into E15.2. E5.6 loses mode and redirect URIs; its API keys wait for the E0.9 meter design. New E5.8 ★ attribute issuance. E5.7 stays post-MVP | No ES256 (ADR-0076). In strict mode the backend stores the nullifier, so Zaru needs no sign-in endpoint. KMS work was split across two tasks |
| E6 Private vault | **Keep** | No change. Deletion levels (ADR-0071) wait for E0.9. E6.5 stays post-MVP | Data CRUD is a core promise |
| E7 Recovery | **Keep** | E7.3 and E7.4 stay post-MVP | D-015 |
| E8 Flutter SDK | **Keep, trim** | E8.3 and E8.5 drop compat mode and `oidcToken()`. New E8.12 ★ attribute proof API. E8.11 stays post-MVP | One mode; ZK authorization needs an API |
| E9 Developer platform | **Keep** | E9.2 no longer waits on E5.4. E9.4 stays at M4; which algorithm and policy choices it offers waits for Q6 | — |
| E10 Security assurance | **Keep, reorder** | E10.5 moves to M3 and owns the build check (ADR-0070). E10.1 and E10.2 cover attribute proofs | D-031 is required; the MVP publishes the SDK |
| E11 PIR | **Keep** | One PIR scheme by default, chosen by E11.1; whole-shard download costed as an option (section 6). E11.3 stays post-MVP | D-013; see the leak analysis |
| E12 Multi-framework and server SDKs | **Keep** | E12.3 ★ is now the only way to verify a sign-in, enforces single-use challenges, and verifies attribute proofs once E2.7 lands. E12.4 waits on E5.3, not E5.4, and on E12.11 (web). E12.6 to E12.10 stay at M5. E12.11 gates the web release | Strict is the only mode, so the server SDKs are mandatory |
| E13 Red team | **Keep** | E13.3 and E13.5 cover the attribute circuit and issuance; "compat-token boundaries" removed | D-024 |
| E14 Network privacy | **Keep** | No change | D-014 |
| E15 Multi-cloud operations | **Merge** | E15.2 absorbs E5.5 (key custody and rotation runbook) and becomes an M2 gate | Production signing keys are needed before M2 (H13); no gate held E15.2 before |
| E16 Post-MVP privacy | **Merge into E2, E5, E8** | E16.1 replaced by E2.7, E5.8 and E8.12 at M3 | ADR-0077 |

## 3. Function → one default now → interface and algorithm id → later options

The rule (owner): one algorithm per job where one is good enough, swappable later behind a structured interface. The interface is the algorithm id (E1.5); the policy list, signed with SLH-DSA, says which ids a client accepts. The ids below are placeholders; E1.5 sets the format.

Where the developer may choose, the choice is among options that all meet the floor E0.9 sets under ADR-0059 ("every level counts against the D-004 attacker"); whether that is the rule is Q6.

| Function | One default now | Interface · algorithm id | Later options | Fixed or developer's choice | Rows |
|---|---|---|---|---|---|
| Hash, commitments, Merkle trees | SHAKE256, lengths from the E0.9 table (ADR-0072) | `zaru::hash` · `h:shake256-<bits>` | Other lengths above the floor (ADR-0072) | Length per value: developer above the floor, if E0.9 allows | D-005 |
| Key derivation | SHAKE256-based KDF | `zaru::kdf` · `kdf:shake256` | — | Fixed | D-005, D-009 |
| Symmetric encryption | AES-256-GCM-SIV | `zaru::aead` · `aead:aes256-gcm-siv` | None without a D-009 change | Fixed | D-009 |
| Key exchange | ML-KEM-1024 **+** Classic McEliece (one parameter set, picked in E1.1), SHAKE256 combiner | `zaru::kem` · `kem:mlkem1024+mce<set>` | A different code-based partner if H4-2 says so | Fixed. **Two families is the protection, not a mix to simplify** | D-007 |
| Signatures | SLH-DSA-SHAKE-256s (ML-DSA-87 only if Q2 keeps it) | `zaru::sig` · `sig:slhdsa-shake-256s` | ML-DSA-87 as a registered id | Fixed | D-008, D-020 |
| Zero-knowledge proofs | One Keccak-committed STARK stack, chosen by E2.1 | `zaru::zk` · `zk:<stack>-keccak` | Another stack after a new spike | Fixed | D-006 |
| Passphrase hardening (kit) | Argon2id, parameters from ADR-0058 | `zaru::pwhash` · `pw:argon2id` | — | Fixed | — (D-015 for the kit) |
| Private reads | One PIR scheme, chosen by E11.1 | `zaru::pir` · `pir:<scheme>` | Whole-shard download (no lattice assumption); ORAM (E11.3) | Fixed in MVP; per collection later | D-013 |
| Network privacy | OHTTP with hybrid HPKE | `zaru::net` · `ohttp:hpke-<kem id>` | Other relay operators (E14.4) | Fixed | D-014 |
| Sign-in verification | Strict mode, verified by the server SDK | `Verifier` (E12.3) · proof suite id | A compatibility path with no elliptic curve, only if the owner allows (Q1) | Fixed | D-012, D-017 |
| Backend key for the channel | Research candidate: `issuerCertified` | `BackendTrust` | `developerPinned`, both together, `outOfBand` | Developer, among policies that meet D-004 (research Q2) | D-010, ADR-0074 |
| Channel traffic | Research candidate: fresh hybrid KEM per session, re-key | channel suite id | Out-of-band secret hook | Developer adds the hook | D-007, D-009, ADR-0075 |
| Key custody on the device | Research candidate: `in_app_sealed` | `KeyCustody` | `in_app_hardware_only`, `isolated_frame`, `zaru_app` | Developer | D-011, ADR-0073 |
| Device sealing | Hardware AES per platform (Keychain, Keystore) | `Sealer` (E3.1) | — | Fixed per platform | D-011 |
| Authorization | ZK attribute proof over an issuer's attribute tree (proposed, section 4) | `AttributeProof` · `authz:attr-tree-v1` | App decides on the Zaru user ID (always possible); third-party issuers | Developer chooses which attributes and policies | D-006, ADR-0077 |
| Delete | E0.9 designs levels (ADR-0071) | `DeletePolicy` | More levels later | Developer (owner answer) | D-013 |
| Sync conflict rule | Newest write wins (Lamport clock) | `SyncPolicy` | Merge functions later | Fixed in MVP | — |
| Recovery | Printed kit | `RecoveryMethod` | Guardians, operators (M6) | Fixed in MVP | D-015 |
| Signing-key custody | Per H2-1 answer | `zaru::kms` adapter (E15.2) | Other providers | Fixed | D-020 |
| Storage | S3-compatible object storage, Postgres | storage adapter | Other providers | Operator | D-021 |

## 4. ZK authorization in the MVP (M3): design shape, size, audit cost, and whether the reading fits

The orchestrator's reading (HAG-67, ADR-0077): ZK authorization is designed in E0.9 and built inside the MVP (M3), beside the sign-in circuit in E2; the MVP line stays at M3. This is an agent reading, not an owner answer: the owner is asked to confirm it on hive card HAG-70 (last question, open). Until then the plan's M3 placement rests on that reading.

### 4.1 Design shape (for E0.9 and the consultants, not decided here)

Banned options: BBS+ and CL-style anonymous credentials rest on pairings or number theory (D-004, D-006). Two shapes use only approved primitives:

- **A. Attribute tree (proposed default).** The issuer adds a leaf `SHAKE256("attr" ‖ attribute ‖ commitment to a user secret)` to its attribute tree and signs each root with SLH-DSA; roots go to the log or are published by the issuer (E0.9 decides). The user proves in a STARK: the leaf is under a published root; the attribute meets the policy (for example "role = moderator" or "age ≥ 18"); a per-verifier nullifier stops reuse. No signature is checked inside the circuit. It reuses the Merkle and SHAKE256 gadgets of E2.2 and the non-membership gadget of E2.3 for revocation.
- **B. Signed credential.** The issuer signs the attribute with SLH-DSA and the user proves knowledge of a valid signature inside the STARK. An SLH-DSA-256s verification is thousands of hash calls, which multiplies proving time and memory on phones (OP-6, D-026). Use only if A cannot meet a requirement.

Two forms the API must keep apart, because their value differs:
- **Bound to the user ID (`P`).** The app learns "user `P` has role X". The app already knows `P` (D-003(2)), so the app-decides pattern (keep roles in the backend against `P`) gives the same result with no new cryptography.
- **Not bound to `P`.** The app learns "some user with role X did this" and not which one. This is what only ZK authorization can give (for example anonymous moderation, voting, or an age check that does not reveal the account).

If the issuer is also the verifier (the app's own backend), the unbound form can be undone by that same party unless E0.9 forbids it (red team of plan review 1): many roots or tiny trees narrow the user down (as F-10); an attribute value given to one or a few users names them; a stable per-verifier nullifier with a verifier-chosen challenge links one user's proofs (as F-09); and a proof sent in the session where the user is signed in as `P` is linked by connection or timing. E0.9 part 4 must therefore set: log-published, rate-limited issuer roots; a minimum anonymity set per attribute value; challenge and nullifier rules; leaf binding to the enrolled account (as F-08); and a transport that does not tie the proof to the signed-in session.

### 4.2 Tasks and size

S is up to 1 week, M 2–3 weeks, L 4 weeks or more, for one agent-assisted engineer (plan definitions).

| Task | What | Size | Agent-weeks (estimate) |
|---|---|---|---|
| E0.9 part 4 ★ | Design: issuer model, statement, revocation, unlinkability, where roots live | adds about M to an L task | 2–3, plus consultant time |
| E2.7 ★ (new) | Attribute circuit with property tests | L | 4–6 |
| E5.8 ★ (new) | Attribute issuance: tree, signed roots, revoke; issuer keys | M | 2–3 |
| E8.12 (new) | Dart API `proveAttribute`; server SDK `verifyAttribute` | M | 2–3 |
| E2.5, E12.3 | Verifier and server SDK extended | S | about 1 |
| E10.1 | Formal model extended to attribute proofs | adds about M | 2–3 |
| E13.3, E13.5 | Three more red-team briefs (D-024) | adds about M | 2–3 |
| **Total build** | | | **about 15–22 agent-weeks, of which 8–12 are the three new tasks** |

**Audit (E10.2).** One more circuit and one more issuer protocol, beside the membership, revocation and rate-limit circuits. As an estimate, about a quarter to a third more circuit-audit scope; the money figure comes from the audit firms' quotes (H5), which this review cannot give. The booking (H5) should say now that this scope is coming.

**Schedule.** E2.7 follows E2.3 (the plan makes it depend on E2.2, E2.3 and E0.9). The audit (E10.2) now waits on E2.7 and E5.8, so it waits on the chain E2.2 → E2.3 (M) → E2.7 (L) → E5.8 (M), which is likely longer than the SDK chain E2.2 → E2.6 → E8.4 → E8.7. As an estimate, M3 may slip by that difference. The pressure is also on E0.9 (critical path, consultants).

### 4.3 Does the reading fit?

**It fits, with three conditions.** Said plainly:
1. E0.9 must be able to use shape A (no signature inside the circuit). If only shape B works, the extra proving cost may break the 60-second budget (D-026) on mid-range phones, and M3 slips by the length of the extra work.
2. Who issues attributes in the MVP is the owner's answer to Q4 (open). This review recommends the app's own backend, with the linking cost in section 4.1. Third-party issuers (an attribute issued by one party and shown to another app) add cross-app unlinkability and revocation questions that E0.9 would also have to settle.
3. `product.md` lists "Zaru Policy (post-MVP)" and the plan's out-of-scope list named "ZK attribute policies". This branch edits the plan; `product.md` is outside this review and needs its own edit.

## 5. ML-DSA-87 now that ES256 is gone: is one signature scheme possible?

D-008: "SLH-DSA-SHAKE-256s ... for log heads, the algorithm policy list, releases and anything long-lived. ML-DSA-87 only where size forces it, such as tokens."

Where the docs use or would use ML-DSA-87 today:

| Use | Source | Still there? |
|---|---|---|
| Detached signature on the compat OIDC token | D-012, E5.4 | **Gone** with compatibility mode (ADR-0076) |
| Signing keys held in KMS: "ML-DSA-87; SLH-DSA where supported" | E5.5, D-020 | Only because no managed KMS offers SLH-DSA-SHAKE-256s (H2-1). With no token to sign, KMS ML-DSA-87 has nothing left to sign |
| OIDC key in the log | `architecture.md` (Transparency) | Gone with compatibility mode |
| Backend signs its fresh KEM key per handshake: "SLH-DSA or ML-DSA" | strict-channel research A.4 (not decided) | **Open**. A per-handshake SLH-DSA-256s signature is about 30 KB and slow to make (time UNVERIFIED; E1.1 measures it). The backend can instead prove itself by decapsulating with its certified KEM key, so no per-handshake signature is needed at all |
| Attribute-issuer roots | section 4 (proposed) | Infrequent; SLH-DSA fits |
| Log heads, policy list, releases, witness co-signatures | D-008, D-019 | SLH-DSA already |

Sizes from FIPS 204 and FIPS 205: ML-DSA-87 signature 4,627 bytes, public key 2,592 bytes; SLH-DSA-SHAKE-256s signature 29,792 bytes, public key 64 bytes.

**Answer: yes, one signature scheme (SLH-DSA-SHAKE-256s) is possible**, if: (a) the strict-mode channel authenticates the backend by decapsulating with its certified KEM key, not a per-handshake signature. This is a **gate on applying Q2, not an assumption**: it is still a research candidate under ADR-0074, so Q2 is not applied until that research settles it, and E10.1 must prove implicit authentication, resistance to key-compromise impersonation and forward secrecy for that channel; (b) log heads are signed no faster than SLH-DSA-256s signing allows (E1.1 measures; batching heads is the fallback); (c) H2-1 is answered with a custody that holds SLH-DSA keys. Gains: one less primitive to wrap, test and audit (half of E1.3, part of E13.2), and no signature that rests on lattices; every signature rests on hashes only. Cost: D-008 changes; ML-DSA-87 stays a registered algorithm id that is not built. This raises the security floor rather than lowering it, but it is a `decisions.md` change, so it is Q2.

## 6. What a private read without PIR would leak (before any word on deferring PIR)

Today a read fetches the client's own addresses by PIR, through OHTTP, and the server learns only "some record in this shard was read" (`architecture.md`, Vault; D-013). The PIR service also serves the Merkle-path table that every sign-in uses (E11.2).

If reads instead fetched addresses directly (still through OHTTP, still end-to-end encrypted):

1. **Which record is read, and how often.** Addresses are stable (`SHAKE256("addr" ‖ k_coll ‖ seq)`), so Zaru counts reads per record over time.
2. **Which records belong together.** Records fetched in one session, one batch or a tight burst are one user's. Over time Zaru rebuilds each anonymous user's set of records, their collection sizes and growth. OHTTP hides the IP, not the grouping.
3. **Sync walks give away the sequence.** Sync walks `seq = 0, 1, 2, …` (E6.4); without PIR the walk itself shows which addresses form one collection and where it ends.
4. **Reads link to writes.** A read of an address links to the anonymous write that created it, and to its update times, which undoes much of what anonymous writes (E2.4) buy.
5. **Sign-in becomes visible.** Without PIR on the path table, the fetch names the leaf, so Zaru learns which enrolled device is about to sign in, and when. In strict mode that fetch is Zaru's only contact (`architecture.md`, Sign-in), so this would break G1 in the threat model ("the server must not learn who signed in"). Downloading the whole tree avoids it, at a cost that grows with every user.
6. **Cross-session and cross-app links.** A user who reads the same records from two apps or two devices is linked across them by address.

**What it would not leak:** content (still encrypted under `k_data`, D-009) and the IP address (OHTTP).

**Conclusion.** Deferring PIR would lower D-002 ("the server must not learn ... what they read") and contradict D-013 ("Private reads use PIR ... and are part of the MVP"). This review does not recommend it. The simplification it does recommend: one PIR scheme by default (E11.1 picks it), and E11.1 also costs a **whole-shard download** option. Downloading every record of a shard gives the same privacy as PIR over that shard (the server learns the shard either way, OP-4) and rests on no lattice assumption, which also answers the second-assumption question (ADR-0063), at a bandwidth cost per read that grows with shard size. It suits small shards, such as the Merkle-path table early on. Making it the default would change D-013's "lattice-based" wording, so it waits for the spike and is Q5.

## 7. Plan edits on this branch, and every decision row each touches

All edits are in `docs/implementation-plan.md`. "Owner basis" is the answer or record that allows the edit; "rows" lists every `decisions.md` row the change touches, with what still needs the owner.

| # | Edit | Owner basis | Rows touched | Still needs the owner |
|---|---|---|---|---|
| P1 | Compatibility mode out of the MVP: definition of done; M1 and M2 text; E0.9 "(strict and compat)"; E5.2 and E5.4 deferred (rows kept); E5.6 loses mode and redirect URIs; E8.3 and E8.5 strict only, `oidcToken()` removed; E8.1 "tokens" becomes "attribute proofs"; E9.1 and E9.4 lose "modes"; E13.5 "compat-token boundaries" removed; dependencies on E5.2 and E5.4 moved (E8.4, E9.2, E12.4, E13.4, E13.5, E5.6); critical path through E5.3; key risk "Compat mode mistaken for full security" retired; out-of-scope list | HAG-68 (ADR-0076: "No task may build or pin an ES256 signer") | D-003(1), D-008 ("such as tokens"), D-012, D-017 (server SDK becomes mandatory; consistent), D-019 (server keys in the log; the OIDC key is named in `architecture.md`), D-025 ("both modes") | D-012 and D-003(1) wording (Q1); D-025 "both modes" wording |
| P2 | E5.5 merged into E15.2 (row kept, marked merged); E15.2 deliverable gains key custody per H2-1 and the rotation runbook, and keeps E5.5's criterion: private signing keys never leave the custody boundary (KMS per D-020, or what the H2-1 answer sets), no plaintext export; E15.2 joins the M2 gate | ADR-0076 (E5.5 holds no ES256 key); plan mechanics | D-008, D-020 | H2-1 (open) |
| P3 | ZK authorization in M3: new E2.7 ★, E5.8 ★, E8.12; E16.1 marked merged; M3 gate and M6 text; definition of done gains a line; E0.9, E2.5, E10.1, E10.2, E12.3, E13.3, E13.5 rows extended; out-of-scope list | HAG-69 ask 2 (ADR-0077, agent reading as stated there; confirmation asked on HAG-70, last question) | D-002, D-003(2), D-005, D-006, D-008, D-019 (issuer roots in the log, if E0.9 puts them there), D-023, D-024, D-026, D-030 (approved, not yet in the file) | Q4 (who issues attributes); M3 placement (HAG-70); `product.md` "Zaru Policy (post-MVP)"; a threat-model issuer entry (docs-sync list, [fix report 2](../reviews/e0.6-threat-model/4-fix-report-2.md)) |
| P4 | Web behind signed bundles: definition of done (iOS and Android at M3; web released with E12.11 at M4); M1 text; E8.10 publishes for iOS and Android, web support published only after E12.11; M4 text | HAG-51 ask 2 ("No web release until signed bundles exist"; the option said "This moves web out of the first release") | D-016 ("MVP client platforms: iOS, Android, Web"), D-032 (approved; this answer changes it), D-010 | D-016 and D-032 wording (Q3); recorded in ADR-0078 |
| P5 | E10.5 moves to M3, owns the developer build check and how each SDK build runs it; E8.10 depends on E10.5 | HAG-61 (ADR-0070); D-031 approved on HAG-51 | D-019 (release hashes), D-031 (approved, not yet in the file), D-022 | None. It raises, not lowers, a promise |
| P6 | E1.5 becomes the algorithm registry (one default per function, an id per function) | Owner's simplicity rule (chat) | D-005 to D-009, D-011, D-013, D-014 (none reworded) | Q6 (developer choices only above the floor) |
| P7 | E0.9 delivered in four reviewable parts | Plan mechanics | — | None |
| P8 | E11.1 also costs a whole-shard download option; one PIR scheme by default | Owner's simplicity rule; ADR-0063 | D-013 (none reworded) | Q5, only if the spike recommends it as default |

Not edited here (left for the docs-sync pass, fix report 2 items 1–5 and 7–11): E0.9's 23 requirements, E3.1, E8.1, E12.3 channel text, E8.10 and E9.5 web statement, E0.2 build-chain text, E15.2 KMS-without-TLS text, E4.3, E11.1 second assumption, E3.3 pairing secret.

## 8. Questions for the owner

Each can be answered in one reply. The first option is the recommended one. The card's wording of Q1 to Q6 is copied into `owner-queue.md` as PLAN-3 to PLAN-8.

**Q1. Compatibility mode: what should D-012 now say?** Without elliptic curves, the standard sign-in token (ES256) cannot exist, so today there is one sign-in mode: strict, where the app's backend checks the proof with the Zaru server SDK and Zaru is not contacted. Rows: D-012, D-003 limit 1, D-008, D-025.
- **Strict only for now, room left for a later compatibility path that uses only post-quantum signatures (recommended).** The plan keeps E5.2 and E5.4 as deferred rows. Pro: developers who cannot add an SDK may get a path later, still quantum-safe. Con: a later path would bring back D-003 limit 1 (Zaru sees the pseudonym, app and time) for apps that use it; standard OIDC libraries do not accept post-quantum signatures today.
- **Drop compatibility for good.** Pro: one mode, forever; D-003 limit 1 is deleted. Con: every backend must always add a Zaru server SDK, with no later path (in the MVP this holds under both options).

**Q2. One signature scheme: SLH-DSA only?** With the token gone, nothing in the docs needs ML-DSA-87 (section 5). Rows: D-008, D-020; tied to H2-1.
- **SLH-DSA-SHAKE-256s only; ML-DSA-87 kept as a registered id, not built (recommended).** Pro: every signature rests on hashes alone; one primitive less to build, test and audit. Con: signatures are about 30 KB and slow to make; applied only once the strict channel is shown to authenticate the backend by decapsulation with its certified KEM key (gate, section 5; ADR-0074 research); key custody depends on the H2-1 answer, since no managed KMS holds SLH-DSA-SHAKE-256s.
- **Keep both as D-008 says.** Pro: ML-DSA-87 is in AWS and Google KMS today. Con: a second primitive and a lattice assumption for signatures, with no current use.

**Q3. Web: when does it release?** You chose "No web release until signed bundles exist"; the option said this moves web out of the MVP. D-016 still lists Web as an MVP platform. Rows: D-016, D-032.
- **Web releases at M4 with signed bundles (E12.11); D-016 is reworded (recommended).** This is what you chose. Web is still built and tested from the start, so nothing is lost. Pro: smaller MVP. Con: outside web developers wait until M4.
- **Pull E12.11 into the MVP, so web releases at M3 with signed bundles.** E10.5 is already moved to M3 for the build check, so the added task is E12.11 (size M). Pro: D-016 stays as written. Con: more MVP work; signed bundles still rest on what browsers support.

**Q4. ZK authorization in the MVP: who may issue attributes?** A user proves a role or fact (for example "moderator", "over 18") without revealing which user they are. Rows: D-002, D-003(2), D-006, D-030.
- **The app's own backend only, in the MVP; other issuers later (recommended).** Pro: keeps the added size at an estimated 8 to 12 agent-weeks for the new tasks, 15 to 22 in all, plus about a quarter to a third more circuit-audit scope, with one circuit and one issuer library. Con: a fact proven to one app by another party (for example an age check from a third party) comes after M3. Con: issuer and verifier are the same party, so the unbound form protects only if E0.9 enforces log-published, rate-limited issuer roots, a minimum anonymity set per attribute value, nullifier and challenge rules, and a transport that does not link the proof to the signed-in session.
- **Any issuer from the start.** Pro: the full feature. Con: E0.9 must also settle cross-app unlinkability and revocation across issuers; M3 likely slips.

**Q5. Private reads: may the PIR spike (E11.1) cost a "download the whole shard" option that rests on no lattice assumption?** It gives the same privacy as PIR over a shard, at more bandwidth per read. Row: D-013 says "lattice-based".
- **Yes, cost it in the spike; you decide after (recommended).** Pro: may remove the lattice assumption from reads and answer ADR-0063. Con: none until a choice is made.
- **No, lattice PIR only.**

**Q6. Developer choices: may a developer ever pick an option weaker than the protocol's minimum?** You asked for options per use case; you also ruled that every security level counts against the D-004 attacker (ADR-0059). Rows: none reworded; it sets how every "developer's choice" in section 3 works.
- **No: every option the SDK offers meets the minimum E0.9 sets; developers choose among strong options (recommended).** Pro: "Zaru" means one floor everywhere; the strict-channel research recommends the same (no trust-on-first-use). Con: fewer choices.
- **Yes, with a plain label on the weaker option.** Pro: more freedom. Con: the guarantee then depends on each developer's choice, and labels get ignored.

## 9. What this doc does not do

It does not edit `CLAUDE.md`, `decisions.md`, `architecture.md` or `product.md`, lower any promise, merge, delete, or contact anyone. Size and agent-week figures are estimates from the plan's own size scale, not measurements. SLH-DSA-256s signing time is UNVERIFIED and is for E1.1 to measure.
