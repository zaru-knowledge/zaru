# Zaru — System Architecture

2026-12-08 · Tony Nghieu · Supersedes "Umbra — Post-Quantum Zero-Knowledge Platform: System Design" (Claude Docs). Binding decisions are in [decisions.md](decisions.md); this doc explains how they fit together.

**Docs sync 1 (2026-12-09).** Edited to match the owner's answers on hive cards HAG-58 to HAG-75. Text that rests on a row of the proposed batch in `decisions.md` cites it as *(proposed D-0xx)*. Until the owner approves that row, the table in `decisions.md` stays binding; where the two differ, agents stop and ask (stop condition 10). The change list is in [reviews/docs-sync-1/0-change.md](reviews/docs-sync-1/0-change.md).

## Guarantees

Plaintext and long-term secrets exist only on a user's unlocked device. Every layer beyond the device holds only ciphertext, commitments or proofs. Nothing load-bearing rests on number theory, so an attacker who can factor and solve discrete logs gains nothing (D-004).

These five properties are each tested by the red team (E13):

1. **No server-side plaintext.** No Zaru service, operator or admin holds a key that decrypts user data. Compromising the whole cloud yields ciphertext only.
2. **No number-theory dependence.** Every key exchange, signature, proof and hash uses lattice-, code- or hash-based constructions, or symmetric crypto.
3. **Anonymous sign-in.** Zaru can't tell which user signed in, and it doesn't learn that a sign-in happened at all: strict mode, the only mode, never contacts Zaru (proposed D-034).
4. **Private access.** Zaru can't tell which records a user reads (PIR) or whose records are written (anonymous, rate-limited, append-only writes at random addresses). IP addresses are hidden by an OHTTP relay.
5. **Layer isolation.** Each component holds its own keys. Breaking one component (by bug, insider or cryptanalysis) decrypts nothing else.

**Accepted limits** (D-003): the app a user signs into knows that user. By default the app that embeds the SDK can read its own users' keys and decrypted data in that app, and nothing in other apps; developers may choose stronger key custody (proposed D-003 (4), D-046). Abuse is limited anonymously or banned per pseudonym by the app, never blocked by identity. Compatibility mode, and the limit it carried, are dropped for good (PLAN-3; proposed D-012).

Example: a notes app embeds the SDK with the default custody. A bug in that app could leak its users' notes from that app. It cannot reach the same users' data in a fitness app built on Zaru, because each app has its own account keys (proposed D-033).

**Non-goals:** protecting a device that is compromised while unlocked; hiding that Zaru is being used from a network observer; the integrity of client code as delivered by app stores, package registries and operating systems (D-031, with the build check in E10.5); and, for the MVP, records withheld, rolled back or lost by a malicious server or relay. That last non-goal covers availability only: such a server may delay or hide data, but must never make new data readable by someone else, apart from the residual risks stated under Vault (proposed D-037).

## Threat model

| Adversary | Capability | Must not get | Primary defense |
|---|---|---|---|
| Number-theory breaker (D-004) | Fast factoring and discrete log, unlimited memory, records all traffic | Any key, plaintext or forgeable credential | No RSA/ECC/pairings anywhere load-bearing; hybrid lattice + code KEM; hash-based signatures and STARKs |
| Malicious Zaru operator or insider | Full read/write on servers, databases, logs, backups | Plaintext, keys, who signed in, who reads or writes what | Client-side encryption, STARK sign-in, PIR, anonymous writes, OHTTP |
| Network attacker | Active man-in-the-middle, including forged TLS certificates (D-010) | Sessions, credentials, downgrade | App-layer end-to-end encryption, pinned server keys, signed algorithm policy. D-010 covers every security-relevant link, including calls to the KMS, calls between services and a backend's root fetches (ADR-0055) |
| Backend impersonator | Poses as an app's backend on the strict-mode channel | Sign-in proofs, session traffic | Backend keys checked back to the developer's built-in root keys (proposed D-040); proof bound to the channel (ADR-0048) |
| Withholding or rolling-back server | Hides, delays or rolls back records, or hides a key change | New data readable by a thief | Freshness window, anonymous key-change marks in the log, device-side rollback checks (proposed D-037). Availability is not promised in the MVP |
| Host app | Runs the SDK in its own process | Its users' data in *other* apps | One account per app (proposed D-033); stronger key custody as a developer option (proposed D-046) |
| Split-view server | Shows one user a unique Merkle root or key | Deanonymization, key substitution | Transparency log, client consistency checks, independent witnesses (D-019) |
| Device thief | Holds a locked device | Device secrets | Hardware-bound symmetric sealing with biometric/PIN gating (D-011); app PIN; revocation via the recovery kit |
| Spammer or abuser | Unlimited anonymous requests | Unbounded writes or sign-ins | Rate-limit nullifiers inside STARKs (E2.4) |

