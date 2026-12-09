# Zaru — System Architecture

2026-12-08 · Tony Nghieu · Supersedes "Umbra — Post-Quantum Zero-Knowledge Platform: System Design" (Claude Docs). Binding decisions are in [decisions.md](decisions.md); this doc explains how they fit together.

## Guarantees

Plaintext and long-term secrets exist only on a user's unlocked device. Every layer beyond the device holds only ciphertext, commitments or proofs. Nothing load-bearing rests on number theory, so an attacker who can factor and solve discrete logs gains nothing (D-004).

These five properties are each tested by the red team (E13):

1. **No server-side plaintext.** No Zaru service, operator or admin holds a key that decrypts user data. Compromising the whole cloud yields ciphertext only.
2. **No number-theory dependence.** Every key exchange, signature, proof and hash uses lattice-, code- or hash-based constructions, or symmetric crypto.
3. **Anonymous sign-in.** Zaru can't tell which user signed in. In strict mode it doesn't learn that a sign-in happened at all.
4. **Private access.** Zaru can't tell which records a user reads (PIR) or whose records are written (anonymous, rate-limited, append-only writes at random addresses). IP addresses are hidden by an OHTTP relay.
5. **Layer isolation.** Each component holds its own keys. Breaking one component (by bug, insider or cryptanalysis) decrypts nothing else.

**Accepted limits** (D-003): in compatibility mode the issuer sees the per-app pseudonym, the app and the time. The app a user signs into knows that user. Abuse is limited anonymously, never blocked by identity.

**Non-goals:** protecting a device that is compromised while unlocked, hiding that Zaru is being used from a network observer, and protecting compatibility-mode tokens against the D-004 attacker.

## Threat model

| Adversary | Capability | Must not get | Primary defense |
|---|---|---|---|
| Number-theory breaker (D-004) | Fast factoring and discrete log, unlimited memory, records all traffic | Any key, plaintext or forgeable credential | No RSA/ECC/pairings anywhere load-bearing; hybrid lattice + code KEM; hash-based signatures and STARKs |
| Malicious Zaru operator or insider | Full read/write on servers, databases, logs, backups | Plaintext, keys, who signed in, who reads or writes what | Client-side encryption, STARK sign-in, PIR, anonymous writes, OHTTP |
| Network attacker | Active man-in-the-middle, including forged TLS certificates (D-010) | Sessions, credentials, downgrade | App-layer end-to-end encryption, pinned server keys, signed algorithm policy |
| Split-view server | Shows one user a unique Merkle root or key | Deanonymization, key substitution | Transparency log, client consistency checks, independent witnesses (D-019) |
| Device thief | Holds a locked device | Device secrets | Hardware-bound symmetric sealing with biometric/PIN gating (D-011); app PIN; revocation via the recovery kit |
| Spammer or abuser | Unlimited anonymous requests | Unbounded writes or sign-ins | Rate-limit nullifiers inside STARKs (E2.4) |

## Cryptographic baseline

| Function | Primitive | Standard | Number-theory free? |
|---|---|---|---|
| Hash, commitments, Merkle trees, KDF | SHAKE256, 512-bit outputs for long-lived values | FIPS 202 | Yes |
| Zero-knowledge proofs | STARK with Keccak commitments; ≥128-bit proven soundness | Transparent, no trusted setup | Yes (hashes + Reed–Solomon proximity) |
| Key exchange | ML-KEM-1024 + Classic McEliece, SHAKE256 combiner | FIPS 203; ISO/IEC 18033-2 (2026) | Yes |
| Long-lived signatures | SLH-DSA-SHAKE-256s | FIPS 205 | Yes (hash only) |
| Size-bound signatures (tokens) | ML-DSA-87 | FIPS 204 | Yes |
| Symmetric encryption | AES-256-GCM-SIV | RFC 8452 | Yes |
| Passphrase hardening (kit only) | Argon2id | RFC 9106 | Yes |
| Private reads | LWE-based PIR (YPIR / SimplePIR family) | Research, production-tested | Yes |
| OHTTP encapsulation | HPKE with the hybrid KEM above | RFC 9458 + custom KEM | Yes |

