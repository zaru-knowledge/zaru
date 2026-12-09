# Research: handing `k_data` to a second device without resting on a KEM

2026-12-09 · Research for owner-queue entry E0.6-16 (finding F-16, hive card HAG-33) · Status: **research only, decides nothing**

The owner's answer to E0.6-16: *"User data should be encrypted everywhere. Investigate more."* This note sets out the exposure, five candidate designs built from approved primitives only, and a decision block. It is not protocol or spec text. Pairing is specified in E0.9 ★ and built in E3.3 ★; both are reviewed by the consultants.

Citations: `[A:n]` is `docs/architecture.md` line n on `main` (commit `55fed50`); `[D:n]` is `docs/decisions.md` line n on `main`; `[TM:n]` is `docs/threat-model.md` and `[OQ:n]` is `docs/owner-queue.md`, both on branch `e0.6-threat-model` (not yet merged); `[P:n]` is `docs/implementation-plan.md` on `main`.

Terms used here:
- **KEM (key encapsulation mechanism):** public-key key exchange. Here, the hybrid of ML-KEM-1024 and Classic McEliece (D-007).
- **QR secret:** a fresh random value shown in the pairing QR code and never sent over a network.
- **Harvest-now-decrypt-later:** recording ciphertext today and decrypting it once the scheme protecting it breaks.
- **Operator:** a malicious or compromised Zaru insider with full access to servers and stored data [A:26].

---

## 1. The exposure today

### 1.1 What the docs say

| Fact | Source |
|---|---|
| A user's own data is encrypted "with symmetric keys only, never through a KEM" | [D:17] (D-009) |
| `k_data` is the root of every collection key, per-record key and record address | [A:82] |
| Records are encrypted with per-record keys derived from `k_data`, "purely symmetric, D-009" | [A:126] |
| Pairing: the existing device "sends `k_id` and `k_data` over the hybrid channel" | [A:145] |
| The new device's hybrid public key travels "over OHTTP through the rendezvous mailbox" | [A:144] |
| The QR code holds a 32-byte commitment to that key, a rendezvous address and a short authentication string seed | [A:143] |
| The D-004 attacker "records all traffic" | [A:25] |
| Lattice and code cryptanalysis is a residual risk | [A:196] |
| OHTTP encapsulation uses HPKE with the same hybrid KEM | [A:44], [D:22] (D-014) |
| The plan builds "KEM-based sealing for channels" next to symmetric record sealing | [P:93] (E1.6) |
| ADR-0009 already notes that the account keys cross the KEM channel at pairing | `e0.6-threat-model:docs/adr/0009-symmetric-encryption.md:28` |
| The threat model lists it as F-16 and under N-3 "record now, decrypt later" | [TM:528], [TM:189] |

### 1.2 What follows (reasoning from the lines above, not stated in any doc)

1. **Every record rests on the KEM, once.** Records are symmetric, but their root key crossed a KEM once at pairing. Whoever opens that one pairing gets `k_data`, and with it every record written under it, past and future, until `k_data` rotates [A:82]. `k_id` comes with it, and with `k_id` every per-app pseudonym [A:81].
2. **Both KEM layers use the same two families.** The pairing channel sits inside OHTTP [A:144], and OHTTP uses the same hybrid KEM [A:44]. Wrapping twice does not add a third family. A break of both ML-KEM and McEliece opens both layers.
3. **The operator does not even need to break OHTTP.** The rendezvous mailbox is a Zaru service, and the OHTTP gateway sees request contents [A:173]. So the operator can keep the inner pairing ciphertext. To get `k_data` it needs only to break the pairing-channel KEM. No doc says how long the mailbox keeps messages or whether it deletes them.
4. **The exposure is account-wide and permanent for that `k_data`.** One recorded pairing is enough. Users who never pair a second device are not exposed this way.
5. **An implementation flaw counts as much as a mathematical break.** A side-channel leak or a bug in either KEM library, or in the combiner, opens the pairing just as a cryptanalytic break would. The red team tests for this (E13.2), but no doc treats the pairing as a place where it would matter more.

### 1.3 What is *not* exposed

- Under D-004 alone (factoring and discrete log), nothing changes: the hybrid KEM is not number theory. The exposure needs D-004 **plus** a future break of *both* KEM families, or a flaw in their implementation.
- The recovery kit is paper and never crosses a network [A:86], [D:23].

---

## 2. Constraints every candidate must meet