## Cryptographic baseline

| Function | Primitive | Standard | Number-theory free? |
|---|---|---|---|
| Hash, commitments, Merkle trees, KDF | SHAKE256, 512-bit outputs for long-lived values (conflict with D-005 open: ADR-0072, owner-queue E0.6-26 (b)) | FIPS 202 | Yes |
| Zero-knowledge proofs | STARK with Keccak commitments; ≥128-bit proven soundness | Transparent, no trusted setup | Yes (hashes + Reed–Solomon proximity) |
| Key exchange | ML-KEM-1024 + Classic McEliece, SHAKE256 combiner | FIPS 203; ISO/IEC 18033-2 (2026) | Yes |
| Signatures (every one Zaru makes, and log witnesses) | SLH-DSA-SHAKE-256s only (proposed D-008). *Agent text, following proposed D-044:* ML-DSA-87 keeps a registered algorithm id and is not built | FIPS 205 | Yes (hash only) |
| Symmetric encryption | AES-256-GCM-SIV | RFC 8452 | Yes |
| Passphrase hardening (kit only) | Argon2id | RFC 9106 | Yes |
| Private reads | LWE-based PIR (YPIR / SimplePIR family) | Research, production-tested | Yes |
| OHTTP encapsulation | HPKE with the hybrid KEM above | RFC 9458 + custom KEM | Yes |

**Banned:** RSA, finite-field and elliptic-curve DH/DSA, even as an extra layer (ADR-0046, ADR-0076), pairings, Groth16, KZG, BBS+, and any trusted-setup ceremony. One classical piece remains, and it is not load-bearing: TLS (hygiene only, D-010).

**Crypto agility:** one algorithm per job, behind an algorithm id, so another can be added or swapped later (proposed D-044; registry in E1.5). Every ciphertext, proof and key carries a suite ID. Clients reject any suite missing from the SLH-DSA-signed policy list published in the transparency log.

**Security floor:** every stated level counts against the D-004 attacker (proposed D-036). Developers choose among options per use case, but every option the SDK offers meets the floor; weaker ones are never offered (proposed D-045).

**Sizes, accepted per D-026:**
- McEliece public keys are ~1 MB; ciphertexts are ~200 bytes.
- SLH-DSA-256s signatures are ~30 KB.
- STARK proofs are expected at 0.2–1 MB.

## Components

```
 Device (Flutter app + Zaru core)             Independent party          Zaru cloud (multi-cloud)
 ┌───────────────────────────────┐            ┌──────────────┐           ┌──────────────────────────┐
 │ Rust core: crypto, prover,     │──OHTTP────▶│ OHTTP relay  │──────────▶│ OHTTP gateway            │
 │ envelope, PIR client, log      │ (PQ HPKE)  │ sees IP, not │           │  ├ Identity service      │
 │ verifier                       │            │ content      │           │  ├ Vault store (append)  │
 │ Sealed secrets (hardware AES)  │            └──────────────┘           │  ├ PIR service           │
 └───────────────────────────────┘                                        │  └ Transparency log      │
        │ strict mode: challenge/proof                                    │ KMS (per cloud)          │
        ▼                                                                 └──────────────────────────┘
 App's own backend + Zaru server SDK (verifies proofs against log-published roots)
```

- **Rust core** is shared by every SDK: crypto, STARK prover, envelope format, OHTTP client, PIR client and log verifier.
- **OHTTP relay** is run by an independent organization by M4 (D-014). It sees IP addresses but not content. The gateway sees content but not IPs.
- **Identity service** holds the global membership Merkle tree, the revocation set and the nullifier store. It issues no tokens (compatibility mode is dropped, PLAN-3).
- **Vault store** is append-only padded ciphertext at client-derived addresses.
- **PIR service** answers private reads over the vault and over Merkle-path tables.
- **Transparency log** publishes membership roots, revocation roots, Zaru's server keys, the policy list, release hashes, anonymous key-change marks (from M3) and the backend keys of apps listed on request, signed with SLH-DSA and, from M4, co-signed by witnesses that also sign with SLH-DSA (proposed D-019).
- **Zaru app (optional, developer choice)**: a separate app that holds keys and asks the user before any app uses them (proposed D-046). After M4, once research sizes it (HAG-77 DS-3); the security-chip mode comes in M3.