**Banned:** RSA, finite-field and elliptic-curve DH/DSA as a sole protection, pairings, Groth16, KZG, BBS+, and any trusted-setup ceremony. Two classical pieces remain, and neither is load-bearing: TLS (hygiene only, D-010) and the ES256 signature on compatibility-mode tokens (labelled classical, D-012).

**Crypto agility:** every ciphertext, proof and token carries a suite ID. Clients reject any suite missing from the SLH-DSA-signed policy list published in the transparency log.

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
- **Identity service** holds the global membership Merkle tree, the revocation set and the nullifier store. In compatibility mode it also runs the OIDC issuer.
- **Vault store** is append-only padded ciphertext at client-derived addresses.
- **PIR service** answers private reads over the vault and over Merkle-path tables.
- **Transparency log** publishes membership roots, revocation roots, server keys, the policy list and release hashes, signed with SLH-DSA and later co-signed by witnesses.

## Keys on the device

| Key | Derived from | Used for | Rotates |
|---|---|---|---|
| Identity key `k_id` (256-bit) | Generated at account creation | Per-app pseudonyms `P = SHAKE256("sub" ‖ k_id ‖ app_id)` | Never. Rotating it changes every app's `sub` |
| Data root key `k_data` (256-bit) | Generated at account creation | Collection keys → per-record keys (SHAKE256 KDF); record addresses | After device compromise (E3.2) |
| Device secret `s_d` | Derived per device and epoch from the account keys (exact derivation per OP-1) | Leaf commitment in the membership tree | When any device is revoked |
| Sealing key | Hardware-bound AES-256 (Keychain / Keystore / WebAuthn PRF) | Seals the keys above at rest | Per platform policy |

The printed recovery kit encodes `k_id` and `k_data` (D-015). It can optionally be encrypted under an Argon2id-hardened passphrase.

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

**Strict mode (default, D-012).**
1. The app backend issues the challenge.
2. The device proves in the background (D-026).
3. The backend verifies with the server SDK against a log-consistent root and stores `N` to stop replay.
4. The backend runs its own session from there.

Zaru is never contacted, beyond the client's PIR fetch of a fresh Merkle path.

**Compatibility mode.**
1. The Zaru identity service issues the challenge through OHTTP.
2. It verifies the proof and checks the nullifier.
3. It issues an ES256 compact JWT with `sub = P`, plus a detached ML-DSA-87 signature, valid for 15 minutes.

The issuer sees `P`, `app_id` and the time (D-003). This mode is labelled "classical security only".

**Fetching a Merkle path without revealing the leaf.** Clients fetch their authentication path by PIR over the path table, or download whole tree levels when the tree is small. They check the resulting root against the log.

## Vault

**Write.**
1. Records are encrypted with per-record keys derived from `k_data` (purely symmetric, D-009).
2. Records are padded to size buckets (4 KB, 64 KB, 1 MB, 16 MB).
3. Records are stored at `addr = SHAKE256("addr" ‖ k_coll ‖ seq)`.
4. Each write carries a STARK rate-limit proof: a membership proof plus a per-epoch slot nullifier (E2.4). It proves "a valid user, within quota" without saying which one.
5. A delete reveals a per-record delete preimage, which links only that record.

**Read.** Clients compute their own addresses and fetch them by PIR, so the server learns that *some* record in a shard was read. Reads need no authorization, because ciphertext without keys is useless.

**Query.** Client-side only (D-018).

**Sync (MVP).** Devices walk the deterministic address sequence. Records carry Lamport clocks inside the ciphertext, and the newest write wins per record.

**Sharing (post-MVP, E6.5).** Through PIR-read mailboxes, so the social graph isn't visible.

## Pairing a second device

A Classic McEliece public key doesn't fit in a QR code, so:
1. The new device shows a QR code holding a 32-byte commitment to its ephemeral hybrid public key, a rendezvous address and a short authentication string seed.
2. The keys travel over OHTTP through the rendezvous mailbox.
3. The existing device checks them against the QR commitment, confirms the short authentication string, and sends `k_id` and `k_data` over the hybrid channel.
4. The new device enrolls its own leaf.

