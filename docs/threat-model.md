# Zaru — Threat Model

2026-12-08 · Task E0.6 · Seeded from [decisions.md](decisions.md) and [architecture.md](architecture.md). Revised 2026-12-09 after independent review and the owner's first answers, and again after the red team and the third review.

**Docs sync 2 (2026-12-09).** `architecture.md` was edited to match the owner's answers on hive cards HAG-51 to HAG-77 (docs sync 1, plus the HAG-77 answers in docs sync 2). Section 1a lists what those answers changed here; rows that described compatibility mode or ML-DSA-87 are marked superseded rather than deleted, so findings and answers keep their history. Citations `[A:n]` still point at the earlier `architecture.md` (commit `c53b4a0`, the planning-docs commit; `edb7400` was its SHA-1 id before the SHA-256 conversion, mapped in [reviews/sha256-conversion.md](reviews/sha256-conversion.md)); new text cites `architecture.md` by section name. Change list: [reviews/docs-sync-2/0-change.md](reviews/docs-sync-2/0-change.md).

This document says who attacks Zaru, what they are after, where trust changes hands, and, for every guarantee in D-002 and every limit in D-003, which mechanism upholds it and which open problem still threatens it.

It records what the docs say. It decides nothing. Where the docs leave a gap, contradict each other, or name no defence for a threat, that is written down as a **finding** (section 9) and raised in [owner-queue.md](owner-queue.md). No finding is resolved here. Where the owner has answered one, section 9 records the answer.

## 1. How to read this

**Authority.** `decisions.md` and `architecture.md` outrank this document. If it differs from either, they are right and this document has a bug. One exception: where an owner answer recorded in an Accepted ADR (section 9, "Owner answers") changes what one of those docs says, the older text does not simply win. Until that doc is edited through the protected-path process, a task touching that point stops and asks the owner (`CLAUDE.md`, stop condition 10).

**References.** Every claim carries its source.

| Form | Means |
|---|---|
| D-004 | A row of `docs/decisions.md` |
| [A:25] | Line 25 of `docs/architecture.md` at commit `c53b4a0` |
| E2.4, H9, OP-3 | A task, owner task or open problem in `docs/implementation-plan.md` and `docs/architecture.md` |
| [C: Merge policy] | A section of `CLAUDE.md` |
| [PR:93] | Line 93 of `docs/product.md` at commit `c53b4a0`. Product context only; it ranks below the architecture |
| F-08 | A finding in section 9 |

**Terms.**

- **STARK:** the zero-knowledge proof system Zaru uses, built on hashes only (D-006).
- **PIR (private information retrieval):** a way to read a record without the server learning which one (D-013).
- **OHTTP (Oblivious HTTP):** a relay sees who is asking but not what; the gateway sees what but not who (D-014).
- **KEM (key encapsulation mechanism):** how two parties agree on a key over a network (D-007).
- **Pseudonym `P`:** a user's stable ID inside one app. **Nullifier `N`:** a one-time value that stops a proof being replayed.
- **Strict mode:** the only way an app integrates (D-034). **Compatibility (compat) mode** was a second way, defined in D-012 and dropped for good (HAG-67 Q1); rows that still name it are marked superseded.

## 1a. What the owner's answers changed since this was written

Each line names the answer, where it now lives, and the rows below it supersedes or narrows. Batch 1 of `decisions.md` was approved on hive card HAG-79 (2026-12-10) and is in its table, so every D-entry cited here binds.

| Owner answer | Now in | Rows here it changes or qualifies |
|---|---|---|
| Compatibility mode dropped: HAG-67 Q1, "Drop compatibility mode for good" | `architecture.md` Guarantees, Sign-in; D-012 removal, D-034 | Terms; AS-8, AS-15; TB-9; S-2 (compat part), S-8, S-11; B-5; section 6.7 (L1); the third non-goal and the compatibility row of section 8 |
| No elliptic-curve signatures: HAG-68, "No elliptic-curve signatures in Zaru at all. We must be quantum secure." | ADR-0076; `architecture.md` Cryptographic baseline | Section 2 (what is left classical: TLS only) |
| SLH-DSA the only signature, witnesses too: HAG-67 Q2, HAG-64 | D-008, D-019 | The two signature rows of section 2; AS-15 |
| Host app reads its own users' data by default; stronger custody a developer option: HAG-63; HAG-77 DS-6, "Correct" | D-003 (4), D-046 | TB-2 and F-04 (answered); the new limit (4) is recorded in TB-2 and section 8 |
| Backend key chain, unlisted by default, record only, three master keys with any two signing: HAG-64; HAG-77 DS-2, "Any two sign the middle key and master-key changes" | D-040 | AS-22, TB-8 (E0.6-35 answered) |
| Fresh key per session, vault, optional out-of-band secret: HAG-65 | D-041 | TB-8 (E0.6-36 answered); a new residual risk, recorded channel traffic |
| Availability only, freshness window W (15 minutes default, 24 hours ceiling), key-change marks: HAG-70 | D-037, D-019 | S-13 (E0.6-37 answered: the non-goal does not cover making new data readable) |
| Data-key epochs, kit reprint, per-record destroyable keys, `P` never rotates: HAG-75 | D-042, D-015 | AS-1, AS-2, AS-5 (the kit holds the current epoch; older kits open only older data) |
| ZK authorization in M3, issued only by the app's own backend: HAG-69, HAG-70, HAG-67 Q4 | D-043 | No row yet: the attributes a backend issues are an asset E0.9 designs for |
| Web released only with signed bundles: HAG-51, HAG-67 Q3 | ADR-0078; D-016, D-032 | Section 8 web rows |

## 2. The D-004 attacker

D-004 defines the attacker every design choice is measured against.

| | What the docs say | Source |
|---|---|---|
| Capability | Fast factoring and discrete log, with unlimited memory. Covers quantum computers and classical breakthroughs | D-004 |
| Also | Records all traffic | [A:25] |
| Must not get | Any key, plaintext or forgeable credential | [A:25] |
| Primary defence | No RSA, elliptic curves or pairings anywhere load-bearing; a hybrid lattice + code KEM; hash-based signatures and STARKs | [A:25] |

**What this attacker breaks.** Everything built on RSA, finite-field or elliptic-curve DH/DSA, or pairings (D-004). In practice that means:

- TLS certificates, so a man-in-the-middle is possible on any TLS link (D-010).
- P-256 keys in Secure Enclave and StrongBox (D-011).
- The ES256 signature on compatibility-mode tokens, so those tokens can be forged [A:201]. The owner has since ruled out elliptic-curve signatures anywhere ([ADR-0076](adr/0076-no-elliptic-curve-signatures-anywhere.md)); `architecture.md` now drops compatibility mode, and the compat rows below are marked superseded (section 1a).

The attacker records all traffic [A:25]. It follows that a later break also opens whatever was sent earlier under the broken scheme. That is an inference; no doc states it.

**What D-004 does not grant.** D-004 grants fast factoring and discrete log, and unlimited memory. It names no attack on hashes, symmetric ciphers, lattices or codes, and Zaru's primitives are chosen from those families. D-004 also says the attacker "covers quantum computers", and D-009 counts Grover's algorithm against symmetric keys, so generic quantum attacks on those families are inside the model. The docs do not say whether their other security levels are classical or quantum figures (F-20), or what unlimited memory does to Argon2id (F-19).

| Function | Primitive | Rests on | Source |
|---|---|---|---|
| Hashing, commitments, Merkle trees, KDF | SHAKE256; 512-bit outputs for long-lived values | Hash | D-005, [A:36] |
| Zero-knowledge proofs | STARK with Keccak commitments, at least 128-bit proven soundness | Hashes and Reed–Solomon proximity | D-006, [A:37] |
| Key exchange | ML-KEM-1024 + HQC-5, SHAKE256 combiner (D-007 as changed on HAG-18; wording pending owner approval) | Lattices and codes; both must break | D-007, [A:38] |
| Signatures (every one Zaru makes, and log witnesses) | SLH-DSA-SHAKE-256s only | Hash only | D-008, [A:39] |
| ~~Size-bound signatures (tokens)~~ | ~~ML-DSA-87~~ | *Superseded:* with no tokens, ML-DSA-87 is not built (D-008, HAG-67 Q2); it keeps a registered algorithm id | D-008, [A:40] |
| Symmetric encryption | AES-256-GCM-SIV | Symmetric; 128-bit margin against Grover at 256-bit keys | D-009, [A:41] |
| Passphrase hardening (kit only) | Argon2id | No number theory. What it is worth against unlimited memory is not stated (F-19) | [A:42] |
| Private reads | LWE-based PIR | Lattices only (F-24) | D-013, [A:43] |
| OHTTP encapsulation | HPKE with the hybrid KEM | Lattices and codes | D-014, [A:44] |

A break of lattices or codes is a listed residual risk, not part of D-004 [A:196].

**What is deliberately left classical.** One piece, not load-bearing: TLS, kept as hygiene (D-010). The ES256 signature on compat tokens, which [A:46] also listed, ends with compatibility mode (HAG-68, ADR-0076; HAG-67 Q1).