## Keys on the device

| Key | Derived from | Used for | Rotates |
|---|---|---|---|
| Identity key `k_id` (256-bit) | Generated at account creation, one per app on each device (ADR-0047) | The app's user id `P = SHAKE256("sub" ‖ k_id ‖ app_id)` | Never: `P` does not rotate (HAG-75 Q4; proposed D-042) |
| Data key `k_data` (256-bit), in epochs | Fresh randomness at account creation and at each renewal | Collection keys → per-record keys (SHAKE256 KDF); record addresses | New epoch after a device is removed or compromised, and after recovery; older records re-locked in the background; a new kit is prompted (proposed D-042) |
| Per-record key (erase-everything delete level only) | Fresh randomness per record, stored only wrapped under an erasable key | One record | Destroyed on delete (proposed D-042; shape chosen by E0.9 and the consultants) |
| Device secret `s_d` | Derived per device and epoch from the account keys (exact derivation per OP-1) | Leaf commitment in the membership tree | When any device is revoked |
| Sealing key | Hardware-bound AES-256 (Keychain / Keystore / WebAuthn PRF) | Seals the keys above at rest | Per platform policy |

The printed recovery kit encodes `k_id` and the current `k_data` epoch (D-015). It can optionally be encrypted under an Argon2id-hardened passphrase. After each data-key renewal the app prompts a new kit; an older kit opens only data written before that renewal (proposed D-015).

**Key custody (developer choice, proposed D-046).** One interface with three modes, all at or above the floor:

| Mode | Where the keys live | Who can read a user's data in this app |
|---|---|---|
| Default: in the app, hardware-sealed | The app's own storage, sealed by device hardware (D-011) | The user, and the app itself (proposed D-003 (4)) |
| Security chip | The sealing and wrapping keys stay in the phone's hardware, and each use needs face or fingerprint. The chip runs only AES and HMAC, so `k_id` and the `k_data` derivations are unsealed in the app's process while in use ([host-app-trust.md](research/host-app-trust.md) §3, option B) | The user; the app can read keys and data while they are unsealed for use and could copy them then, but cannot unseal them without the user (phones only) |
| Separate Zaru app | The Zaru app, which asks the user before an app uses its keys | The user, per approval |

A spike (E3.6) tests Apple's post-quantum keys in the iPhone security chip, the only route under study to keep more of the work inside the chip; nothing ships from it without the owner (HAG-63 Q3). Design notes: [research/host-app-trust.md](research/host-app-trust.md).

## Sign-in

**Enrollment (once per device).**
1. The device creates its secret.
2. It inserts the leaf `C = SHAKE256-512("leaf" ‖ s_d ‖ r)` into the *global* membership tree, through OHTTP. One tree spans every tenant, so each user hides among all users.
3. The server stores only `C`.

How enrollment is authorized for an existing account is open problem OP-2.

**Proof statement (both modes).** "I know `s_d`, `r`, `k_id` and a Merkle path such that:
- `C` is a leaf under root `R`;
- `R` is published in the log;
- `C` isn't revoked (non-membership in the revocation set);
- `P = SHAKE256("sub" ‖ k_id ‖ app_id)`;
- `N = SHAKE256("nf" ‖ s_d ‖ challenge)`."

The proof reveals only `R`, `P`, `N`, `app_id` and the challenge.

**Strict mode (the only mode, proposed D-034).**
1. The app opens a channel to its backend and checks the backend's key (below).
2. The app backend issues the challenge.
3. The device proves in the background (D-026), with the proof bound to the channel (ADR-0048).
4. The backend verifies with the server SDK against a log-consistent root and stores `N` to stop replay.
5. The backend runs its session over the channel the SDKs provide (construction per E0.9).

Zaru is never contacted, beyond the client's PIR fetch of a fresh Merkle path.