From the binding docs:
- Approved primitives only: SHAKE256, the hybrid KEM, SLH-DSA, ML-DSA-87, AES-256-GCM-SIV, Argon2id (D-005 to D-009, D-011). No new primitive, no PAKE built on Diffie-Hellman (D-004).
- No server ever handles account keys [A:148].
- A McEliece public key (about 1 MB) does not fit in a QR code [A:142].
- Pairing must work phone-to-phone and phone-to-web [P:118] (E3.3).

From published work (read first-hand):
- **A low-entropy code cannot replace the KEM.** RFC 9180 (HPKE) §9.5: a PSK (pre-shared key) "MUST have at least 32 bytes of entropy", and the PSK mechanism "is not suitable for use with a low-entropy password": an attacker who knows the KEM shared secret can run a dictionary attack against a recorded ciphertext. A typed six- or eight-character code therefore protects nothing once the KEM is broken. Every design below needs a high-entropy (256-bit) secret, which means a QR code, not a code the user types. https://www.rfc-editor.org/rfc/rfc9180#section-9.5

---

## 3. Candidate designs

In every candidate the QR secret `s` (where used) is 32 bytes from the device's random generator, used once, and erased after pairing. 256 bits leaves 128 bits against Grover's algorithm, the same way D-009 counts [D:17]. Whether 128 bits against a quantum attacker is the right floor is owner-queue entry E0.6-20 [OQ:197].

### Option A: keep the KEM only (status quo)

Pairing stays as [A:143]–[A:146].

- **Attacker at D-004 strength:** gains nothing today. If both KEM families later break, every recorded pairing gives `k_id` and `k_data`. The operator holds the mailbox ciphertext without breaking OHTTP (§1.2, point 3).
- **The user:** scans the QR code and compares the short authentication string, as today.
- **QR code photographed or screen observed:** the QR holds a commitment, an address and a seed [A:143], so a photo alone gives no keys. Whether the short authentication string seed is secret is not stated.
- **Recovery and revocation:** no change.
- **Fit with D-009:** only if D-009 is read as covering records and not the transfer of their root key. The owner's answer ("encrypted everywhere") suggests the owner does not read it that way; the owner has not ruled on that reading.

### Option B: QR secret only, no KEM for the account keys

The new device shows `s` in its QR code. The existing device seals `k_id ‖ k_data` with AES-256-GCM-SIV under `K = SHAKE256("pair" ‖ s ‖ transcript)` and posts the ciphertext to the rendezvous mailbox. No hybrid public key is needed for this step.

- **Attacker at D-004 strength:** a KEM break gives nothing; the pairing rests on symmetric crypto alone, as D-009 reads.
- **The user:** the same scan. The short authentication string may no longer be needed for this step, because no public key can be swapped. That is for the consultants to confirm.
- **QR code photographed or screen observed:** **full account takeover with no cryptanalysis.** Whoever holds `s` and the mailbox ciphertext opens it. The operator holds the ciphertext by default, so photo plus operator is enough. An outside attacker also needs the ciphertext; it reaches the gateway inside OHTTP, which uses the same KEM, so a network recorder without the operator would need a photo plus an OHTTP break.
- **Recovery and revocation:** no change; `s` is short-lived and leaves nothing to revoke.
- **Cost:** removes the 1 MB McEliece key transfer from pairing. It moves all protection onto the screen. Shoulder-surfing, screen recording by other apps, a CCTV camera and screenshots synced to the cloud all become ways to take the account.

### Option C: KEM plus QR secret, mixed by SHAKE256 (both must fall)

Pairing runs as today, and in addition the QR code carries `s`. The key that seals the account keys is `K = SHAKE256("pair" ‖ ss_KEM ‖ s ‖ transcript)`, where `ss_KEM` is the hybrid KEM's combined secret. This is the same shape as HPKE's PSK mode, IKEv2's post-quantum preshared key and WireGuard's optional preshared key (see §4.1).

- **Attacker at D-004 strength:** a later break of both KEM families gives nothing without `s`. A photo of the QR code gives nothing without breaking the KEM. To get `k_data` the attacker needs **both** a KEM break (or flaw) **and** `s`.
- **The user:** the same scan as today. The QR code grows by 32 bytes; it already holds a 32-byte commitment plus an address and a seed [A:143], so this is likely to fit at a scannable size (the exact QR version is UNVERIFIED and for E3.3 to measure).
- **QR code photographed or screen observed:** a photo of the QR code becomes sensitive, but it is not enough on its own: the KEM still protects the transfer. The photo plus a later KEM break (or a flaw in the KEM library) opens the pairing. An attacker who photographs the QR *and* acts as an active man-in-the-middle at pairing time is stopped by the commitment and the short authentication string as today, provided those stay; whether `s` changes their role is for the consultants.
- **Recovery and revocation:** no change.
- **Note:** the QR code already holds a "short authentication string seed" [A:143]. If that seed is high-entropy and never sent, it may already serve as `s`. The docs do not say how long it is or whether it is secret; E0.9 should settle it rather than this note.