**Where the docs did not answer this attacker.** Findings F-01 (how absolute the ban is), F-05 (the strict-mode session to the app's backend), F-06 (app stores and package registries), F-07 (web code delivery), F-14 (links to the KMS and between services), F-16 (account keys sent through the KEM during pairing), F-19 (unlimited memory against the kit passphrase), F-20 (classical or quantum security levels), F-24 (private reads rest on lattices alone) and F-27 (the build pipeline, dependencies and the release key). The owner has answered all ten (section 9, "Owner answers"). Several answers hand the work to E0.9, E11.1 or the consultants (now the D-048 review, HAG-82), so the defence is still to be designed. Still open against this attacker: how a strict-mode client learns its backend's key (E0.6-35) and whether strict-mode traffic may rest on the key exchange alone (E0.6-36); the owner asked for research first on both.

## 3. Assets

| ID | Asset | Where it lives | What its loss means | Source |
|---|---|---|---|---|
| AS-1 | Identity key `k_id` | Device (sealed); recovery kit | Every per-app pseudonym of that user. It never rotates | [A:81], [A:86] |
| AS-2 | Data root key `k_data` | Device (sealed); recovery kit | Every record key and record address of that user | [A:82], [A:86] |
| AS-3 | Device secret `s_d` and leaf randomness `r` | Device (sealed) | The ability to prove membership as that device | [A:83], [A:92], [A:97] |
| AS-4 | Sealing key | Device hardware | Unseals AS-1 to AS-3 | [A:84], D-011 |
| AS-5 | Printed recovery kit | Paper, with the user | AS-1 and AS-2. The passphrase is optional | [A:86], D-015 |
| AS-6 | Plaintext records and record keys | The unlocked device only | The user's data | [A:7], [A:126] |
| AS-7 | The link between a sign-in and a member | Nowhere | D-002: who signed in | [A:13] |
| AS-8 | Pseudonym `P` | The app's backend | A stable ID in one app. It must not link across apps. It never rotates (D-042). *(The compat-mode issuer no longer exists.)* | [A:81], [A:104], [A:178] |
| AS-9 | Nullifiers `N` and write-slot nullifiers | The app's backend; the identity service's nullifier store; the vault | `N`: replay protection for sign-ins. Write-slot nullifier: proves a write is within quota. A linkable nullifier links sessions | [A:102], [A:109], [A:116], [A:72], [A:129] |
| AS-10 | Which record is whose, and which was read | Nowhere | D-002: what is read or written, and whose it is | [A:14], [A:132] |
| AS-11 | IP addresses, request times and sizes | The relay only | Identity through network metadata | [A:71], [A:172] |
| AS-12 | Membership tree, its roots, the revocation set | Identity service; the log | Who counts as a member; a unique root singles a user out | [A:72], [A:160], D-019 |
| AS-13 | Transparency log and its SLH-DSA key | Log service; KMS | Split views, substituted keys, a bad policy list or release hash | [A:75], [A:177], D-020 |
| AS-14 | Gateway private key | OHTTP gateway | Request contents: proofs, ciphertext, nullifiers | [A:173] |
| AS-15 | ~~OIDC signing keys (ES256, ML-DSA-87)~~ | — | *Superseded:* Zaru issues no tokens, so these keys do not exist (HAG-67 Q1, ADR-0076) | [A:174], E5.5 |
| AS-16 | Policy list of allowed suites | The log | A downgrade to a weaker suite | [A:48] |
| AS-17 | SDK and app code, release hashes, pinned server keys | The repo, the log, each installed app | Everything on the device | D-010, D-019, E10.5, [A:200] |
| AS-18 | Vault ciphertext | Vault store; PIR tables | Nothing secret. Its integrity and availability are another matter (F-15) | [A:73], [A:175] |
| AS-19 | The anonymity set: how many members share a tree or a shard | A property of the whole system | Anonymity is only as strong as the set is large | OP-4, OP-7 |
| AS-20 | Pairing material: ephemeral hybrid keys, QR contents, the rendezvous mailbox | Two devices, in transit | Account keys on their way to the new device | [A:143], [A:144], [A:145] |
| AS-21 | The pairing QR secret: 256 bits carried only in the QR code and mixed in with SHAKE256 | The QR code, on a screen, for the moment of pairing | With a recording of the key exchange, the account keys. Screen sharing can leak a code shown on a computer | [ADR-0057](adr/0057-pairing-key-exchange-plus-qr-secret.md) |
| AS-22 | The app backend's strict-mode channel key | The app's backend; how clients learn it is open (E0.6-35) | Its thief can pose as the backend to clients: pick challenges (and so link users, F-09), feed a fake session, read channel traffic | [ADR-0048](adr/0048-sdks-provide-the-strict-mode-channel.md), [ADR-0074](adr/0074-strict-mode-backend-key-research-first.md) |

## 4. Trust boundaries

A trust boundary is a place where data passes between parties that do not trust each other.

| ID | Boundary | What crosses | What protects it | Source |
|---|---|---|---|---|
| TB-1 | Device hardware ↔ the app process | Unsealed account keys | Hardware-bound symmetric sealing; release needs a biometric or PIN, enforced cryptographically | D-011, [A:84], E3.1, E8.8 |
| TB-2 | The host app ↔ the Zaru core inside it | Unsealed account keys and plaintext | Answered: by default the host app can read its own users' keys and decrypted data in that app, and nothing in other apps (HAG-63; HAG-77 DS-6, "Correct"; D-003 (4)). Stronger custody is a developer option: security-chip mode in M3, a separate Zaru app after M4 (D-046; HAG-77 DS-3) | F-04 |
| TB-3 | Device ↔ OHTTP relay | Encapsulated requests | HPKE with the hybrid KEM. The relay sees IP, time and size, never content | [A:44], [A:61], [A:71], [A:172] |
| TB-4 | Relay ↔ gateway | Requests without their source address | The relay is a separate organization by M4. Until then it is self-run and labelled "not independent" | D-014, [A:71], E14.2, E14.4 |
| TB-5 | Gateway ↔ identity, vault, PIR and log services | Proofs, ciphertext, nullifiers | Each component holds its own keys; breaking one decrypts nothing else | [A:15], [A:173] |
| TB-6 | Services ↔ KMS and the cloud provider | Signing requests | Keys stay in KMS. A whole-cloud compromise yields ciphertext only. Whether the link itself is covered by D-010 is not stated (F-14) | D-020, [A:11], E5.5 |
| TB-7 | Zaru ↔ log witnesses | Log heads to co-sign | From M4, at least two independent witnesses | [A:165], E4.3, H10 |
| TB-8 | Device ↔ the app's own backend (strict mode) | Challenge, proof, then the app's session | The proof is verified against a log-consistent root, and `N` stops replay. By owner answer the SDKs provide the channel and E0.9 ties the proof to a key exchange with the backend ([ADR-0048](adr/0048-sdks-provide-the-strict-mode-channel.md)). Open: how the client learns the backend's key (E0.6-35) and whether the traffic may rest on the key exchange alone (E0.6-36); research first on both | [A:107], [A:109], [A:110], F-05 |
| TB-9 | The app's backend ↔ Zaru | Log roots; for listed apps, the backend's keys go into the log (Zaru records only, D-040). *(Tokens and keys for compat mode are superseded.)* | Roots are checked for log consistency. How the backend fetches them is not stated (F-02, F-14, F-29) | [A:67], [A:109], E5.3 |
| TB-10 | Existing device ↔ new device (pairing) | `k_id` and `k_data` | A commitment in the QR code, a short authentication string, the hybrid KEM channel, a rendezvous mailbox over OHTTP. By owner answer, also a 256-bit secret carried only in the QR code, so both must fall (AS-21, [ADR-0057](adr/0057-pairing-key-exchange-plus-qr-secret.md)); a deceptive QR code is in scope ([ADR-0064](adr/0064-deceptive-pairing-qr-in-scope.md)) | [A:143], [A:144], [A:145], [A:148] |
| TB-11 | The user ↔ the printed kit | `k_id` and `k_data` on paper | Physical custody; an optional Argon2id passphrase | [A:86], D-015 |
| TB-12 | Build and release ↔ the installed client | SDK, app and web code | Release hashes in the log; reproducible builds; signed web bundles at M4. Delivery by app stores, registries and operating systems is a non-goal with a required check, by owner answer (F-06); E10.5 owns the check ([ADR-0070](adr/0070-e10-5-owns-the-sdk-build-check.md)). The web: F-07. The build pipeline, dependencies and the release key are in scope by owner answer; E0.2 and E10.5 state their defences (F-27) | D-019, E10.5, E12.11, [A:200] |
| TB-13 | Tenant ↔ tenant | Nothing | One global membership tree; a different pseudonym per app | [A:92], [A:81] |

## 5. Actors

Each table lists what the actor can try, the defence the docs state, and what is still open. "None stated" means no doc names a defence; the finding is in section 9.

### 5.1 The server: a malicious Zaru operator, an insider, or whoever breaches the cloud

**Capability:** full read and write on servers, databases, logs and backups [A:26]. A split-view server shows one user a unique Merkle root or key [A:28].
**Must not get:** plaintext, keys, who signed in, who reads or writes what [A:26]; deanonymization or key substitution [A:28].

| ID | Attack | Stated defence | Source | Still open |
|---|---|---|---|---|
| S-1 | Read stored data | Records are encrypted on the device. No service, operator or admin holds a key that decrypts them | [A:11], [A:126], D-009 | OP-3, once a key has been stolen |
| S-2 | Tell which member signed in | The proof reveals only `R`, `P`, `N`, `app_id` and the challenge. One global tree. In strict mode Zaru is not contacted | [A:92], [A:104], [A:112] | *(Compat leak superseded: the mode is dropped.)* OP-1, OP-2, OP-7. F-02, F-08, F-09, F-10 |
| S-3 | Show one user a unique root or key | Append-only log with SLH-DSA-signed heads; clients keep the last head, require consistency proofs and refuse unlinked roots; two endpoints until M4, witnesses from M4 | [A:160], [A:161], [A:162], [A:163], [A:165] | No witnesses before M4 (plan, Key risks). F-10, F-17. After M4: F-28 |
| S-4 | Learn which record was read | PIR: the server learns only that some record in a shard was read | [A:132], D-013 | The shard is visible: OP-4. F-17 |
| S-5 | Link a write to a user or to another write | Random client-derived addresses; padding to size buckets; an anonymous rate-limit proof with a per-epoch slot nullifier | [A:127], [A:128], [A:129] | OP-5. Write volume per epoch is visible [A:175]. F-03 |
| S-6 | Learn IP addresses | The OHTTP relay | [A:71], D-014 | The relay is self-run until M4 (section 7) |
| S-7 | Substitute a server key or force a weaker suite | Server keys pinned in the SDK and published in the log; every ciphertext, proof and token carries a suite ID checked against the signed policy list | D-010, [A:48], [A:160] | How a pinned log key is replaced: F-17 |
| S-8 | ~~Mint compat tokens after breaching the identity service~~ | *Superseded:* the identity service issues no tokens (HAG-67 Q1) | [A:174], [A:201] | — |
| S-9 | Mine logs, metrics and backups for identities | Never log identifiers, pseudonyms, nullifiers, IPs or per-user timing; a lint enforces the log schema; observability carries no identifiers | [C: Non-negotiables], E0.4, E15.3 | Backups include the nullifier store (E15.4) |
| S-10 | Correlate the timing and size of enrollments, path fetches, sign-ins and writes | Fixed request and response sizes, batching, timing jitter, a cover-traffic policy | E14.3, [A:198] | Residual risk: it cannot be removed against a global observer [A:198] |
| S-11 | ~~Choose or repeat the sign-in challenge (compat mode)~~ | *Superseded with compat mode.* In strict mode the backend picks the challenge; that case stays under F-09 and AS-22 | [A:115], [A:102] | F-09 |
| S-12 | Publish many roots so that each proof's `R` narrows down the member | None stated. The log proves a root was published, not that it is the only one on offer | [A:104], [A:163] | F-10 |
| S-13 | Withhold, roll back or replay a user's records; refuse an enrollment | For the MVP a non-goal by owner answer ([ADR-0056](adr/0056-integrity-rollback-availability-non-goal-for-mvp.md)), narrowed to availability only (HAG-70; D-037): the server may delay or hide records but must never make new data readable by someone else. In M3: a freshness window W (15 minutes default, 24 hours ceiling), anonymous key-change marks in the log, an alarm, device-side rollback checks | [A:136] | F-15. Withholding can also hurt secrecy: a withheld `k_data` rotation record (E3.2) or revocation state keeps honest devices writing under keys a thief holds. Answered (E0.6-37): the non-goal does not cover that. Residual risks stated in `architecture.md` (Vault): uploads within W of a key change; a split view before M4; a thief holding every account key (detection and re-pairing only) |
| S-14 | Use the KMS-held log key to sign a forged head | Consistency checks and witnesses detect split views | [A:177], D-020 | No witnesses before M4. F-14 |
| S-15 | Break one component and use it against another | Each component holds its own keys | [A:15] | — |
| S-16 | Show one strict-mode backend its own view of the log | The backend verifies against a log-consistent root | [A:109], E5.3 | A backend is not anonymous. No doc says its fetches are hidden, or that the server SDK runs the client's log checks: F-29 |
| S-17 | After M4, sign a split view together with the witnesses | At least two independent witnesses co-sign heads | [A:165], D-019, H10 | The defence rests on the witnesses being independent (an inference; no doc says so). Nothing is stated for witnesses that collude: F-28 |
| S-18 | Link a user's devices if they re-enroll together after a revocation (that they must is an inference: F-23) | None stated | [A:83] | F-23 |

What each component holds, learns and yields when breached is the table at [A:169] to [A:178].

### 5.2 The relay

**Capability:** holds nothing; learns client IP addresses, request times and sizes [A:172].
**Must not get:** content, which user, which app [A:172]. If fully breached it yields traffic metadata only.

| ID | Attack | Stated defence | Source | Still open |
|---|---|---|---|---|
| R-1 | Read request content | HPKE with the hybrid KEM; gateway keys pinned and checked against the log | [A:44], E14.1 | Gateway key lifetime: F-17 |
| R-2 | Combine with Zaru to join an IP address to a request | The relay is run by an independent organization by M4 | D-014, H9, E14.4 | Until M4 the relay is self-run: "a relay Zaru runs itself gives no non-collusion guarantee" (D-014). After M4 the defence is organizational, not cryptographic |
| R-3 | Guess the kind of request from its size and timing | Fixed sizes, batching, jitter, cover traffic | E14.3 | E14.3 is an M3 gate. Sizes differ widely before it: ~7 KB HQC-5 keys and ~14 KB ciphertexts (D-007 as changed on HAG-18), 0.2–1 MB proofs [A:51], [A:53]. Residual risk [A:198] |
| R-4 | Replay a request | Sign-ins: the verifier stores or checks `N` [A:109], [A:116]. Writes: none stated; the slot nullifier is described as a quota proof, not as replay protection [A:129] | [A:109], [A:116], [A:129] | Replayed writes: F-15 |
| R-5 | Drop or delay requests | None stated | — | F-15 |
| R-6 | Learn that a person uses Zaru | None. A stated non-goal | [A:19] | — |

### 5.3 The app backend

**Capability:** holds its own users' pseudonyms and learns its own users' sign-ins [A:178]. In strict mode it issues the challenge, verifies the proof and runs the session [A:107], [A:109], [A:110].
**Must not get:** its users' activity in other apps [A:178]. D-003(2) accepts that the app knows its own user.

| ID | Attack | Stated defence | Source | Still open |
|---|---|---|---|---|
| B-1 | Work with another app's backend to link one user across both | `P = SHAKE256("sub" ‖ k_id ‖ app_id)` differs per app | [A:81] | F-09 (the same challenge gives the same `N`), F-10 (the same `R`) |
| B-2 | Replay a user's proof to another backend, or twice | The proof's public values include `app_id` and the challenge; the backend stores `N` | [A:104], [A:109] | Tested by E13.5 |
| B-3 | Learn the person behind `P` | None. Accepted by D-003(2) | D-003 | — |
| B-4 | Be fooled by a forged proof | The verifier library, proven soundness of at least 128 bits, a log-consistent root | E2.5, D-006, E5.3 | Tested by E13.3 |
| B-5 | ~~Be fooled by a forged compat token~~ | *Superseded:* no compat tokens exist (HAG-67 Q1, ADR-0076) | [A:19], [A:201], D-012 | — |
| B-6 | Work with Zaru to learn more about a strict-mode sign-in | In strict mode the identity service learns nothing | [A:174] | F-02 |
| B-7 | Read the account keys through the app's own client code | Open. The sandbox in "Keys never leave that app sandbox" ([ADR-0047](adr/0047-one-account-per-app-on-each-device.md)) is the host app's own, so it is no defence here. The owner asked for research first (E0.6-34, [ADR-0073](adr/0073-host-app-trust-research-first.md)); this document makes no claim either way | — | F-04, E0.6-34 |
| B-8 | Be breached | Yields that app's data, as today | [A:178] | — |
| B-9 | As a hostile app or web page, ask a user's device for a proof under another app's `app_id` and challenge | None stated | [A:101], [A:104], [PR:45], [PR:55] | F-22. How much it yields depends on F-04 |

### 5.4 The network

**Capability:** an active man-in-the-middle, including forged TLS certificates [A:27]; as the D-004 attacker, it also records all traffic [A:25].
**Must not get:** sessions, credentials, a downgrade [A:27].

| ID | Attack | Stated defence | Source | Still open |
|---|---|---|---|---|
| N-1 | Forge a TLS certificate and sit between a client and Zaru | Every request is encrypted and authenticated at the app layer with Zaru keys; server keys are pinned in the SDK and published in the log | D-010, [A:27], E14.1 | — |
| N-2 | Force a weak suite | Suite IDs and the SLH-DSA-signed policy list | [A:48], E1.5 | — |
| N-3 | Record now, decrypt later | The hybrid KEM for channels; symmetric keys only for a user's own data; pairing adds a QR-carried secret ([ADR-0057](adr/0057-pairing-key-exchange-plus-qr-secret.md)) | D-007, D-009 | Lattice and code cryptanalysis is a residual risk [A:196]. F-16, F-20, F-24. The strict-mode channel rests on the key exchange alone; research first (E0.6-36) |
| N-4 | Watch who talks to the relay, and match traffic by time and size | OHTTP, padding, batching, jitter | [A:198], E14.3 | Residual risk [A:198]. Hiding that Zaru is in use is a non-goal [A:19] |
| N-5 | Sit between the app and its own backend in strict mode | By owner answer the SDKs provide the channel and the proof is tied to a key exchange with the backend; E0.9 designs it ([ADR-0048](adr/0048-sdks-provide-the-strict-mode-channel.md)) | [A:110] | F-05. It holds only if the client has the backend's real key: E0.6-35, research first. Traffic on the key exchange alone: E0.6-36 |
| N-6 | Sit between a service and the KMS, between services, or between a backend and the log | None stated | — | F-14 |
| N-7 | Tamper with code on its way to a device or a developer | Release hashes in the log; reproducible builds; signed web bundles at M4 | D-019, E10.5, E12.11 | Web is a residual risk [A:200]. F-06, F-07, F-27 |
| N-8 | Sit in the middle of a pairing | The QR commitment, the short authentication string, the hybrid channel, and the QR-carried secret (AS-21) | [A:143], [A:145], [ADR-0057](adr/0057-pairing-key-exchange-plus-qr-secret.md) | Tested by E13.5. No path may skip the QR secret (ADR-0057) |

### 5.5 The stolen device

**Capability:** holds a locked device [A:29].
**Must not get:** device secrets [A:29].

| ID | Attack | Stated defence | Source | Still open |
|---|---|---|---|---|
| T-1 | Read the sealed keys from storage | Sealing under hardware-bound symmetric keys, never under a P-256 key alone | D-011, [A:84], E3.1 | — |
| T-2 | Skip the unlock prompt by patching the app | The gate is cryptographic: the hardware releases the key only after user authentication. Never a `local_auth` yes/no | D-011, E8.8, [C: Non-negotiables] | — |
| T-3 | Guess the PIN, or wait for the device to be left open | App PIN, idle lock, a timed hold on risky actions | E3.4, [A:29] | — |
| T-4 | Use a device that is already unlocked | None. A stated non-goal | [A:19], [A:197] | — |
| T-5 | Keep access after the owner notices | The owner restores from the kit, derives every earlier device secret and publishes their revocation tags; `s_d` rotates when any device is revoked; `k_data` rotates after a compromise | [A:152], [A:153], [A:154], [A:83], [A:82] | OP-1, OP-3. Revoking from a surviving device is not described: F-17. The remaining devices may have to re-enroll together (an inference): F-23 |
| T-6 | Use keys already extracted from the device. `k_id` never rotates, so the thief keeps it [A:81] | None stated | [A:81], [A:188] | OP-3 defines what a thief holding `k_id` can still do. OP-2 must stop that thief enrolling new leaves. Locking the owner out: F-21 |
| T-7 | Steal the printed kit instead | An optional Argon2id passphrase | [A:86] | Without the passphrase the kit is the account. OP-2, OP-3. What the passphrase is worth against unlimited memory: F-19. Revoking the owner's devices with the kit: F-21 |
| T-8 | Attack a web client's sealing | WebAuthn PRF wrapping key; no web release before signed bundles, and web development builds carry the lower-assurance statement | [A:84], D-032 | F-07 |

### 5.6 The malicious client

**Capability:** unlimited anonymous requests [A:30]; any client may also try to forge a proof, pass as someone else or read what is not theirs.
**Must not get:** unbounded writes or sign-ins [A:30]; data it has no keys for (D-002).

| ID | Attack | Stated defence | Source | Still open |
|---|---|---|---|---|
| C-1 | Forge a proof without being a member | STARK with at least 128 bits of proven soundness | D-006 | Tested by E13.3 |
| C-2 | Sign in under another user's pseudonym | `P` needs that user's `k_id` | [A:81] | F-08. OP-2 and OP-3 once `k_id` is stolen |
| C-3 | Replay another client's proof | The nullifier and the challenge | [A:102], [A:109] | F-05 |
| C-4 | Read another user's records | Anyone may fetch any ciphertext; nobody without the keys can decrypt it | [A:132], D-009 | — |
| C-5 | Send unbounded sign-ins or writes | Rate-limit nullifiers inside STARKs; anonymous rate limits at the gateway | [A:30], E2.4, E15.6 | OP-5. F-11 |
| C-6 | Send unbounded reads | Edge DoS protection that needs no identity. Reads need no authorization | E15.6, [A:132] | F-13 |
| C-7 | Enroll an unlimited number of leaves | None stated. OP-2 covers enrollment for an existing account only | [A:92], [A:187] | F-11 |
| C-8 | Come back after a ban | `P` is stable per app because `k_id` never rotates | [A:81], D-003 | F-08, F-11, F-12. With one account per app ([ADR-0047](adr/0047-one-account-per-app-on-each-device.md)), bans in the app only ([ADR-0051](adr/0051-bans-belong-to-the-app-only.md)) and no limit on new accounts until E0.9 meets the [ADR-0050](adr/0050-one-account-per-device-goal-for-e0-9.md) goal, a banned user can reinstall the app and get a new `k_id`. The ban can be evaded until then |
| C-9 | Overwrite or delete another user's record | The store is append-only; addresses derive from a secret collection key; a delete needs that record's preimage | [A:73], [A:128], [A:130] | OP-5 |
| C-10 | Revoke another user's device | None stated. A candidate direction under OP-1 is a revocation tag `SHAKE256("rev" ‖ s_d)`, which needs that device's secret [A:186]. It would not stop whoever holds the account keys, because `s_d` is derived from them [A:83], [A:153] | [A:186], [A:83], [A:153] | OP-1, OP-3. Revocation by whoever holds the account keys: F-21. Who may publish a tag: F-17 |
| C-11 | Trick a user into pairing the attacker's device | The commitment and the authentication string stop a man-in-the-middle | [A:143], [A:145] | They do not stop a QR code the user is tricked into scanning: F-25, in scope by owner answer ([ADR-0064](adr/0064-deceptive-pairing-qr-in-scope.md)) |
| C-12 | Send stub requests to production | Stubs are excluded by a build flag and refused by production servers | E0.7, [C: Non-negotiables] | — |
| C-13 | As the host app, read the account keys the SDK unseals | Open, as B-7: the app sandbox is the host app's own. Research first (E0.6-34, [ADR-0073](adr/0073-host-app-trust-research-first.md)); no claim either way | — | F-04, E0.6-34 |

### 5.7 The build and release chain

**In scope** by owner answer ([ADR-0065](adr/0065-build-pipeline-dependencies-release-key-in-scope.md)). This section covers whoever controls the CI pipeline, a third-party dependency, or the key that signs releases.
**Capability and what it must not get:** for E0.2 and E10.5 to state, as the chosen option says: "who reproduces a build, how dependencies are controlled and which key signs releases". This document does not state them ahead of those tasks.

| ID | Attack | Stated defence | Source | Still open |
|---|---|---|---|---|
| X-1 | Alter a build in CI so that what ships differs from the source | Signed artifacts, an SBOM and a reproducibility check in CI; reproducible builds; release hashes in the log | E0.2, E10.5, D-019 | No doc says who must reproduce a build before its hash enters the log: F-27 |
| X-2 | Ship hostile code through a third-party dependency | The crypto libraries are pinned, with versions, licences and constant-time evidence; primitives are wrapped, never hand-rolled; an SBOM | E1.1, [C: Non-negotiables], E0.2 | Nothing is stated for dependencies other than the pinned crypto libraries, or for their updates: F-27 |
| X-3 | Steal or misuse the key that signs releases | SLH-DSA for releases; signing keys in each cloud's KMS; a key ceremony | D-008, D-020, H13 | Which key signs a release, who may use it and how it is replaced are not stated: F-27. Replacing the log key: F-17 |
| X-4 | Tamper with code between the release and the device | See N-7 | D-019, E10.5, E12.11 | F-06 (answered: a non-goal with a required check), F-07 |

## 6. Guarantees and limits: what upholds each, and what still threatens it

D-002 has five clauses (G1 to G5). D-003 has three limits (L1 to L3). For each: the mechanisms in `architecture.md`, the open problems that still threaten it, how it is checked, and the findings that bear on it.

### 6.1 How D-002 maps to the five properties in the architecture

| D-002 clause | Architecture property | Red-team suite |
|---|---|---|
| G1. The server must not learn who signed in | 3. Anonymous sign-in [A:13] | E13.4, E13.3 |
| G2. The server must not learn what they read | 4. Private access [A:14] | E13.4 |
| G3. The server must not learn what they write | 1. No server-side plaintext [A:11] | E13.2 |
| G4. The server must not learn whose data it is | 4. Private access [A:14] | E13.4 |
| G5. Clients and outsiders can never read data they have no keys for | 1. No server-side plaintext [A:11]; 5. Layer isolation [A:15] | E13.2, E13.5 |
| All five, against the D-004 attacker | 2. No number-theory dependence [A:12] | E13.2 |

### 6.2 G1 — The server must not learn who signed in

**Upheld by:**

- The proof shows membership without showing the member. It reveals only `R`, `P`, `N`, `app_id` and the challenge [A:97] to [A:104].
- One tree spans every tenant, so each user hides among all users [A:92]. The server stores only the leaf `C` [A:93].
- `P` differs per app [A:81]. `N` differs per challenge [A:102].
- In strict mode the app's backend verifies the proof and Zaru is not contacted, beyond the client's PIR fetch of a fresh Merkle path [A:107] to [A:112].
- The Merkle path is fetched by PIR, or by downloading whole tree levels, so the fetch does not reveal the leaf [A:121].
- Enrollment and every other client call go through OHTTP, which hides the IP address [A:92], [A:71].
- The transparency log stops a server singling a user out with a unique root [A:160] to [A:165].

**Still threatened by:**

| Open problem | How it threatens G1 |
|---|---|
| OP-1 | Revoking a device may link that device to its account [A:186]. The remaining devices may then have to re-enroll together (an inference: F-23) |
| OP-2 | Whatever authorizes a new device's enrollment may link the new leaf to the account [A:187]. E13.4 lists "enrollment leaks" |
| OP-3 | A thief who extracted `k_id` can compute that user's pseudonym in any app [A:81], [A:188] |
| OP-4 | The Merkle-path tables are served by the same sharded PIR service as the vault (E11.2), so a shard may narrow the set for a sign-in too (F-17) |
| OP-6 | If the proof cannot be made on phones and in browsers within the D-026 budget, the mechanism itself is at risk. Recursion or splitting are candidate directions [A:191] |
| OP-7 | Early on the set of members is small [A:192] |

**Checked by:** anonymity attacks (E13.4), soundness attacks (E13.3), and the formal model's unlinkability proofs for enrollment and both sign-in modes (E10.1).

**Findings:** F-02, F-04, F-08, F-09, F-10, F-22, F-23, F-28, F-29. Before M4, see section 7.

### 6.3 G2 — The server must not learn what they read

**Upheld by:**

- Clients compute their own addresses and fetch them by PIR. The server learns only that some record in a shard was read [A:132], D-013.
- Queries run on the client: fetch, decrypt, filter. There is no encrypted or blind index to leak an access pattern [A:134], D-018.
- A read carries no credential, because reads need no authorization [A:132].
- OHTTP hides where a read came from [A:71].

**Still threatened by:**

| Open problem | How it threatens G2 |
|---|---|
| OP-4 | Sharding the store shrinks the anonymity set to one shard. Candidate directions: uniform random shard assignment, a minimum shard size, a cost model per query [A:189] |

**Residual risk:** traffic analysis by size and timing [A:198]. ORAM is post-MVP (D-013, E11.3).

**Checked by:** the PIR spike (E11.1) and anonymity attacks on size and timing through OHTTP (E13.4).

**Findings:** F-03, F-13, F-17, F-24.

### 6.4 G3 — The server must not learn what they write

**Upheld by:**

- Records are encrypted on the device with per-record keys derived from `k_data`, by symmetric crypto only [A:126], D-009.
- Records are padded to one of four size buckets: 4 KB, 64 KB, 1 MB, 16 MB [A:127].
- Ordering data (Lamport clocks) sits inside the ciphertext [A:136].
- The vault holds padded ciphertext only, and yields encrypted blobs only if breached [A:175].

**Still threatened by:**

| Open problem | How it threatens G3 |
|---|---|
| OP-3 | After a device compromise, what the thief can still read and what rotating `k_data` costs is not yet defined [A:188] |
| OP-5 | Quotas and deletion must not reveal more than the size bucket and the write volume already visible [A:190], [A:175] |

**Stated leaks:** the size bucket [A:127] and the write volume per epoch [A:175].

**Checked by:** primitive attacks, including misuse cases (E13.2); external audit (E10.2).

**Findings:** F-03, F-16.

### 6.5 G4 — The server must not learn whose data it is

**Upheld by:**

- A record's address is `SHAKE256("addr" ‖ k_coll ‖ seq)`, which looks random to anyone without the collection key [A:128].
- Each write carries a STARK rate-limit proof: a membership proof plus a per-epoch slot nullifier. It proves "a valid user, within quota" without saying which one [A:129].
- A delete reveals a per-record preimage that links only that record [A:130].
- Reads are by PIR [A:132]. Every call goes through OHTTP [A:71].
- Sharing, when it comes after the MVP, goes through PIR-read mailboxes so the social graph is not visible [A:138].

**Still threatened by:**

| Open problem | How it threatens G4 |
|---|---|
| OP-1 | Recovery publishes revocation tags and then enrolls; done together, they may link a user's devices (F-17). So may the joint re-enrollment after any revocation (F-23) |
| OP-4 | A read reveals its shard [A:189] |
| OP-5 | Anonymous quotas and deletion without linking a user's records [A:190] |
| OP-7 | A writer hides only among the members there are [A:192] |

**Residual risk:** several writes sent together can be linked by timing [A:198]; E14.3 reduces it.

**Checked by:** anonymity attacks (E13.4).

**Findings:** F-03, F-12, F-17, F-23.

### 6.6 G5 — Clients and outsiders can never read data they have no keys for

**Upheld by:**

- Plaintext and long-term secrets exist only on a user's unlocked device [A:7]. No Zaru service holds a key that decrypts user data [A:11].
- Records are sealed with AES-256-GCM-SIV under keys derived from `k_data` [A:126], D-009. That is why reads need no authorization [A:132].
- At rest, the account keys are sealed under a hardware-bound symmetric key [A:84], D-011.
- The docs describe two ways the account keys leave a device: on the printed kit [A:86], and to a second device over the hybrid channel after the QR commitment and the authentication string are checked [A:145]. By owner answer pairing also mixes in a 256-bit secret carried only in the QR code, so a recording of the key exchange alone is not enough ([ADR-0057](adr/0057-pairing-key-exchange-plus-qr-secret.md)). No server ever handles them [A:148].
- Each component holds its own keys, so breaking one decrypts nothing else [A:15].

**Still threatened by:**

| Open problem | How it threatens G5 |
|---|---|
| OP-2 | A thief holding `k_id` must not be able to enroll new leaves [A:187] |
| OP-3 | What a thief who extracted the keys can still read, and whether rotating `k_data` shuts them out [A:188] |

**Non-goal:** a device compromised while unlocked [A:19]. **Residual risks:** endpoint compromise [A:197], side channels [A:199], web clients [A:200].

**Checked by:** primitive attacks (E13.2), protocol attacks on pairing, the kit and stolen devices (E13.5), the formal model's secrecy proofs (E10.1), external audit (E10.2).

**Findings:** F-04, F-06, F-07, F-16, F-19, F-21, F-25, F-27.

### 6.7 L1 — In compatibility mode the issuer sees the per-app pseudonym, the app and the time (superseded)

**Superseded.** Compatibility mode is dropped for good (HAG-67 Q1, "Drop compatibility mode for good"), and D-003 removes limit (1). The section is kept as the record of what the earlier docs said. The new limit (4), the host app reading its own users' data by default, is in section 1a and TB-2.

By owner answer no elliptic-curve signature may exist in Zaru ([ADR-0076](adr/0076-no-elliptic-curve-signatures-anywhere.md)), so compatibility mode as D-012 defines it has no basis (agent reading, in the ADR). This section describes the docs as written until D-003 and D-012 are edited.

**What keeps the leak to exactly that:**

- The identity service learns "that some member signed in to app X", with `P` and the time, and cannot learn which member [A:174].
- The challenge is issued through OHTTP, so the issuer does not see an IP address [A:115].
- `P` differs per app, so the issuer cannot link one user across apps by pseudonym [A:81].
- The token is valid for 15 minutes [A:117]. The mode is labelled "classical security only" [A:119], and strict is the default (D-012).

**What could widen it:**

| Threat | Source |
|---|---|
| The issuer picks the challenge, and the nullifier depends on the challenge and the device only | F-09 |
| A small member set makes a pseudonym easier to tie to a person | OP-7 |
| The relay is self-run until M4, so IP address and `P` could be joined | D-014, section 7 |
| A breached identity service mints tokens for apps that trust compat mode | [A:174] |
| The D-004 attacker forges tokens. A stated non-goal | [A:19], [A:201] |

### 6.8 L2 — The app a user signs into knows that user

**What keeps the leak to exactly that:**

- The app's backend holds its own users' pseudonyms and learns their sign-ins. It cannot learn their activity in other apps [A:178].
- `P` is derived per app [A:81].
- In strict mode nothing about the sign-in goes to Zaru [A:112], [A:174].

**What could widen it:**

| Threat | Source |
|---|---|
| The app's own client code may be able to read the account keys | F-04 |
| A hostile app or page may ask for a proof under another app's `app_id` | F-22 |
| Two backends that use the same challenge see the same nullifier for one device | F-09 |
| Two backends can compare the root `R` in each proof | F-10 |
| A thief holding `k_id` can compute the user's pseudonym in every app | OP-3 |

### 6.9 L3 — Abuse can only be rate-limited anonymously or banned per pseudonym, never blocked by identity

**What the docs provide:**

- Rate-limit nullifiers inside STARKs: per-epoch write slots for anonymous vault writes and abuse limits [A:30], [A:129], E2.4.
- The nullifier store in the identity service [A:72].
- Anonymous rate limits at the gateway and edge DoS protection that needs no identity (E15.6).
- A stable pseudonym to ban, because `k_id` never rotates [A:81]. With one account per app and no limit on new accounts yet, a banned user can reinstall and get a new `k_id`, so the ban can be evaded until the [ADR-0050](adr/0050-one-account-per-device-goal-for-e0-9.md) goal is met (C-8).

**Still threatened by:**

| Open problem | How it threatens L3 |
|---|---|
| OP-2 | If a thief can enroll new leaves, each leaf brings a fresh quota [A:187] |
| OP-5 | Anonymous storage quotas and deletion are not yet designed [A:190] |
| OP-6 | Every rate-limited write carries a STARK proof, so proving cost bears on writes as well as sign-ins [A:129], [A:191] |

**Findings:** F-08, F-11, F-12, F-13. Together they mean the docs do not yet show that abuse is bounded.

### 6.10 Each open problem, and what it puts at risk

| Open problem | Threatens |
|---|---|
| OP-1 Revoking a device without linking it to the account | G1, G4 |
| OP-2 Authorizing a new device's enrollment | G1, G5, L3 |
| OP-3 What a thief who extracted `k_id` can still do; the cost of rotating `k_data` | G1, G3, G5, L2 |
| OP-4 PIR cost against anonymity set | G1, G2, G4 |
| OP-5 Anonymous quotas and deletion | G3, G4, L3 |
| OP-6 Proving time and memory on phones and in browsers | G1, L3 |
| OP-7 Small anonymity set early on | G1, G4, L1 |

All seven are resolved by ADRs under E0.9, given the D-048 review and checked by the formal model, before the code that depends on them is written [A:182].

## 7. What is not yet in place before each milestone

Some defences arrive late by decision. Until they do, the guarantee they uphold is weaker, and the docs say so.

| Until | Missing | Effect | Source |
|---|---|---|---|
| M1 | Real crypto. M0 runs on stubs | No guarantee holds in a stub build. Stubs never reach production | E0.7, E0.8, [C: Non-negotiables] |
| M3 | Uniform traffic (E14.3) | Request sizes and timing can tell request kinds apart | E14.3, [A:198] |
| M3 | Formal model, red-team suites and external audits complete | The proofs and audits that back the guarantees are not finished | E10.1, E10.2, E13.2 to E13.5 |
| M4 | An independent relay | Zaru runs both relay and gateway, on separate cloud accounts. Hiding IP addresses from a malicious operator rests on that operator not joining the two. Labelled "not independent" | D-014, E14.2, H9 |
| M4 | Log witnesses | A split view is caught only by the two-endpoint cross-check. The plan lists this as a key risk | D-019, [A:165], E4.3, H10 |
| M4 | Signed web bundles | Web code is served by a server. No web release before signed bundles; development builds carry the lower-assurance statement | [A:200], E12.11, D-016, D-032 |
| M4 | A second cloud | One cloud's loss stops the service | D-021, E15.5 |
| M4 | Witnesses for the release log | The operator holds both the release key (in its own KMS) and the log. The required check of [ADR-0043](adr/0043-client-code-delivery-non-goal.md) then verifies against a log only the operator controls, so a malicious operator can sign and log a hostile release that passes it | D-019, D-020, [A:165], E10.5, H10 |

So between the hosted beta (M2) and public launch (M4), a malicious operator who uses both its own relay and its own log faces only the two-endpoint cross-check and the "not independent" label. The same holds for releases: until witnesses exist, the build check rests on the operator's own log. Both are stated and accepted in D-014 and D-019.

After M4 the independent relay and the witnesses are defences that rest on those parties staying independent, not on cryptography (an inference; the docs do not put it this way). What holds if either colludes with Zaru is R-2 for the relay and F-28 for the witnesses.

## 8. Non-goals and residual risks, as the docs state them

**Non-goals** [A:19]:

- protecting a device that is compromised while unlocked;
- hiding that Zaru is being used from a network observer;
- ~~protecting compatibility-mode tokens against the D-004 attacker~~ (superseded: no such tokens exist, HAG-67 Q1).

**Added by owner answer on 2026-12-09** ([ADR-0043](adr/0043-client-code-delivery-non-goal.md)); `architecture.md` now carries it:

- the integrity of client code as delivered by app stores, package registries and operating systems. A required check goes with it: the developer's build verifies SDK artifacts against the release log.

- for the MVP, the integrity, rollback and availability of records against a malicious server or relay ([ADR-0056](adr/0056-integrity-rollback-availability-non-goal-for-mvp.md)). E0.9 says whether rollback detection is cheap enough to add. Whether this non-goal also covers the secrecy effects of withholding (a withheld `k_data` rotation or revocation state, S-13) is not settled (owner-queue entry E0.6-37); until it is, the non-goal is not cited for them.

The third non-goal above (compat tokens) has no subject now that compatibility mode is dropped ([ADR-0076](adr/0076-no-elliptic-curve-signatures-anywhere.md), HAG-67 Q1); `architecture.md` no longer lists it. The MVP availability non-goal is narrowed to availability only (D-037): a withholding server must never make new data readable by someone else.

**Stated by owner answer on 2026-12-09** ([ADR-0044](adr/0044-web-lower-assurance-stated.md)): on the web, until E12.11, D-002 holds only if the code server and TLS are honest.

**Residual risks** [A:196] to [A:201]:

| Risk | What the docs say about it |
|---|---|
| Lattice and code cryptanalysis | A hybrid of two families, SLH-DSA for roots, and rotating suites through the signed policy list |
| Endpoint compromise | Malware on an unlocked device sees what the user sees |
| Traffic analysis | OHTTP, padding, batching and timing jitter reduce it but can't remove it against a global observer |
| Side channels | Constant-time implementations only, verified by red-team timing tests |
| Web clients | Code is served by a server; no web release before signed bundles (E12.11, M4); web builds before then carry the lower-assurance statement (ADR-0068, ADR-0078) |
| ~~Compatibility mode~~ | *Superseded:* dropped for good (HAG-67 Q1, ADR-0076) |
| Host app (added by docs sync) | With default custody the app that embeds the SDK can read its own users' data in that app (D-003 (4)) |
| Recorded channel traffic (added) | Strict-mode traffic that is not vault data falls if both key-exchange families break, unless the app uses an out-of-band secret (D-041) |
| Freshness window (added) | A device may upload under a key changed less than W ago; before M4 a server that singles out one device can hide a key-change mark from it (D-037) |
| Log time as a clock (added) | A compromised Zaru could make valid backend keys look expired: denial of service, not impersonation. E0.9 bounds it |
| Colluding witnesses (added) | After M4, a split view signed by Zaru together with its witnesses is accepted (D-039) |

**By design** (D-015): losing every device and the kit loses the account.

## 9. Findings

Each finding is a gap, a contradiction between docs, or a threat with no stated defence. None is resolved here. Each has an entry in [owner-queue.md](owner-queue.md) with options, their pros and cons, and a recommendation.

Findings F-19 to F-29 were added on 2026-12-09 after independent review. The owner has answered thirty-seven queue entries, twenty-eight of them findings, plus parts (a) and (b) of F-26; see "Owner answers" at the end of this section. Part (c) of F-26 was settled on 2026-12-10 when D-003 was approved on HAG-79; part (d) stays open.

### Contradictions between docs

| ID | Finding | Trace | Queue |
|---|---|---|---|
| F-01 | **How absolute the ban on number theory is.** The architecture bans RSA and elliptic curves "as a sole protection", and D-011 says hardware P-256 keys are "never the only protection". Both read as allowing them as an extra layer. `CLAUDE.md` says "no RSA, no finite-field or elliptic-curve DH/DSA" and names TLS and the compat ES256 token as the only classical pieces allowed. D-007 refuses an X25519 hybrid | [A:46], D-004, D-007, D-011, [C: Non-negotiables] | E0.6-1 |
| F-02 | **What Zaru learns in strict mode.** D-012 says Zaru "isn't contacted and learns nothing", and property 3 says it "doesn't learn that a sign-in happened at all". But the client makes a PIR fetch of a fresh Merkle path at sign-in, and the backend needs log roots to verify against. Zaru therefore sees an anonymous fetch whose timing follows a sign-in. It may also see the backend's requests: no doc says they are hidden by OHTTP, and D-014 covers "client traffic" | D-012, D-014, [A:13], [A:112], [A:109] | E0.6-2 |
| F-03 | **Metering and tenant namespaces.** `product.md` counts monthly active pseudonyms "from nullifier volume", but in strict mode Zaru never sees a nullifier. It also says "ciphertext namespaces are per tenant" and meters storage and private reads per developer. The architecture says the vault learns only write volume per epoch, the PIR service only query load per shard, and that reads need no authorization. A tenant-visible write or read would shrink the anonymity set to one tenant's users | [PR:87], [PR:93], [PR:94], [PR:95], [A:109], [A:132], [A:175], [A:176] | E0.6-3 |

### Boundaries the docs do not draw

| ID | Finding | Trace | Queue |
|---|---|---|---|
| F-04 | **The host app and the scope of an account.** One `k_id` gives a pseudonym per app, and rotating it "changes every app's `sub`", which reads as one account across many apps. The SDK is a package inside each app, so the account keys are unsealed inside that app's process. No doc says whether an account is shared between apps on a device, how, or what the host app's own code may see. If it is shared, any one app could read `k_id` and compute the user's pseudonym in every other app, against [A:178] | [A:81], [A:171], [A:178], plan (Goal) | E0.6-4 |
| F-05 | **The strict-mode session.** After verifying the proof, "the backend runs its own session from there". That channel is the app's own, and the D-004 attacker can forge its TLS certificate. Nothing in the proof's public values ties it to a channel or a key, so a man-in-the-middle could pass the challenge on, take the proof and present it first. The architecture's threat-model table lists sessions among what the network attacker must not get, and `product.md` rates strict mode "Full (D-004)" | [A:104], [A:110], [A:27], D-010, [PR:21] | E0.6-5 |
| F-06 | **App stores, package registries and operating systems.** The architecture says two classical pieces remain and neither is load-bearing. Apps reach users through app stores, and SDKs reach developers through package registries. Those rest on classical signatures and TLS, and they decide what code runs on the device. The log carries release hashes, but no doc says who checks them, and this is not among the non-goals | [A:46], [A:19], D-019, E10.5 | E0.6-6 |
| F-07 | **What "lower assurance" means on the web.** Until signed bundles at M4, web code arrives over TLS, which D-010 says never to trust; whoever controls that delivery controls the keys. Web is an MVP platform (D-016 as it then stood; the approved D-016 releases web only with signed bundles at M4, and D-032 carries the lower-assurance statement). The docs do not say which guarantees are withdrawn on the web. They also name WebAuthn PRF as the web sealing key without saying how it meets D-011 | [A:200], D-016, D-010, [A:84], E12.11 | E0.6-7 |

### Threats with no stated defence

| ID | Finding | Trace | Queue |
|---|---|---|---|
| F-08 | **Nothing in the proof statement ties `k_id` to the enrolled leaf.** The statement has five relations. The leaf uses `s_d` and `r`; the pseudonym uses `k_id`. The architecture says `s_d` is derived from the account keys, "exact derivation per OP-1", but that derivation is not one of the relations. OP-2 speaks of enrollment "for an existing pseudonym", so the docs expect a leaf to belong to an account, yet the statement does not show it. As written, a member with any valid leaf could prove under any `k_id`: a thief holding a victim's `k_id` could use their own leaf to sign in as the victim, and one device could show an app unlimited pseudonyms | [A:97] to [A:102], [A:83], [A:187], E2.2 | E0.6-8 |
| F-09 | **A repeated challenge makes nullifiers linkable.** `N = SHAKE256("nf" ‖ s_d ‖ challenge)`, and the verifier chooses the challenge. The same device and the same challenge give the same `N`. An issuer that repeats a challenge, or two backends that agree on one, can link sessions, and can link one user's pseudonyms across apps because `N` does not include `app_id`. No doc says how a challenge must be formed | [A:102], [A:107], [A:115], [A:178], E13.4 | E0.6-9 |
| F-10 | **Many logged roots still split the anonymity set.** Clients refuse a root that is not in the log, but the proof reveals which root was used. A server can log many roots and hand different ones to different anonymous requests. Every one passes the consistency check, and each proof's `R` then narrows the member down and links the sign-in to a path fetch. No doc limits how often roots are published or which one a client uses | [A:104], [A:121], [A:163] | E0.6-10 |
| F-11 | **Nothing bounds new accounts.** Any device can insert a leaf through OHTTP. OP-2 covers enrollment for an existing account only. Rate-limit nullifiers bound what one member does, not how many members there are, so an attacker who enrolls many leaves gets many quotas. The architecture's threat-model table lists unbounded writes or sign-ins as what the spammer must not get | [A:92], [A:30], [A:187], E5.1, E15.6 | E0.6-11 |
| F-12 | **No mechanism for a ban per pseudonym.** D-003(3) allows it; the architecture describes none. A vault write carries a proof that names no pseudonym, so there is nothing to ban there | D-003, [A:129] | E0.6-12 |
| F-13 | **Reads are unbounded.** Reads need no authorization, PIR is compute-heavy, and the spammer row names only writes and sign-ins | [A:132], [A:30], [PR:95], E15.6 | E0.6-13 |
| F-14 | **How far D-010 reaches inside the cloud.** D-010 says every request is encrypted and authenticated at the app layer, and `CLAUDE.md` says "Never rely on TLS for confidentiality or authentication (D-010)", with no limit of scope. The architecture describes app-layer protection for client traffic only. D-020 puts signing keys in each cloud's KMS, and no doc says how a call to the KMS is authenticated without TLS, so D-010 and D-020 may conflict in practice. Signing requests to the KMS, calls between services and to storage, and a backend's fetch of log roots are not covered. If the KMS call rests on TLS, the D-004 attacker on that path could obtain a signature on a forged log head | D-010, D-020, [C: Non-negotiables], [A:27], [A:109] | E0.6-14 |
| F-15 | **Integrity, rollback and availability.** D-002 and the five properties cover secrecy and anonymity. A server can withhold a user's newest write, serve an older one, refuse an enrollment or drop requests, and a relay can drop or delay them. Sync walks a deterministic address sequence and takes the newest write per record, with the ordering clock inside the ciphertext. No doc gives a client a way to tell a withheld write from one never made (an inference from that silence). No doc says a write cannot be replayed either: the slot nullifier is described as a quota proof. This is neither a guarantee nor a non-goal | D-002, [A:19], [A:129], [A:136], E10.1 | E0.6-15 |
| F-16 | **Account keys cross a KEM during pairing.** D-009 says a user's own data is encrypted "with symmetric keys only, never through a KEM". Pairing sends `k_id` and `k_data` over the hybrid KEM channel. For any account that has paired a device, whoever recorded that exchange and later breaks both KEM families gets `k_data`, and with it every record | D-009, [A:145], [A:25], [A:196] | E0.6-16 |
| F-17 | **Smaller threats that no open problem names.** Ten items listed in the queue entry: path-table sharding, shard sequences during sync, fetching a revocation witness privately, linking at recovery, who may publish a revocation tag, revoking from a surviving device, unstated output lengths and McEliece parameter set, gateway key lifetime, replacing the log key, and who runs the two endpoints. Two former items now stand alone as F-24 and F-25. On output lengths: D-005 gives 512 bits "for long-lived commitments and Merkle trees" and [A:36] gives them "for long-lived values"; neither says which of `P`, `N`, revocation tags and addresses count as long-lived (see also F-26) | See E0.6-17; D-005, [A:36] | E0.6-17 |

### Process

| ID | Finding | Trace | Queue |
|---|---|---|---|
| F-18 | **Who accepts an ADR, and where this document ranks.** `CLAUDE.md` counts "accepted ADRs" among the docs that settle a question, but no doc says who accepts one or how a replaced one is marked. `CLAUDE.md`'s reading order does not include a threat model | [C: Read first], [C: Never assume] | E0.6-18 |

### Added after independent review (2026-12-09)

An independent review of this document found threats and doc conflicts it had missed. Each is traced to its source lines below. None is settled by the docs.

| ID | Finding | Trace | Queue |
|---|---|---|---|
| F-19 | **Unlimited memory against the kit passphrase.** D-004 gives the attacker unlimited memory. The kit's optional passphrase has one hardening: Argon2id. Argon2id is a memory-hard function, so its cost to an attacker is meant to come from the memory each guess needs. That last point is general knowledge; the docs give only the name and the RFC. No doc says what the passphrase is worth against an attacker who holds a kit and has unlimited memory | D-004, D-015, [A:42], [A:86], E7.1 | E0.6-19 |
| F-20 | **Classical or quantum security levels.** D-004 "covers quantum computers". D-009 counts Grover's algorithm: "128-bit margin at 256-bit keys". D-005 gives "256-bit classical collision resistance". D-006 asks for proven soundness "of at least 128 bits" and does not say against which attacker. The pairing QR code holds "a 32-byte commitment". Several output lengths are unstated (F-17). No doc gives one minimum level against the D-004 attacker, or says which figures are quantum | D-004, D-005, D-006, D-009, [A:37], [A:143] | E0.6-20 |
| F-21 | **Revocation by whoever holds the account keys.** Recovery "derives every earlier device secret and publishes their revocation tags", and `s_d` is derived from the account keys. So whoever holds those keys, through a stolen kit or keys extracted from a device, can revoke the owner's devices and lock the owner out. This falls under OP-3, but its notes do not name it, and no doc says whether it is accepted | [A:83], [A:153], [A:186], [A:188], D-015 | E0.6-21 |
| F-22 | **Nothing binds `app_id` to the app that asks.** `app_id` is a public value of the proof, and `P` is computed from it. `product.md` sets a project ID once at `Zaru.init` and passes only a challenge to `proveFor`. No doc says who fixes `app_id`, or how the core checks that the app or web page asking for a proof is that app. A hostile app or page could ask for a proof under another app's `app_id` and challenge. How much that yields depends on F-04 | [A:101], [A:104], [PR:45], [PR:55], [PR:67], E5.6 | E0.6-22 |
| F-23 | **Devices that re-enroll together.** `s_d` rotates "When any device is revoked". The leaf commits to `s_d`, so every remaining device of that account then needs a new leaf (an inference; no doc spells it out). Enrollments made close together may link those devices to each other. F-17 names this for recovery only | [A:83], [A:92], [A:186], E13.4 | E0.6-23 |
| F-24 | **Private reads rest on lattices alone.** PIR is LWE-based. D-007 uses two unrelated families for key exchange "so both must break", and the residual-risk note opens with "A hybrid of two families" as the mitigation for lattice and code cryptanalysis. That hybrid does not cover PIR queries. The malicious operator sees every query, so a later break of LWE could show which records were read (an inference: how a PIR query hides the index is not in the docs). A network recorder would have to break the OHTTP hybrid as well. (Was item 12 of F-17.) | D-007, D-013, [A:26], [A:43], [A:196] | E0.6-24 |
| F-25 | **A deceptive pairing QR code.** The existing device sends `k_id` and `k_data` to the device whose QR code it scanned. The commitment and the short authentication string stop a man-in-the-middle. They do not stop a QR code that the user is tricked into scanning, and that hands the attacker the whole account. (Was item 8 of F-17.) | [A:143], [A:145], E3.3, E13.5 | E0.6-25 |
| F-26 | **Four more places where the docs disagree.** (a) D-013 says writes are "append-only"; the architecture has a delete that "reveals a per-record delete preimage", and no doc says whether a delete removes ciphertext. (b) D-005 gives 512-bit outputs "for long-lived commitments and Merkle trees"; the architecture gives them "for long-lived values", in a row that also covers the hash and the KDF. (c) D-003(3) says abuse can only be "rate-limited anonymously or banned per pseudonym"; the architecture's accepted limits say "limited anonymously, never blocked by identity" and leave out the ban. (d) `CLAUDE.md` lists `CLAUDE.md` and `docs/decisions.md` among the protected paths; the plan's list has neither | (a) D-013, [A:73], [A:130]. (b) D-005, [A:36]. (c) D-003, [A:17]. (d) [C: Merge policy], plan (Agent operating model) | E0.6-26 |
| F-27 | **The build pipeline, dependencies and the release key.** The docs name controls: signed artifacts, an SBOM and a reproducibility check in CI; reproducible builds and a signed release log; pinned crypto libraries; SLH-DSA for releases; a key ceremony. No doc treats the pipeline, a third-party dependency or the release-signing key as an attacker's target. Not stated: who must reproduce a build before its hash enters the log, what covers dependencies other than the pinned crypto libraries, which key signs a release and who may use it. F-06 covers delivery only | D-008, D-019, D-020, E0.2, E1.1, E10.5, H13, [A:75] | E0.6-27 |
| F-28 | **Witnesses that collude.** From M4, "at least two independent witnesses co-sign heads"; until M4, clients cross-check through two endpoints. No doc says what holds if the witnesses collude with Zaru or with each other, or whether the cross-check goes on after M4. Like the independent relay, the defence rests on independence (an inference) | D-019, [A:28], [A:165], E4.3, H10 | E0.6-28 |
| F-29 | **A split view aimed at a strict-mode backend.** The backend verifies "against a log-consistent root". A backend is not anonymous, and no doc says its requests for roots are hidden, so a server can show one backend its own view of the log; one that leaves out a revocation would be an example (an inference). The log checks, keeping the last head, consistency proofs and the cross-check, are stated for clients. E5.3 depends on E4.2, but no doc says the server SDK runs them | [A:28], [A:109], [A:161] to [A:165], E4.2, E5.3, E12.3 | E0.6-29 |

### Owner answers

The owner answered these findings on 2026-12-09. Each answer is recorded word for word in the queue entry and in an ADR; where a card was asked more than once, every answer is there in order. This table quotes the answer that settles each finding. The docs the answers bear on (`CLAUDE.md`, `decisions.md`, `architecture.md`, `product.md`, the plan) have not been changed yet; those edits go through the protected-path process. Until they are made, where an answer and an older doc differ, neither simply wins: a task touching that point stops and asks the owner (`CLAUDE.md`, stop condition 10).

Entries that are not findings were also answered: E0.6-31 ([ADR-0068](adr/0068-metering-rule-web-sealing-and-web-claim.md)), E0.6-32 ([ADR-0054](adr/0054-status-of-restating-adrs.md)), E0.6-30 part (2), "A design reference, not a rule" ([ADR-0069](adr/0069-zcash-is-a-design-reference-not-a-rule.md)), E0.6-33, "E10.5 owns the check and how each SDK build runs it" ([ADR-0070](adr/0070-e10-5-owns-the-sdk-build-check.md)), E0.6-34 to E0.6-36, each asking for research first ([ADR-0073](adr/0073-host-app-trust-research-first.md), [ADR-0074](adr/0074-strict-mode-backend-key-research-first.md), [ADR-0075](adr/0075-strict-mode-traffic-research-first.md)), and, from the plan review, PLAN-1, "No elliptic-curve signatures in Zaru at all. We must be quantum secure." ([ADR-0076](adr/0076-no-elliptic-curve-signatures-anywhere.md)) and PLAN-2 ([ADR-0077](adr/0077-zero-knowledge-authorization-early.md)).

| Finding | Entry | The owner's answer, word for word | Record | What follows |
|---|---|---|---|---|
| F-01 | E0.6-1 | "Banned outright", with a note quoted in full in the entry | [ADR-0046](adr/0046-rsa-and-elliptic-curves-banned-outright.md) | No RSA or elliptic-curve crypto, except TLS and the compat token; no hardware P-256 key even as a second layer. The compat-token exception later ended (PLAN-1, [ADR-0076](adr/0076-no-elliptic-curve-signatures-anywhere.md)) |
| F-02 | E0.6-2 | "Keep the wording and make it true" | [ADR-0041](adr/0041-strict-mode-wording-stands.md) | D-012 stands as written. E0.9 must say how path and root fetches are separated from sign-ins |
| F-03 | E0.6-3 | "The architecture stands" | [ADR-0042](adr/0042-architecture-stands-on-tenants-and-metering.md) | The card's option: Zaru attributes nothing to a tenant; billing meters are redesigned in E0.9. The rule: no meter tells a component more than the architecture allows (E0.6-31, [ADR-0068](adr/0068-metering-rule-web-sealing-and-web-claim.md)) |
| F-04 | E0.6-4 | "One account per app, on each device" | [ADR-0047](adr/0047-one-account-per-app-on-each-device.md) | A kit and a pairing per app; keys never leave that app's sandbox, which is the host app's own, so this is no defence against the host app. Whether the host app is trusted is open (E0.6-34, research first). `architecture.md` must change |
| F-05 | E0.6-5 | "In scope: SDKs provide the channel" | [ADR-0048](adr/0048-sdks-provide-the-strict-mode-channel.md) | E0.9 ties the proof to a key exchange with the backend; the SDKs provide the channel. How the client learns the backend's key (E0.6-35) and whether the traffic may rest on the key exchange alone (E0.6-36) are open, research first |
| F-06 | E0.6-6 | "Non-goal, plus a required check" | [ADR-0043](adr/0043-client-code-delivery-non-goal.md) | A fourth non-goal. The developer's build verifies SDK artifacts against the release log |
| F-07 | E0.6-7 | "State it" | [ADR-0044](adr/0044-web-lower-assurance-stated.md) | On the web, until E12.11, D-002 holds only if the code server and TLS are honest; the SDK label and docs say so. E3.1 records what WebAuthn PRF rests on. The statement stays until E12.11 shows signed bundles remove that reliance (E0.6-31, [ADR-0068](adr/0068-metering-rule-web-sealing-and-web-claim.md)) |
| F-08 | E0.6-8 | "Make it a stated requirement on E0.9" | [ADR-0040](adr/0040-proof-must-tie-identity-key-to-leaf.md) | E0.9 must give a proof statement that ties `k_id` to the enrolled leaf |
| F-09 | E0.6-9 | First: "I believe it should be handled like how ZCash handles their Zero Knowledge work. Zaru is inspired by ZCash." Second, to a follow-up: "If we can do what ZCash does but with the better encryption algorithm, then do so. Otherwise, go with the option that is always the most secure from all ends." | [ADR-0045](adr/0045-nullifier-linking-owner-answer.md) | Neither names an option. Read as a direction for E0.9 (agent reading, in the ADR). Zcash is a design reference, not a rule (E0.6-30 (2), [ADR-0069](adr/0069-zcash-is-a-design-reference-not-a-rule.md)) |
| F-10 | E0.6-10 | "Open problem for E0.9" | [ADR-0049](adr/0049-root-publication-open-problem-for-e0-9.md) | A named item for E0.9 |
| F-11 | E0.6-11 | Third of three answers: "A goal for E0.9, enforced only if a clean design exists" | [ADR-0050](adr/0050-one-account-per-device-goal-for-e0-9.md) | One account per physical device, as a goal for E0.9; if no clean design exists, it returns to the owner |
| F-12 | E0.6-12 | "Bans belong to the app only" | [ADR-0051](adr/0051-bans-belong-to-the-app-only.md) | Zaru never bans; vault abuse is bounded by quota alone |
| F-13 | E0.6-13 | "Ask E0.9 for a cheap anonymous limit" | [ADR-0052](adr/0052-cheap-anonymous-limit-on-private-reads.md) | E0.9 is asked for a cheap anonymous limit on reads, as part of OP-5 |
| F-14 | E0.6-14 | "Every security-relevant link" | [ADR-0055](adr/0055-d-010-covers-every-security-relevant-link.md) | D-010 covers KMS calls, calls between services and to storage, and a backend's root fetches. The E15.2 ADR must show each KMS call is authenticated without relying on TLS |
| F-15 | E0.6-15 | "Non-goal for the MVP; ask E0.9 about detection" | [ADR-0056](adr/0056-integrity-rollback-availability-non-goal-for-mvp.md) | A non-goal for the MVP. E0.9 says whether rollback detection is cheap enough to add. Whether it covers secrecy effects of withholding: E0.6-37 |
| F-16 | E0.6-16 | Second of two answers: "Key exchange plus a secret in the QR code; both must fall" | [ADR-0057](adr/0057-pairing-key-exchange-plus-qr-secret.md) | Pairing uses the key exchange and a secret carried only in the QR code. The D-009 wording goes to the owner |
| F-17 | E0.6-17 | "Add all twelve to E0.9" | [ADR-0053](adr/0053-twelve-smaller-threats-go-to-e0-9.md) | All twelve items, including those now in F-24 and F-25, go on the E0.9 checklist |
| F-18 | E0.6-18 | "By kind; add threat model after architecture.md" | [ADR-0039](adr/0039-adr-acceptance-and-threat-model-rank.md) | ADRs are accepted by kind. This document joins the reading order after `architecture.md` |
| F-19 | E0.6-19 | "Ask E0.9 and the consultants" | [ADR-0058](adr/0058-kit-passphrase-question-for-e0-9.md) | No claim for the passphrase until E0.9 and the D-048 review say what it is worth |
| F-20 | E0.6-20 | "Every level counts against the D-004 attacker" | [ADR-0059](adr/0059-security-levels-count-against-d-004-attacker.md) | E0.9 sets one minimum, from the D-048 review, and checks every parameter against it |
| F-21 | E0.6-21 | "Name it under OP-3 for E0.9" | [ADR-0060](adr/0060-key-holder-lockout-under-op-3.md) | A named item under OP-3 for E0.9 |
| F-22 | E0.6-22 | "Decide it with HAG-13, as a requirement on E0.9" | [ADR-0061](adr/0061-app-id-binding-requirement-on-e0-9.md) | E0.9 says how `app_id` is fixed and what ties it to the caller on each platform |
| F-23 | E0.6-23 | "Add it to E0.9 under OP-1" | [ADR-0062](adr/0062-joint-re-enrollment-under-op-1.md) | A named item under OP-1 for E0.9 |
| F-24 | E0.6-24 | "Ask the PIR spike and the consultants" | [ADR-0063](adr/0063-pir-second-assumption-question.md) | A question for E11.1 and the D-048 review |
| F-25 | E0.6-25 | "In scope" | [ADR-0064](adr/0064-deceptive-pairing-qr-in-scope.md) | E0.9 and E3.3 say what the existing device must show or require before it sends the keys |
| F-26 | E0.6-26 | "Please do a review for what the best long-term solution would be as an SDK and a way for other companies/apps to integrate this easily into varying uses for secure data transfer, fetch, and uploads." | [ADR-0071](adr/0071-delete-levels-chosen-by-the-developer.md) (a), [ADR-0072](adr/0072-hash-output-lengths-best-security-developer-choice.md) (b) | The first answer asked for a review. After it, (a): "Determine the best solution such that the developer can determine what their definition of delete. Zaru as a system as a whole can attempt to securely delete at various levels." (b): "Whichever answer has the best strong security and allows the end-user developer to decide." Neither names an option; both go to E0.9, and the D-013 and D-005 wording to the owner. (c) settled on 2026-12-10 when D-003 was approved on HAG-79; (d) stays open |
| F-27 | E0.6-27 | "In scope" | [ADR-0065](adr/0065-build-pipeline-dependencies-release-key-in-scope.md) | E0.2 and E10.5 state who reproduces a build, how dependencies are controlled and which key signs releases |
| F-28 | E0.6-28 | "Accept, and E4.3 says whether the cross-check stays" | [ADR-0066](adr/0066-colluding-witnesses-accepted-cross-check-to-e4-3.md) | An accepted risk after M4. E4.3 says whether the cross-check stays and what H10 must require |
| F-29 | E0.6-29 | "A requirement on E0.9" | [ADR-0067](adr/0067-backend-split-view-requirement-on-e0-9.md) | E0.9 states which log checks the server SDK runs and whether its fetches go through OHTTP |

**Requirements these answers place on E0.9:**

1. The sign-in proof statement must tie `k_id` to the enrolled leaf (ADR-0040).
2. The specification must separate Merkle-path fetches and root fetches from sign-ins, and say how stale a root may be (ADR-0041).
3. Billing meters are redesigned in E0.9 (ADR-0042), under the rule that no meter tells a component more than the architecture allows (ADR-0068).
4. The nullifier construction, following the owner's two answers in ADR-0045 (how they are applied is an agent reading, stated there).
5. The strict-mode proof is tied to a key exchange with the app's backend, and the SDKs provide the channel (ADR-0048).
6. How often membership roots are published and which root a client uses, as a named item (ADR-0049).
7. One account per physical device, as a goal, enforced only if a clean design exists (ADR-0050). A uniqueness token must neither carry `app_id` to Zaru nor be the same across apps (ADR-0050, agent text).
8. A cheap anonymous limit on private reads, as part of OP-5 (ADR-0052).
9. The twelve smaller threats as a checklist, each ending as an ADR or a named residual risk (ADR-0053).
10. Whether rollback detection is cheap enough to add (ADR-0056).
11. Pairing protects the account keys with the key exchange and a secret carried only in the QR code; no path may skip the secret (ADR-0057).
12. What the kit passphrase is worth, and its parameters, under the D-048 review (ADR-0058).
13. One minimum security level against the D-004 attacker, checked for every parameter (ADR-0059).
14. What a holder of the account keys can do to the owner's devices, under OP-3 (ADR-0060).
15. How `app_id` is fixed and tied to the caller on each platform (ADR-0061).
16. Joint re-enrollment after a revocation, under OP-1 (ADR-0062).
17. What the existing device must show or require before it sends the keys in pairing (ADR-0064).
18. Which log checks the server SDK runs, and whether its fetches go through OHTTP (ADR-0067).
19. How a strict-mode client learns its backend's key, after the research the owner asked for (ADR-0074).
20. Whether strict-mode channel traffic may rest on the key exchange alone, after the research the owner asked for (ADR-0075).
21. Deletion as levels a developer can choose from, always leaving a delete marker (ADR-0071).
22. A table of hash output lengths that gives the strongest security and leaves room for the developer to decide, above a stated floor (ADR-0072).
23. Zero-knowledge authorization: a user proves a role or attribute without revealing who they are, to be built inside the MVP (ADR-0077, agent reading).

Requirements placed on other tasks: E3.1 records what WebAuthn PRF rests on (ADR-0044) and uses no hardware P-256 key (ADR-0046); E8.1 freezes the API with one account per app on each device (ADR-0047); the E15.2 ADR shows each KMS call is authenticated without relying on TLS (ADR-0055); E11.1 asks whether reads can rest on a second assumption (ADR-0063); E0.2 and E10.5 state who reproduces a build, how dependencies are controlled and which key signs releases (ADR-0065); E4.3 says whether the cross-check stays after M4 (ADR-0066); E10.5 owns the build check and how each SDK build runs it (ADR-0070); no task builds an ES256 signer (ADR-0076).

## 10. What this document does not do

- It does not resolve OP-1 to OP-7. E0.9 does, by ADR [A:182].
- It does not pick libraries (E1.1), a proving stack (E2.1) or a PIR scheme (E11.1).
- It is not the developer-facing threat model on the docs site (E9.5).
- It does not set its own rank. The owner answered E0.6-18 on 2026-12-09: this document joins the reading order in `CLAUDE.md` after `architecture.md` and never outranks it ([ADR-0039](adr/0039-adr-acceptance-and-threat-model-rank.md)). `CLAUDE.md` now says so (its reading order, D-029). This document records the docs at commit `c53b4a0`, plus the owner answers in sections 1a and 9. Where an answer and an older doc differ, a task stops and asks the owner (stop condition 10), as section 1 says.