**How the app knows its backend's key (proposed D-040).** A handshake only proves that the other side holds *some* key, so the app must know the right key beforehand. The developer keeps three offline master keys, built into the app; any two of them must sign each medium-term key and every master-key change (HAG-77 DS-2), so one stolen master key can do nothing. They vouch, through that medium-term key, for the backend's short-lived D-007 key, which the server SDK renews automatically.
- *Unlisted (default):* Zaru vouches for nothing and the app is in no public list.
- *Listed (on request):* each new backend key is also recorded in Zaru's public log. Zaru records only; it never signs. Zaru could stop a listed app within about one backend-key lifetime (about 7 days) by refusing to record its next key; it cannot pose as the app.
- No "trust the first key you see" option exists (proposed D-045).

Design: [research/backend-key-vouching.md](research/backend-key-vouching.md).

**Channel traffic (proposed D-041).** Each session starts with a fresh D-007 exchange; long sessions renew keys automatically, always with both families. Private user data goes to the vault, not the channel. A developer may add a secret handed over outside the network (a QR code at a desk, a code in a letter). Limit, stated in the SDK: channel traffic that is not vault data stays confidential while at least one of ML-KEM-1024 and Classic McEliece holds, unless the app uses that secret. Design: [research/strict-channel.md](research/strict-channel.md) part B.

**Zero-knowledge authorization (M3, proposed D-043).** Beside sign-in, a user proves to the app's backend that they hold a role or attribute (for example "paying member") without revealing which user. In the MVP only the app's own backend issues attributes; E0.9 designs against it linking a proof to a user, with a minimum group size. Tasks E2.7, E5.8, E8.12.

**Fetching a Merkle path without revealing the leaf.** Clients fetch their authentication path by PIR over the path table, or download whole tree levels when the tree is small. They check the resulting root against the log.

## Vault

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

Later: a vault fingerprint in the log at M4, one combined root over all vaults that the developer chooses whether apps check (HAG-77 DS-4), proves rollback of records a device never saw; copies at independent storage operators after M4 (proposed D-047). No user-held data export in the MVP (proposed D-015). Design: [research/availability-rollback.md](research/availability-rollback.md).

**Sharing (post-MVP, E6.5).** Through PIR-read mailboxes, so the social graph isn't visible.

## Pairing a second device

A Classic McEliece public key doesn't fit in a QR code, so:
1. The new device shows a QR code holding a 32-byte commitment to its ephemeral hybrid public key, a rendezvous address and a short authentication string seed.
2. The keys travel over OHTTP through the rendezvous mailbox.
3. The existing device checks them against the QR commitment, confirms the short authentication string, and sends `k_id` and `k_data` under a key derived from the hybrid channel and a secret carried only in the QR code (ADR-0057; D-009 as approved on HAG-58).
4. The new device enrolls its own leaf.

No server ever handles account keys.

## Recovery (MVP)

1. The user restores `k_id` and `k_data` from the printed kit on a new device.
2. The client derives every earlier device secret and publishes their revocation tags.
3. It starts a new `k_data` epoch from fresh randomness, prompts a new kit (proposed D-042, D-015), and enrolls the new device.

Losing every device and the kit means the account is lost (D-015).

## Transparency and split-view defense

Every membership root, revocation root, gateway key, policy list, release hash, anonymous key-change mark and listed backend key goes into an append-only Merkle log with SLH-DSA-signed heads (proposed D-019). Clients:
- keep the last head they verified;
- require consistency proofs;
- refuse to prove against a root they can't link to the head everyone else sees.

From M4, at least two independent witnesses co-sign heads, each with SLH-DSA (proposed D-008). Few witnesses support SLH-DSA today, so Zaru may need to recruit or fund them; the owner takes that up when M4 is near (HAG-77 DS-5). Without witnesses, a server that shows a single user a unique root could identify that user. Until M4, clients cross-check heads through two separate endpoints, and the red team (E13.4) attacks this directly.

## What each component learns

