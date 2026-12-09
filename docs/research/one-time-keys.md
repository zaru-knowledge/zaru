# Research: one-time keys — what Zcash throws away, and where Zaru should too

2026-12-09 · Research for hive card HAG-65 (owner note) · Status: **research only, decides nothing**

The owner's note on HAG-65, word for word:

> Note: I believe ZCash does an operation where keys are thrown away and re-issued on certain operations, we could do the same for Zaru and its end users.

(The note was added to the owner's chosen option on HAG-65, "Fresh key per session + vault + optional in-person secret".)

This note says exactly which Zcash keys are single-use and why, maps each to what Zaru already has, and lists where the same idea would add protection that Zaru does not yet design. Zcash is a design reference, not a rule ([ADR-0069]): every candidate below must stand on the binding docs and on approved primitives only (SHAKE256, ML-KEM-1024 with Classic McEliece, SLH-DSA, ML-DSA, AES-256-GCM-SIV, Argon2id). Zcash's own constructions are elliptic-curve based and cannot be copied (D-004, [ADR-0046]); only the structure carries over.

Citations: `[A:n]` is `docs/architecture.md` line n on `main` at `a381b6be5579`; `D-nnn` is a row of `docs/decisions.md`; `[ADR-nnnn]` is a file in `docs/adr/`; `[P:En]` is a task row of `docs/implementation-plan.md`; `[SC §x]` is `docs/research/strict-channel.md`; `[Zn]` is an outside source in §8. Anything not read first-hand is marked **UNVERIFIED**.

## 0. Short answer

- **What Zcash does.** Zcash has no key *rotation*: its protocol spec never uses the word, and a long-term spending key lives until the user moves funds to a new one. What it has is a set of **single-use values made fresh for every operation**: a fresh signing key pair per Sprout transaction, then thrown away [Z1 `sproutnonmalleability`]; a fresh re-randomisation of the spend-authorisation key for every spend, so two spends by one key cannot be linked [Z1 `spendauthsig`]; a fresh ephemeral key for every encrypted note [Z1 `saplingandorchardinband`], [Z2]; many unlinkable addresses from one key, one per payer [Z1 `addressesandkeys`]; and a one-time **nullifier** per note, which retires the note when it is spent and makes a new one in its place [Z1 `nullifierconcept`, `rhoandnullifiers`].
- **What Zaru already has.** Most of that structure is already in Zaru's design, rebuilt on hashes: a fresh two-family key exchange per channel session and per pairing (D-007, [ADR-0036], [SC §B.5]); one-time sign-in nullifiers ([ADR-0034], [ADR-0045]); per-app pseudonyms that cannot be linked (`P = SHAKE256("sub" ‖ k_id ‖ app_id)`, and since [ADR-0047] even separate `k_id` per app install); one-time write slots and per-record delete preimages ([ADR-0035]); fresh random-looking addresses per record.
- **Where Zaru has a real gap.** Every record key and record address is derived from one long-lived `k_data` [A:82], [A:126]. Whoever gets `k_data` once — a stolen unlocked device, a photographed kit, a removed device that was not wiped — reads **every past and every future record**, and links every address. Zcash's per-operation freshness exists to stop exactly this "one leak opens everything" pattern. Three candidates close real holes: **C2** new data keys after a device is removed or compromised (post-compromise protection), **C1** per-record keys that can be truly destroyed (forward protection for deleted records, the "key destruction" delete level of [ADR-0071]), and **C5** one-time receive keys for post-MVP sharing (E6.5).
- **Recommendation (§5).** Ask E0.9 to specify C2 (data-key epochs, under OP-3) and C1 (destroyable per-record keys, under OP-5 and [ADR-0071]) for the MVP; carry C5 into E6.5; drop the rest as already covered. Both MVP candidates collide with the static paper kit (D-015): a key made after the kit is printed is not on the kit. That is the main owner question (§6, Q1).
- **Size (§7).** About 7 to 10 agent-weeks for C1 + C2 through spec, core, sync and red team, plus consultant review; C5 about 3 more, post-MVP.

## 1. What Zcash does, and why

Read first-hand in the protocol specification's TeX source (`zcash/zips`, branch `main` at commit `12f2f0ef2d99`, read 2026-12-09) [Z1] and in ZIPs 32, 212, 316, 320 and 2005 [Z2–Z6]. Sections are cited by the spec's TeX section labels, not PDF section numbers (the version string file was not available, so the spec's version number is **UNVERIFIED**).

| # | Zcash mechanism | What is single-use | Why Zcash does it | Source |
|---|---|---|---|---|
| Z-a | **Sprout JoinSplit signing key** | "an ephemeral JoinSplitSig key pair is generated for each transaction"; its public half is bound into the proofs through `h_sig`, so only the holders of the input notes' keys authorised it | Non-malleability: nobody can lift the proofs into a different transaction | [Z1 `sproutnonmalleability`] |
| Z-b | **Re-randomised spend-authorisation key** (Sapling, Orchard) | "For each Spend description or Action description, the signer chooses a fresh spend authorization randomizer α"; the key `rk` revealed on chain is a re-randomisation of the long-term `ak`, and the signature is over this transaction's hash "so that it cannot be replayed in other transactions" | "To ensure that the validating key cannot be linked to the shielded payment address or spending key from which the note was spent" | [Z1 `spendauthsig`] |
| Z-c | **Per-note ephemeral encryption key** | "each Sapling output note is encrypted by a fresh ephemeral public key" (Sprout shared one per JoinSplit). Since ZIP 212 the ephemeral secret `esk` and the note's commitment randomness come from one fresh random seed `rseed` per note, and the receiver checks `epk` was made from it | Notes reach the recipient on chain with no out-of-band channel; ZIP 212's change is "to avoid an assumption on zk-SNARK soundness for preventing diversified address linkability" | [Z1 `saplingandorchardinband`, `sproutinband`], [Z2] |
| Z-d | **Diversified payment addresses** | One incoming viewing key gives many addresses; "creating as many unlinkable addresses as needed does not increase the cost of scanning". If two payers compare an address, they see it is the same, so a payee "should create a distinct shielded payment address for each payer" | Unlinkability between counterparties | [Z1 `addressesandkeys`], [Z3], [Z4] |
| Z-e | **Nullifiers** | Each note has exactly one nullifier, derived from the holder's nullifier-deriving key and a per-note unique value; spending publishes it, and a transaction that repeats one is invalid. In Orchard the new note's unique value "is obtained from the nullifier of the note spent in that Action", which makes every one unique "without any cryptographic assumption" | Stops double-spends "without revealing which" note was spent; every spend retires a note and issues fresh ones | [Z1 `nullifierconcept`, `rhoandnullifiers`, rationale §Orchard nullifiers] |
| Z-f | **Binding signature key** | Per transaction, derived from the randomness of that transaction's value commitments | Proves the value balance without revealing amounts | [Z1 `abstractsig` note, `saplingbalance`] |
| Z-g | **Ephemeral transparent addresses** (wallet practice) | A shielded-to-TEX payment "unshields the funds to an ephemeral transparent address" first; these "SHOULD NOT be chosen in a way that allows them to be linked between transactions" | Exchanges that accept only transparent-source funds | [Z5] |

**What Zcash does *not* do.**
- **No rotation of long-term keys.** The spec source has no occurrence of "rotat" (searched 2026-12-09). Moving to a new key means spending notes to an address of the new key. Whether wallets do this routinely is **UNVERIFIED**.
- **No protection against a quantum adversary today.** ZIP 2005 (Final) says an adversary who can solve discrete logarithms, "via quantum computers or otherwise", "would be able to steal or forge funds", and that the ZIP "does not by itself make the protocol secure against quantum adversaries" [Z6]. The spec adds optional "quantum spending keys" so that notes can be *recovered* if quantum attacks "become practical" [Z1 `orchardkeycomponents`]. The spec also states that diversified-address unlinkability "depends on the Decisional Diffie–Hellman Problem" [Z1 change history]. So every Zcash mechanism above is exactly as strong as elliptic curves; the D-004 attacker breaks the encryption of Z-c and the unlinkability of Z-b and Z-d. Only Orchard's nullifier is designed so that, for privacy, it "aims to provide defence in depth" by mixing elliptic curves with a Poseidon-based function [Z1 rationale].

**The pattern behind all of it.** Zcash never lets one long-lived key appear twice in public. Every operation shows a fresh value (`rk`, `epk`, a nullifier, an address), computed from the long-term key plus fresh randomness inside a zero-knowledge proof. The owner's "thrown away and re-issued" is best read as that: **long-term secrets stay hidden; each operation uses a one-time derivative; spent things are retired by a one-time tag.** It is a pattern for *unlinkability* and *non-malleability*; it is not, in Zcash, a pattern for forward secrecy, because Zcash keeps every note readable by its long-term viewing key.

## 2. What Zaru already has (no new work needed)

| Zcash idea | Zaru's equivalent | Status |
|---|---|---|
| Z-c fresh ephemeral key per encryption | Fresh ephemeral D-007 exchange per strict-channel session, re-keyed in long sessions, renewals always both families [SC §B.5, D.2 Q2]; fresh ephemeral hybrid key per pairing [ADR-0036], plus a 256-bit QR secret so a recording alone is useless [ADR-0057]; OHTTP's KEM per request (D-014) | Designed; E0.9 specifies |
| Z-b one-time derivative of a long-term key, shown instead of the key | The sign-in proof reveals `R`, `P`, `N`, `app_id`, challenge, never `s_d` or `k_id` [ADR-0034]. STARKs need no separate signature key: the proof itself authorises, so there is no long-term validating key on show to re-randomise. Why Zcash keeps proof and signature apart (for example so a device that cannot make proofs can still sign) was not read for this note and is **UNVERIFIED** | Designed |
| Z-e nullifier: one-time tag, retire on use | Sign-in nullifier `N`, being reshaped toward Zcash's structure so the verifier cannot force a repeat [ADR-0045]; per-epoch write-slot nullifiers [ADR-0035] (E2.4); per-record delete preimage, which "links only that record" [A:130] | Designed; E0.9 and E2.4 |
| Z-d unlinkable addresses per counterparty | Per-app pseudonym `P` [A:81]; since [ADR-0047] a separate account (separate `k_id`) per app install, so apps cannot link a user even by comparing keys. Stronger than Z-d | Decided |
| Fresh unlinkable storage locations | Records at `SHAKE256("addr" ‖ k_coll ‖ seq)` [A:128], read by PIR (D-013) | Designed |
| Retiring device secrets | `s_d` rotates when any device is revoked; revocation tags `SHAKE256("rev" ‖ s_d)` (OP-1) [A:83], [A:186] | Designed under OP-1 |
| Data key rotation after compromise | "`k_data` rotates after device compromise" [A:82]; recovery rotates `k_data` "where OP-3 allows" [A:154] | **Named but not designed**: OP-3 says the guarantees are undefined |

So, of the owner's starting list, the per-session two-family key exchange, renewals with both families, vault-first data and the optional in-person secret cover Z-c on the wire. The gap is **at rest**, not on the wire.

## 3. The gap

`k_data` is a single 256-bit root. Collection keys, per-record keys and record addresses are all derived from it by SHAKE256 [A:82], [A:126], [A:128]. It sits sealed on every device, travels in every pairing, and is printed on the kit [A:86]. Its compromise is:

- **total in time:** every record ever written and every record that will be written under it;
- **total in linkage:** the holder can compute every address of the account, so even records it cannot fetch are attributed;
- **permanent:** the threat model lists "keep access after the owner notices" (T-5) and "use keys already extracted" (T-6) with only "`k_data` rotates after a compromise" as the answer, and OP-3 leaves that undefined ([`docs/threat-model.md`] T-5, T-6, OP-3).

Since [ADR-0047] each app install has its own `k_id`, `k_data` and recovery kit, so all of this, and every candidate below, applies per app account: a leak of one app's `k_data` opens that app's records only, and a re-key or a kit reprint is per app.

A per-record key that is *derived* from `k_data` is not a one-time key in Zcash's sense: it can be re-derived at any time from the root. That is the place where "throw away and re-issue" adds real protection.

## 4. Candidate places

Each candidate: what it is, the threat it closes, its cost, and what it touches in the binding docs. All use SHAKE256, AES-256-GCM-SIV and, where a channel is needed, the D-007 pair; none uses a new primitive.

### C1. Destroyable per-record keys (forward protection for deleted records)

- **What.** Each record gets a fresh random 256-bit key at write time, not one derived from `k_data`. The record key is stored only wrapped (AES-256-GCM-SIV) under a key the client can later erase. Two shapes: (a) a **key-wrapping record** per collection that the client rewrites without the destroyed key; (b) a **puncturable key tree**: a hash tree of keys built from SHAKE256 (a GGM-style tree, symmetric only), where deleting one leaf replaces its ancestors with their other children, so the leaf key can never be recomputed. Shape (b) is a construction on SHAKE256, not a new primitive, but it must follow a published construction with consultant review, never one invented here (CLAUDE.md: never hand-roll). It is a known construction in the forward-secure storage literature; its exact name and best variant are **UNVERIFIED** here and are for the consultants.
- **Threat closed.** A record deleted at the "key destruction" level of [ADR-0071] stays unreadable even if the attacker kept the ciphertext (a malicious or subpoenaed server, a backup, an OHTTP recording) and later gets `k_data` or the device. Today a deleted record whose ciphertext survives is readable by anyone who later gets `k_data`; [ADR-0071] records this in the option text for marker-only deletes ("a future key leak opens deleted records").
- **Cost.** Wrapping metadata per collection (tens of bytes per record, padded into D-013's buckets); each delete rewrites a wrap record or tree path; sync must carry wrap updates in order. [ADR-0071]'s own warning applies: re-writing surviving keys in one burst can link them as one user's, so updates must be spread out and padded.
- **Conflicts.** *D-015 kit:* a fresh random record key is not on the kit. Either the wrap state lives in the vault encrypted under a `k_data`-derived key (then the kit recovers everything *not* destroyed, which is the goal, and destruction is real only once the wrap entry is erased from every copy the attacker can reach, which the server cannot be trusted to do), or the scheme fails recovery. This is the hard part, and exactly why it is a consultant question. *D-013 append-only:* already in conflict for deletes ([ADR-0071], owner-queue E0.6-26 (a)); C1 adds nothing new there. *[ADR-0035] sync* walks a deterministic address sequence; record keys becoming random does not change addresses, which can stay derived. *[ADR-0056]*: a server that withholds the "destroy" update can only make destruction fail to propagate, not reverse it.

### C2. Data-key epochs: new keys after a device is removed or compromised (post-compromise protection)

- **What.** `k_data` becomes a chain of epoch keys. On device revocation, on suspected compromise, after recovery, and optionally on a timer, a remaining device draws **fresh randomness** (not derived from the old key) to make `k_data[e+1]`; all new writes use it; other devices receive it over a channel that does not rest on the key exchange alone (the [ADR-0057] reading of D-009). Old records are re-encrypted lazily, a few at a time, or left under their old epoch if the owner accepts that (Q2). This is the "Zcash sweep" made automatic: new notes go to a new key, the old key is retired.
- **Threat closed.** A thief or a removed device that extracted `k_data[e]` reads nothing written after the re-key (post-compromise security), and, once migration ends, nothing old that it did not already copy. It turns [A:82]'s "rotates after device compromise" into a defined guarantee for OP-3.
- **Cost.** Spec work (epoch identifiers inside records, how devices learn the new epoch, ordering with Lamport clocks [ADR-0035]); re-encryption bandwidth spread over time to avoid the burst link [ADR-0071]; regression-app coverage (D-025). The distribution step is the subtle part: the remaining devices already share `k_data[e]`, which the thief also has, so the new key must reach them under something the thief lacks, such as each device's own `s_d`-derived key or a fresh pairing-style exchange plus a fresh secret. This is a protocol design question for E0.9 and the consultants, not settled here.
- **Conflicts.** *D-015 kit:* the paper kit holds `k_data[0]`; after any re-key it cannot read new records unless the user prints a new kit, or the kit holds a root from which epochs are derived (which the thief also holds, so that defeats the purpose). This is Q1. *[ADR-0062] / F-23:* re-enrollments close together can link devices; data re-keys add one more burst to schedule apart. *[ADR-0033]* already says `k_data` rotates after compromise, so C2 specifies rather than contradicts it. *`k_id` never rotates* ([ADR-0033]); C2 leaves `k_id` alone, so pseudonyms and app-side bans (D-003 (3), [ADR-0051]) are unaffected.

### C3. Re-keying the device secret on device change

- **What.** Already designed: `s_d` derives per device and epoch and rotates when any device is revoked (OP-1, [ADR-0033]).
- **Gap.** None new beyond OP-1, OP-2 and [ADR-0062]. Listed so the owner sees it was checked. *Recommend: no new work.*

### C4. Unlinkable per-app user identifiers, rotating

- **What.** Make `P` rotate per epoch (Zcash Z-d plus periodic renewal), as OP-2 mentions ("possibly pseudonym epochs") [A:187].
- **Threat closed.** A single app could no longer link a user across epochs. But the app is *meant* to know its user (D-003 (2)), and cross-app linking is already impossible with separate `k_id` per app install ([ADR-0047]).
- **Conflicts.** Breaks the stable per-app identity apps rely on and the only ban handle (D-003 (3), [ADR-0051], threat model C-8); `k_id` "never rotates" ([ADR-0033]). *Recommend: no*, except as a developer opt-in that E8.1 could expose later, which would be a UX and API question for the owner.

### C5. One-time receive keys for sharing (post-MVP, E6.5)

- **What.** Sharing to another user (E6.5, PIR mailboxes) must cross a key exchange, because the recipient holds no symmetric key with the sender. Like Zcash Z-c, each shared item uses a fresh encapsulation; *beyond* Zcash, the recipient publishes a batch of **one-time two-family receive keys** and deletes each private half after first use, as messaging apps do with one-time prekeys (Signal's use of this is common knowledge; not re-read for this note, so **UNVERIFIED** here).
- **Threat closed.** An attacker who records a share and later steals the recipient's device cannot open it with the recipient's long-term key, because the one-time private half is gone. Against the D-004 attacker who breaks both families, nothing on the wire helps except an out-of-band secret [SC §B.2]; this candidate closes key *theft*, not a family *break*.
- **Cost.** Key publication and replenishment through PIR-readable mailboxes; Classic McEliece public keys are about 1 MB each [A:51], so a batch is large (D-007 accepts size).
- **Conflicts.** D-009 says a user's *own* data never goes through a KEM alone ([ADR-0057] reading); shared data is by nature another user's, so E6.5 needs its own owner rule. Post-MVP, so no conflict with MVP scope.

### C6. One-time keys on the wire, per write or per request

- **What.** A fresh key per vault write or per request. *Already done*: OHTTP encapsulates afresh per request (D-014); the strict channel has a fresh exchange per session [SC §B.5]; vault records are symmetric (D-009) and do not ride a KEM at all. *Recommend: no new work.*

### Summary table

| | Candidate | Real protection beyond today | Cost | Main conflict | Recommend |
|---|---|---|---|---|---|
| C1 | Destroyable per-record keys | Deleted records stay unreadable after a later `k_data` leak | Medium | D-015 kit, server cannot be made to erase; [ADR-0071] burst link | MVP, via E0.9 (OP-5) |
| C2 | Data-key epochs after revoke or compromise | Thief or removed device reads nothing new; defines OP-3 | Medium–high | D-015 kit must be reprinted; key distribution; [ADR-0062] burst link | MVP, via E0.9 (OP-3) |
| C3 | Device-secret re-key | — (already designed) | — | — | No new work |
| C4 | Rotating per-app pseudonyms | Little; app is meant to know its user | Low | D-003 (3), [ADR-0051], [ADR-0033] | No (maybe a later opt-in) |
| C5 | One-time receive keys for sharing | Shares survive later theft of recipient's device | Medium | Needs a sharing rule beside D-009 | Post-MVP, E6.5 |
| C6 | Per-write or per-request keys | — (already designed) | — | — | No new work |

## 5. Recommendation

1. **Record the mapping in §2** as the answer to "do what Zcash does": Zaru already uses one-time values everywhere Zcash does, rebuilt on hashes, and is stronger than Zcash on two points (cross-app unlinkability by separate accounts, and nothing resting on elliptic curves).
2. **Add C2 to E0.9 under OP-3** as a requirement: a re-key with fresh randomness after device revocation, suspected compromise and recovery; new writes under the new epoch at once; old records migrated lazily with spread-out timing; distribution of the new epoch key that does not rest on the key exchange alone.
3. **Add C1 to E0.9 under OP-5** as the mechanism behind [ADR-0071]'s key-destruction level, with the consultants choosing between a wrap record and a puncturable hash tree.
4. **Carry C5 into E6.5** (post-MVP).
5. **Drop C3, C4, C6** as covered or harmful.

This note proposes no change to `decisions.md`, the ADRs or the plan; items 2 to 4 become E0.9 and E6.5 inputs only if the owner agrees.

## 6. Questions for the owner

Nothing below is decided. Plain version first, then the technical version for E0.9 and the consultants.

### Plain version

**Q1. New keys versus the paper kit.** If Zaru makes new data keys after a phone is lost or removed, the paper recovery kit you printed before no longer opens anything written afterwards. (Each app on a device has its own account and kit, ADR-0047, so this is per app.) What should happen?
- **Ask the user to print a new kit after each re-key (recommended).** A thief with old keys reads nothing new. Cost: the app must prompt the user, and an old kit then recovers only older data.
- **Keep one kit forever; new keys are derived from what is on it.** No reprinting. But anyone holding the old keys can also derive the new ones, so re-keying protects nothing.
- **Do not add new data keys.** Simplest. A thief who copied the keys once reads that user's data forever.

**Q2. Old data after a re-key.** After new keys are made, should older records be re-locked under them?
- **Yes, slowly in the background (recommended).** Eventually even old records need the new key. Done slowly so it is harder for the server to tell the records belong together; spreading lowers that risk, it does not remove it.
- **No; only new records use the new key.** Cheaper. A thief who copied the old keys can still read old records if they get the stored copies.

**Q3. Delete that truly destroys.** For apps that choose "erase everything" deletes (your answer on delete levels, card HAG-49), should Zaru give each record its own key that is destroyed on delete, so a deleted record stays unreadable even if keys leak later?
- **Yes (recommended).** Real erasure. Cost: more bookkeeping per record, and it only works if every copy of the record's key is gone, which Zaru cannot force a misbehaving server to do; the docs would say so.
- **No; delete means a marker and removal only.** Simpler. A later key leak opens deleted records whose stored copies survived.

**Q4. Rotating app identifiers.** Should an app's user identifier change over time? *Recommended: no.* The app is meant to know its user, apps already cannot link users to each other, and a changing identifier would break bans.

### Technical version

**Q1 (D-015, OP-3, stop condition 1).**
- **A (recommended).** Fresh-randomness epochs; the SDK prompts a kit reprint after each epoch change; the kit carries an epoch number; restoring an old kit recovers up to its epoch and says so. *Pro:* real post-compromise security for `k_data`. *Con:* user friction; old kits silently become partial unless the UX is clear; E8.1 must expose the prompt.
- **B.** Epoch keys derived from the kit root. *Pro:* no reprint. *Con:* no protection against anyone holding the root, which is the threat; C2 becomes cosmetic.
- **C.** No `k_data` epochs; [A:82]'s "rotates after device compromise" is struck or left to OP-3. *Pro:* simplest. *Con:* T-5 and T-6 stay open for data.

**Q2.** **A (recommended):** lazy migration with timing spread (also [ADR-0071]'s burst-link warning). **B:** forward-only epochs. *Con of B:* old ciphertext that the attacker cannot fetch today stays readable once fetched, and the attacker can compute its addresses.

**Q3 ([ADR-0071], OP-5).** **A (recommended):** random per-record keys under an erasable wrap (record or puncturable SHAKE256 tree), consultants choose the shape; docs state erasure holds only against copies the client can reach. **B:** no key-level erasure. Interacts with Q1: wrap state lives in the vault, so the kit recovers all records not erased.

**Q4 (D-003 (3), [ADR-0051]).** **A (recommended):** no rotation of `P`. **B:** rotating `P` as a developer opt-in in E8.1 (a UX and API choice for the owner).

**For the consultants (not the owner).** (i) How the new epoch key reaches the other devices when the thief holds the old one (per-device keys from `s_d`, or a fresh two-family exchange plus a fresh secret). (ii) Wrap record versus puncturable tree for C1, and their cost under D-013's padding buckets. (iii) Whether C1 and C2 can share one mechanism.

## 7. Size in agent-weeks

Rough estimates, for planning only; they assume the consultants approve a design without a second round.

| Work | Agent-weeks | Lands in |
|---|---|---|
| C2 spec text and threat note (epochs, distribution, migration, kit epoch) | 1.5–2 | E0.9 ★ |
| C2 core and SDK (`AccountKeys.rotate`, epoch-tagged records, lazy migration, sync) | 2–3 | E3.2 ★, E6.2, E6.4 |
| C1 spec text and choice of shape | 1 | E0.9 ★ |
| C1 implementation and tests | 1.5–2.5 | E6.1 ★, E6.2 |
| Red team for C1 + C2 (3 briefs each, D-024) and regression app (D-025) | 1–1.5 | E13, `apps/regression/` |
| **MVP total (C1 + C2)** | **7–10** | |
| C5 one-time receive keys (post-MVP) | ~3 | E6.5 |

## 8. Sources

Read first-hand on 2026-12-09 unless marked **UNVERIFIED**.

- **[Z1]** Zcash Protocol Specification, TeX source `protocol/protocol.tex`, https://github.com/zcash/zips, branch `main` at `12f2f0ef2d995b878c692744e2cf7e82883a789d` (the build target is the NU7 edition per the folder's README). Sections read by label: `addressesandkeys`, `nullifierconcept`, `orchardkeycomponents` (quantum spending key notes), `sproutnonmalleability`, `spendauthsig`, `rhoandnullifiers`, `sproutinband`, `saplingandorchardinband`, the Orchard nullifier rationale, and the change-history line on diversified-address unlinkability. Version number **UNVERIFIED** (`protocol.ver` returned 404). Quotes in §1 are from the TeX; macro names were expanded by hand.
- **[Z2]** ZIP 212, "Allow Recipient to Derive Ephemeral Secret from Note Plaintext", Final, created 2019-03-31, https://zips.z.cash/zip-0212.
- **[Z3]** ZIP 32, "Shielded Hierarchical Deterministic Wallets", Final, created 2018-05-22, https://zips.z.cash/zip-0032. The per-counterparty advice was not found in the part read; the same advice is in [Z1 `addressesandkeys`].
- **[Z4]** ZIP 316, "Unified Addresses and Unified Viewing Keys", Revision 0 Active, https://zips.z.cash/zip-0316 — aims to "maintain unlinkability between addresses derived from the same UIVK, to the extent possible".
- **[Z5]** ZIP 320, "Defining an Address Type to which funds can only be sent from Transparent Addresses", Active, created 2024-01-12, https://zips.z.cash/zip-0320.
- **[Z6]** ZIP 2005, "Quantum Recoverability", Final, created 2025-03-31, https://zips.z.cash/zip-2005 (the last part of the page was not read).

Repo documents read: `docs/decisions.md`, `docs/architecture.md`, `docs/threat-model.md` (T-5, T-6, C-8, OP-3, F-16, F-23), `docs/research/strict-channel.md`, ADR-0033, 0034, 0035, 0036, 0037, 0045, 0047, 0057, 0062, 0069, 0071.

**UNVERIFIED in this note:** the spec's version number; whether Zcash wallets routinely sweep funds to new keys; the name and best variant of a puncturable hash-tree key store; Signal's one-time prekeys (cited from common knowledge); every agent-week figure (estimates).

[ADR-0033]: ../adr/0033-device-key-hierarchy.md
[ADR-0034]: ../adr/0034-sign-in-design.md
[ADR-0035]: ../adr/0035-vault-design.md
[ADR-0036]: ../adr/0036-pairing-a-second-device.md
[ADR-0045]: ../adr/0045-nullifier-linking-owner-answer.md
[ADR-0046]: ../adr/0046-rsa-and-elliptic-curves-banned-outright.md
[ADR-0047]: ../adr/0047-one-account-per-app-on-each-device.md
[ADR-0051]: ../adr/0051-bans-belong-to-the-app-only.md
[ADR-0056]: ../adr/0056-integrity-rollback-availability-non-goal-for-mvp.md
[ADR-0057]: ../adr/0057-pairing-key-exchange-plus-qr-secret.md
[ADR-0062]: ../adr/0062-joint-re-enrollment-under-op-1.md
[ADR-0069]: ../adr/0069-zcash-is-a-design-reference-not-a-rule.md
[ADR-0071]: ../adr/0071-delete-levels-chosen-by-the-developer.md