No server ever handles account keys.

## Recovery (MVP)

1. The user restores `k_id` and `k_data` from the printed kit on a new device.
2. The client derives every earlier device secret and publishes their revocation tags.
3. It rotates `k_data`, where OP-3 allows, and enrolls the new device.

Losing every device and the kit means the account is lost (D-015).

## Transparency and split-view defense

Every membership root, revocation root, gateway key, OIDC key, policy list and release hash goes into an append-only Merkle log with SLH-DSA-signed heads. Clients:
- keep the last head they verified;
- require consistency proofs;
- refuse to prove against a root they can't link to the head everyone else sees.

From M4, at least two independent witnesses co-sign heads. Without witnesses, a server that shows a single user a unique root could identify that user. Until M4, clients cross-check heads through two separate endpoints, and the red team (E13.4) attacks this directly.

## What each component learns

| Component | Holds | Learns | Can't learn | If fully breached |
|---|---|---|---|---|
| User device (unlocked) | `k_id`, `k_data`, `s_d` | That user's data | Others' data | That user's data (out of scope) |
| OHTTP relay (independent) | Nothing | Client IPs, request times and sizes | Content, which user, which app | Traffic metadata only |
| OHTTP gateway | Gateway private key | Request contents (already end-to-end encrypted) | IPs, identities | Proofs, ciphertext, nullifiers |
| Identity service | Commitments, revocation set, nullifiers, OIDC signing key (compat) | That some member signed in to app X (compat mode only: `P` and the time) | Which member; anything in strict mode | Attacker mints compat tokens for apps that trust compat mode; ciphertext stays sealed |
| Vault store | Padded ciphertext at random addresses | Write volume per epoch | Content, owner, which record is whose | Encrypted blobs only |
| PIR service | Ciphertext tables | Query load per shard | Which record was read | Encrypted blobs only |
| Transparency log | Public roots and keys, SLH-DSA log key | Nothing private | — | Can try split views; detected by consistency checks and witnesses |
| App backend (strict) | Its own users' pseudonyms | Its own users' sign-ins | Users' activity in other apps | That app's data, as today |

## Open protocol problems

These are resolved by ADRs under task E0.9, reviewed by consultants and checked by the formal model, before the code that depends on them is written.

| ID | Problem | Notes and candidate directions |
|---|---|---|
| OP-1 | Revoking a device without linking it to the account | Revocation tags `SHAKE256("rev" ‖ s_d)` plus non-membership in the circuit; `s_d` derived from account keys so the kit can revoke every device |
| OP-2 | Authorizing a new device's enrollment for an existing pseudonym, so a thief holding `k_id` can't enroll new leaves | Account epoch inside the leaf; an existing-device or kit proof required to enroll; possibly pseudonym epochs |
| OP-3 | What a thief who extracted `k_id` can still do, and what rotating `k_data` costs | Define the post-compromise guarantees precisely |
| OP-4 | PIR cost against anonymity set: sharding the store shrinks the set to one shard | Uniform random shard assignment; minimum shard size; cost model per query (E11.1) |
| OP-5 | Anonymous storage quotas and deletion without linking a user's records | Per-epoch write slots; delete preimages; garbage collection by expiry |
| OP-6 | Keccak STARK proving time and memory on mid-range phones and in browser WASM | Benchmark in E2.1; background proving; recursion or splitting if needed |
| OP-7 | Small anonymity set early on | One global tree across tenants; publish set-size metrics; warn developers below a threshold |

## Residual risks

- **Lattice and code cryptanalysis.** A hybrid of two families, SLH-DSA for roots, and rotating suites through the signed policy list.
- **Endpoint compromise.** Malware on an unlocked device sees what the user sees.
- **Traffic analysis.** OHTTP, padding, batching and timing jitter reduce it but can't remove it against a global observer.
- **Side channels.** Constant-time implementations only, verified by red-team timing tests.
- **Web clients.** Code is served by a server; signed bundles (E12.11) come at M4, and web is labelled lower assurance.
- **Compatibility mode.** Its tokens are forgeable under D-004. Apps that need the full guarantee must use strict mode.