| Component | Holds | Learns | Can't learn | If fully breached |
|---|---|---|---|---|
| User device (unlocked) | `k_id`, `k_data`, `s_d` | That user's data | Others' data | That user's data (out of scope) |
| OHTTP relay (independent) | Nothing | Client IPs, request times and sizes | Content, which user, which app | Traffic metadata only |
| OHTTP gateway | Gateway private key | Request contents (already end-to-end encrypted) | IPs, identities | Proofs, ciphertext, nullifiers |
| Identity service | Commitments, revocation set, nullifiers | That a leaf was enrolled or revoked | Which member signed in, or to which app | Can try to enroll or revoke leaves (OP-2); ciphertext stays sealed |
| Vault store | Padded ciphertext at random addresses | Write volume per epoch | Content, owner, which record is whose | Encrypted blobs only |
| PIR service | Ciphertext tables | Query load per shard | Which record was read | Encrypted blobs only |
| Transparency log | Public roots and keys, key-change marks, listed backend keys, SLH-DSA log key | That *some* account changed keys at a time; which apps chose to be listed | Which account changed keys; unlisted apps | Can try split views; detected by consistency checks and witnesses. Can refuse to record a listed app's key (the app stops within about 7 days) |
| App backend (strict) | Its own users' pseudonyms; its key chain under the developer's master keys | Its own users' sign-ins and the attributes it issued | Users' activity in other apps; which user made an attribute proof (E0.9 designs for this) | That app's data, as today |
| Host app (embeds the SDK) | With default custody, its users' keys for this app | Its users' data in this app | Data in other apps | That app's users' data in that app (proposed D-003 (4)) |

## Open protocol problems

These are resolved by ADRs under task E0.9, reviewed by consultants and checked by the formal model, before the code that depends on them is written.

| ID | Problem | Notes and candidate directions |
|---|---|---|
| OP-1 | Revoking a device without linking it to the account | Revocation tags `SHAKE256("rev" ‖ s_d)` plus non-membership in the circuit; `s_d` derived from account keys so the kit can revoke every device; joint re-enrollment of the remaining devices is a named threat (ADR-0062) |
| OP-2 | Authorizing a new device's enrollment for an existing pseudonym, so a thief holding `k_id` can't enroll new leaves | Account epoch inside the leaf; an existing-device or kit proof required to enroll; possibly pseudonym epochs |
| OP-3 | What a thief who extracted `k_id` can still do, and what rotating `k_data` costs | Define the post-compromise guarantees precisely; lockout by a holder of the account keys (ADR-0060); data-key epochs from fresh randomness, delivered to remaining devices without resting on the key exchange alone (proposed D-042) |
| OP-4 | PIR cost against anonymity set: sharding the store shrinks the set to one shard | Uniform random shard assignment; minimum shard size; cost model per query (E11.1) |
| OP-5 | Anonymous storage quotas and deletion without linking a user's records | Per-epoch write slots; delete preimages; garbage collection by expiry; delete levels chosen by the developer (ADR-0071); destroyable per-record keys for erase-everything deletes (proposed D-042) |
| OP-6 | Keccak STARK proving time and memory on mid-range phones and in browser WASM | Benchmark in E2.1; background proving; recursion or splitting if needed |
| OP-7 | Small anonymity set early on | One global tree across tenants; publish set-size metrics; warn developers below a threshold |

## Residual risks

- **Lattice and code cryptanalysis.** A hybrid of two families, SLH-DSA for roots, and rotating suites through the signed policy list.
- **Endpoint compromise.** Malware on an unlocked device sees what the user sees.
- **Traffic analysis.** OHTTP, padding, batching and timing jitter reduce it but can't remove it against a global observer.
- **Side channels.** Constant-time implementations only, verified by red-team timing tests.
- **Web clients.** Code is served by a server over TLS, so the web is not released until signed bundles (E12.11, M4); web builds before then carry the lower-assurance statement (ADR-0068, ADR-0078).
- **Host app.** With default custody the app that embeds the SDK can read its own users' data in that app (proposed D-003 (4)).
- **Recorded channel traffic.** Strict-mode traffic that is not vault data falls if both key-exchange families break, unless the app uses an out-of-band secret (proposed D-041).
- **Freshness window.** A device may upload under a key changed less than W ago (default 15 minutes, at most 24 hours). Before M4 a server that singles out one device can hide a key-change mark from it until witnesses arrive (proposed D-037).
- **Log time as a clock.** Apps use log-head time to reject expired backend keys; a compromised Zaru could make valid keys look expired (denial of service, not impersonation). E0.9 bounds it.
- **Colluding witnesses.** After M4, a split view signed by Zaru together with its witnesses is an accepted risk; E4.3 says whether the two-endpoint cross-check stays on (proposed D-039).