### Option D: as C, but the existing device shows the QR code

Same key schedule as C. The direction flips: the **existing** device generates `s` and shows it; the new device scans.

- **Attacker at D-004 strength:** as C.
- **The user:** the new device needs a camera. Phone-to-phone works. Phone-to-web needs a webcam on the computer running the web client, or a fallback. A fallback that types a code would drop to low entropy, which §2 rules out; a fallback would have to be a long word list (for example 24 words, as the printed kit's word list does [P:155]). That is a real usability cost.
- **QR code photographed or screen observed:** as C, but the screen to guard is the trusted device's.
- **Deceptive QR code (F-25, [TM:549], [OQ:266]):** today, a user tricked into scanning an attacker's QR code sends the account to the attacker. With D, the trusted device never scans anything; an attacker must instead get a picture of the trusted device's screen *and* be the device the keys go to. Whether that is a real improvement against phishing is reasoning only, and needs the consultants and the red team (E13.5).
- **Recovery and revocation:** no change.

### Option E: no transfer; the new device restores from the printed kit

Pairing carries no account keys. The new device takes `k_id` and `k_data` from the kit (QR code or word list) [A:86], [P:155], exactly as recovery does [A:152], and then enrolls its own leaf.

- **Attacker at D-004 strength:** nothing crosses a network, so there is nothing to harvest.
- **The user:** fetches the kit every time they add a device, and types a passphrase if the kit has one.
- **QR code photographed or screen observed:** the kit itself becomes the thing seen often. Each use is a chance to photograph or lose it. A kit without a passphrase is the whole account [TM:209]. A kit with one rests on Argon2id against an attacker with unlimited memory, which is open as F-19 [TM:543].
- **Recovery and revocation:** the recovery flow revokes earlier devices and may rotate `k_data` [A:153], [A:154]. Pairing must *not* do that, so E would need a separate "add device from kit" flow. The kit also becomes routine, not a last resort, which works against D-015's framing of it as the backup [D:23].
- **Interaction with OP-2:** whoever holds the kit can already enroll; E makes that the normal path rather than the recovery path.

### Comparison

| | A KEM only | B QR only | C KEM + QR | D as C, reversed | E kit |
|---|---|---|---|---|---|
| Recorded traffic + later break of both KEM families | **account** | nothing | nothing | nothing | nothing |
| Photo of the QR code, nothing else | nothing | nothing* | nothing | nothing | n/a |
| Photo + operator's mailbox copy | nothing | **account** | nothing | nothing | n/a |
| Photo + later KEM break or KEM bug | **account** | **account** | **account** | **account** | n/a |
| Photo or theft of the kit | **account** | **account** | **account** | **account** | **account**, and seen more often |
| Change for the user | none | none | none | new device needs a camera | fetch the kit each time |
| Phone-to-web as today | yes | yes | yes | needs a webcam or a word-list fallback | yes |
| Meets D-009 read as "never through a KEM" | no | yes | yes, if read as "never *only* through a KEM"† | as C | yes |

\* B with a photo alone gives nothing only while the attacker lacks the mailbox ciphertext.
† Whether C satisfies D-009 depends on how the owner reads it. Read strictly ("the key never touches a KEM at all"), only B and E meet it. Read as "a KEM break alone never exposes user data", C and D meet it too. That reading is the owner's to give.

---

## 4. Established in published work, versus this note's reasoning

### 4.1 Read first-hand

- **Mixing a high-entropy preshared key into a public-key exchange so a later break of the public-key part does not expose the session.**
  - RFC 8784 (IKEv2), §1: "assuming that the two end systems share a long secret key, then the resulting exchange is quantum secure"; the secret is "stir[red]" into the key derivation alongside the existing exchange, which is kept. https://www.rfc-editor.org/rfc/rfc8784
  - WireGuard whitepaper, §5.2: peers "might additionally pre-share a single 256-bit symmetric encryption key", described as a hybrid where "if the pre-shared symmetric key is compromised, the Curve25519 keys still provide more than sufficient protection". https://www.wireguard.com/papers/wireguard.pdf
  - Both mix a PSK into a classical (elliptic-curve) exchange. Here the same idea is applied to a post-quantum KEM exchange; the transfer is this note's reasoning, not something those documents claim.
- **HPKE has a PSK mode, and the PSK must be high-entropy.** RFC 9180 §5.1 defines `mode_psk`; §9.5 requires "at least 32 bytes of entropy" and explains the offline dictionary attack on a low-entropy PSK. https://www.rfc-editor.org/rfc/rfc9180

### 4.2 Known but not read for this note (UNVERIFIED)

- That a hash-based combiner of two secrets stays secure if either input is secret (a "dual-PRF" or "KDF combiner" argument), as studied in the KEM-combiner literature (Giacon, Heuer and Poettering, "KEM Combiners", PKC 2018; Bindel et al., "Hybrid Key Encapsulation Mechanisms and Authenticated Key Exchange", PQCrypto 2019). UNVERIFIED: not read for this note. Whether SHAKE256 used this way meets the needed property, and in which model, is a consultant question.
- How shipping products pair devices (for example messaging apps' linked-device QR flows). UNVERIFIED: not read; none is relied on here.
- The data capacity of QR code versions (ISO/IEC 18004). UNVERIFIED; E3.3 should measure the real QR size.

### 4.3 This note's own reasoning (not from any source)

- §1.2 points 1 to 5, and in particular that the operator can keep the mailbox ciphertext without breaking OHTTP.
- Every row of the comparison table.
- That the existing short authentication string seed might serve as `s` (Option C note).
- That reversing the QR direction (Option D) changes the deceptive-QR threat F-25.
- That Option E conflicts with the kit's role under D-015.

---

## 5. Decision for the owner

**Question, in plain language:** When a second device is paired, should the account keys be protected by a secret that never crosses the network (shown in the QR code), so that someone who records the pairing and one day breaks the key-exchange algorithms still gets nothing?

| Option | Pros | Cons |
|---|---|---|
| **A.** KEM only | No change, no extra design | One recorded pairing plus a future break of both KEM families exposes every record; conflicts with "encrypted everywhere" |
| **B.** QR secret only | Purely symmetric, as D-009 reads; drops the 1 MB key from pairing | A photo of the QR code plus the operator's copy of the mailbox gives the whole account with no cryptanalysis |
| **C.** KEM + QR secret, both must fall | A KEM break alone and a photo alone each give nothing; no change for the user; same shape as RFC 8784, HPKE PSK mode and WireGuard's PSK | The QR code becomes sensitive; a photo plus a KEM break still opens it; design and ★ review |
| **D.** As C, the trusted device shows the QR | As C, and may help against the deceptive-QR threat (F-25) | The new device needs a camera; phone-to-web needs a webcam or a long word-list fallback |
| **E.** Restore from the kit | Nothing crosses a network | The kit is used routinely and seen often; needs a separate flow that does not revoke; strains D-015 |

**Recommendation: C**, with D's direction left to E0.9 as a sub-choice tied to F-25. C is the only option where neither a KEM break nor a photo of the QR code on its own is enough, it costs the user nothing, and it follows a pattern with published precedent (§4.1). B trades a far-future mathematical risk for an everyday visual one; E makes the last-resort backup a routine object.

**Owner rulings this needs** (only the owner can give them):
1. Which option.
2. How D-009 is read for key transfer: "never through a KEM at all" (only B and E fit) or "never through a KEM alone" (C and D also fit). If the strict reading stands and C is chosen, D-009's wording needs a change, which is stop condition 3.

**Questions for the consultants (E0.9 ★ review):**
1. Is `SHAKE256("pair" ‖ ss_KEM ‖ s ‖ transcript)` a sound combiner when either input alone is secret, given D-007's existing SHAKE256 combiner? Which transcript fields must go in?
2. Can the existing short authentication string seed [A:143] serve as `s`, or must `s` be separate? Does `s` change what the short authentication string must protect?
3. Is 256 bits for `s` the right length against the D-004 attacker (ties to E0.6-20)?
4. Does reversing the QR direction (D) actually reduce the deceptive-QR risk (F-25), and what fallback for phone-to-web keeps 256 bits?
5. How long may the rendezvous mailbox keep a pairing message, and must it delete it?
6. Distributing a rotated `k_data` to the other devices after a compromise (E3.2, OP-3) raises the same question as pairing. Should the same rule apply there?

**Blocks:** E0.9 (pairing section), E3.3 ★, E1.6 (whether channel sealing takes a PSK input), E13.5 (attack briefs). Nothing here changes `decisions.md` or `architecture.md`; any change goes through the owner and the protected-path process.
