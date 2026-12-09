# Research: higher availability against a withholding or rolling-back server, without losing secrecy

2026-12-09 · Follow-up research for hive card HAG-70, question 1 (owner-queue entry E0.6-37) · Status: **research only, decides nothing**

Builds on [ADR-0056](../adr/0056-integrity-rollback-availability-non-goal-for-mvp.md) (the MVP non-goal), threat model row S-13 and finding F-15, and the red-team finding S8 that raised E0.6-37 (`docs/reviews/e0.6-threat-model/5-red-team-FAIL.md`). It reuses the log, witness and freshness ideas of [`backend-key-vouching.md`](backend-key-vouching.md) instead of re-deriving them. It is not spec text: vault writes and sync are E0.9 ★ part (2), rotation and revocation part (1), both reviewed by the consultants.

Citations: `[D-nnn]` a row of `docs/decisions.md`; `[A:n]` line n of `docs/architecture.md`; `[TM S-n]` a row of `docs/threat-model.md`; `[P:En]` a task row of `docs/implementation-plan.md`; `[BKV §x]` a section of `backend-key-vouching.md`; all on `main` at `a381b6be5579`. `[Sn]` is an outside source in §9. **UNVERIFIED** marks a claim this note did not check against a primary source.

## 0. The question, the owner's answer, and the short answer

The question on card HAG-70 (tasks.json, humanQA, first entry, word for word):

> **Rogue or rolled-back records: is only availability excused?** The MVP (M3) does not promise to stop a server from withholding or rolling back records. Does that also excuse a *secrecy* loss, for example a hidden key rotation that lets a thief keep reading new data?

The owner's answer (humanQA `a`, word for word; no option chosen):

> Do some additional research to determine how to have higher availability with data while maintaining superior privacy and authentication.

**Short answer.**

1. **Secrecy loss through rollback can be made impossible in practice, cheaply, in M3, fully once witnesses cosign the log at M4.** It happens through one path only: a device *uploads* data, or trusts revocation state, while it holds a stale view of the account's key epoch. Close that path with three pieces and every rollback or withholding attack on secrecy becomes an availability attack: (a) every key rotation and revocation leaves an unlinkable marker in Zaru's public, witnessed log (D4); (b) a device uploads only after it has checked a signed log head no older than a set window and found no epoch newer than its own; otherwise it keeps the write in a local queue (D3); (c) two markers for the same epoch, or a marker the device cannot explain, stop uploads and alert the user (D5). Recommended answer to the secrecy question: **availability only is excused; secrecy is not** (§4).
2. **Rollback of ordinary records can be detected, not prevented, in M3** with device high-water marks and hash-chained version vectors inside the ciphertext (D1, D2): a server can then only *fork* a user's devices, never quietly drop or reorder one write. Fork detection across devices needs either an out-of-band comparison or a vault-wide root in the witnessed log (D7, M4).
3. **Availability itself rises most from three later steps:** a local encrypted copy on each device that re-uploads what the server lost (D8, M3 for the local copy), a vault-wide committed root with write receipts (D7, M4), and copies at independent operators, plain or erasure-coded (D9, D10, M4 or later, money and outside contracts). Proofs of retrievability are not recommended: an audit names the records being audited (D11).
4. **Privacy cost:** D1 to D5 and D8 leak nothing new to the server. D4 adds one unlinkable 128-byte log entry per rotation or revocation event; D7 adds nothing per user. D9 and D10 give each extra operator the metadata Zaru already sees.
5. **Size:** the M3 set (D1 to D5, D8 local copy) is about **7 to 11 agent-weeks**, before red team and consultant review; the later set about **17 to 29 agent-weeks** (§6).

## 1. What the server can see today, and why it matters here

Three facts from the docs shape every design below.

- **The server writes blind.** Records sit at `addr = SHAKE256("addr" ‖ k_coll ‖ seq)` [A:128]; writes are anonymous, authorized by a rate-limit proof [A:129]; reads go through PIR [A:132], [D-013]; all traffic goes through OHTTP [D-014]. So the server cannot tell whose record an address is, nor which address a read fetched. It can drop or roll back a *given address*, or everything, or a random share; it cannot aim at one user's records without first linking them. That is a real availability defence, and it holds only while writes stay unlinkable (bursts weaken it: ADR-0071 notes a key-destruction re-write burst can link records). Reasoning from the docs, no outside source.
- **"Newest write wins" trusts the server for "newest".** Sync walks the address sequence and takes the newest Lamport clock per record [A:136]. A server that answers "empty" at `seq = 51` cannot be told from a device that never wrote 51 [TM F-15].
- **Records are authenticated only against outsiders.** AES-256-GCM-SIV under keys from `k_data` [D-009] stops the server forging or altering a record. It does not stop a thief who holds `k_data`: that thief can write records a device will accept, including a forged "rotation" record, if it gets a rate-limit proof (for example from a stolen device's leaf before revocation). Reasoning; this is part of OP-3 [A:188].

## 2. Threats

"Server" includes a malicious Zaru operator or insider and anyone holding Zaru's storage; "relay" is the OHTTP relay [D-014]. "Thief" holds keys extracted from one of the user's devices or the kit [TM T-5, T-6, T-7].

| # | Threat | What the attacker does | Today's defence | Loses availability | Loses secrecy |
|---|---|---|---|---|---|
| R-1 | **Withhold** | Server or relay drops a write, or answers "empty" for an address that holds data | None [TM S-13] | Yes | Only through R-5 |
| R-2 | **Delete** | Server removes ciphertext (or a whole shard) for good | None; ADR-0071 requires a delete marker for honest removal, which a malicious server simply omits | Yes, permanently | No |
| R-3 | **Roll back** | Server serves an older state: hides the newest seq of a record, or restores a record after its delete marker | None | Yes (stale data) | Only through R-5 |
| R-4 | **Fork per user** | Server shows device A's writes to A but not to B, so each device sees a consistent but different history | None. OHTTP and PIR make aiming at one user hard but not impossible (timing, session linking) | Yes | Only through R-5 |
| R-5 | **Hidden key rotation or revocation** | Server withholds the record or log state that tells device B that `k_data` rotated or that a device was revoked; B keeps writing under the old key, which a thief holds, so the thief reads B's new data by PIR (reads need no authorization [A:132]) | None [TM S-13], E0.6-37 | – | **Yes** |
| R-6 | **Forged rotation** | A thief holding `k_data` writes a fake rotation record naming a key the thief chose; devices that accept it encrypt new data to the thief | None (§1, third fact) | – | **Yes** |
| R-7 | **Withheld log head** | Server serves an old transparency-log head so a device misses a new revocation root [D-019], or misses an epoch marker (D4) | Clients keep the last head and require consistency proofs [ADR-0038]; nothing bounds how *old* a head may be | Yes | Through R-5 |

**Finding.** Every secrecy loss in this table runs through one action: a device **uploads under a key epoch, or accepts revocation state, that it cannot show to be current**. R-1 to R-4 alone lose availability. That is why the secrecy question has a cheap answer (§4) even though availability does not.

**Finding (limit).** Against a thief who holds *every* account key, a device that holds only secrets derived from those keys has nothing the thief lacks: `s_d` is derived from the account keys [A:83]. No design can let such a device tell the owner's rotation from the thief's. The best possible is that both are **visible and conflicting** (D5), and that a new key reaches the device only through a channel the thief is not on: re-pairing by QR code today (ADR-0057), or device-own secrets later (D6). Reasoning; MLS states the same goal as post-compromise security [S12].

## 3. Candidate designs

### 3.1 Summary

| # | Design | Stops | Server learns, new | Stage |
|---|---|---|---|---|
| D1 | Device high-water marks | R-3 below what this device has seen | Nothing | M3 |
| D2 | Hash-chained version vectors inside each record | R-1, R-3 of any single write: the server can only fork (R-4) | Nothing | M3 |
| D3 | Freshness floor: upload only on a fresh signed log head | R-5, R-7 beyond a set window | Nothing (every client fetches the same head) | M3 |
| D4 | Unlinkable epoch markers for rotation and revocation in the public log | R-5 (makes rotation impossible to hide) | One unlinkable entry per event | M3 |
| D5 | Rotation authenticated by commitment, conflict alarm | R-6 becomes detectable; R-5 fails closed | Nothing | M3 |
| D6 | Pairwise device secrets to carry a new `k_data` | R-6 for devices the thief did not touch: prevention, not only detection | Nothing | Later (with OP-1, OP-3) |
| D7 | Vault-wide committed root in the witnessed log, with write receipts | R-1, R-3, R-4 provably, for everyone at once | Nothing per user | M4 |
| D8 | Client-held encrypted copies: local copy with re-upload; optional export | R-2 (recovers lost data) | Re-upload is a write; export leaks to the backup host | Local copy M3; export later |
| D9 | Copies at independent operators | R-1, R-2 by one operator | Each operator sees what Zaru sees | M4 or later |
| D10 | Erasure coding across operators | R-2 by up to n−k operators, at less storage than D9 | As D9, per share | Later |
| D11 | Proofs of retrievability | R-2, detected early | **Which records are audited** | Not recommended |

### 3.2 Each design

**D1. Device high-water marks.** Each device keeps, sealed at rest, the highest `seq` and Lamport clock it has seen per collection and the hash of the newest record. It refuses any answer older than that and flags it. *Stops:* rollback below what this device saw. *Does not stop:* withholding writes it never saw. *Cost:* S; a few bytes per collection. *Privacy:* none; local only. *Conflicts:* none known. Precedent: TUF clients refuse metadata with a version lower than the trusted one ("rollback attack") [S6].

**D2. Hash-chained version vectors inside each record.** Inside the ciphertext, each record carries the writing device's index, its own sequence number, the hash of that device's previous record, and a version vector of the newest seq it has seen from every other device. A reader that sees device A claim "my seq 57" while the server serves only up to 50 knows writes are withheld. To hide one write the server must hide everything after it from that reader, for good: a *fork*. This is fork consistency: once forked, two clients never again see each other's later updates without detection [S1], [S2]; SPORC, Depot and FAUST build availability and recovery on top of it [S3], [S4], [S13]. *Stops:* silent loss or reordering of any single write (R-1, R-3); turns them into R-4. *Does not stop:* a clean fork, which needs D7 or an out-of-band check (for example two devices comparing a short head code, as Signal-style safety numbers do, **UNVERIFIED** as a precedent here). *Cost:* M; about 100 bytes per record, inside the 4 KB padding bucket [A:127], so usually no size change (reasoning). Single-user multi-device only; multi-writer sharing (E6.5, M6) needs per-writer keys. *Privacy:* none; everything is inside the ciphertext. *Conflicts:* none; refines E6.4's "newest write wins" [P:E6.4].

**D3. Freshness floor.** A device **uploads** a write, or accepts a revocation answer, only if it holds a signed log head (SLH-DSA [D-008], cosigned by witnesses from M4 [D-019]) whose time is within a window `W` of its own clock and not older than the last head it saw, and that head shows no epoch newer than the device's (D4). Otherwise the write stays in a local encrypted queue and is uploaded, re-encrypted under the current key if needed, once a fresh head arrives. The user keeps working offline; nothing leaves the device under a stale key. This is TUF's timestamp role, "frequently re-signed to limit the amount of time a client can be kept unaware", which defends against indefinite freeze attacks [S6]; [BKV §3.1] already proposes a clock floor from the log head for backend keys. *Stops:* R-5 and R-7 beyond `W`; inside `W` a device may still upload under a key rotated less than `W` ago. A server that refuses fresh heads only delays uploads (availability, excused). *Cost:* S to M; reuses E4.2's head checks. *Privacy:* none new if every client fetches the same head through OHTTP. *Open:* the device clock is not authenticated (network time can be spoofed); taking the larger of the device clock and the last head time limits but does not remove that (reasoning). `W` is owner question Q3.

**D4. Unlinkable epoch markers in the public log.** When a device rotates `k_data` (E3.2) or publishes revocations (E7.2, OP-1), it also appends to the transparency log `tag = SHAKE256-512("epoch" ‖ k_mark ‖ e+1)` with `value = SHAKE256-512("epoch-commit" ‖ k_data(e+1))`, where `k_mark` is a key every device at epoch `e` can derive from the account keys. Devices at epoch `e` compute the next tag and look for it. Because the log is append-only, consistency-checked and, from M4, witnessed [ADR-0038], a rotation cannot be hidden from a device that applies D3; the server's only move is to refuse the append, which the rotating device sees (no inclusion proof) and retries or reports. *Lookup privacy:* a device must not ask for its own tag by name, or the server links its devices. It downloads every new marker since its last head (64 + 64 bytes each); all clients download the same delta, so nothing leaks. At 10,000 events a day that is about 1.3 MB a day (arithmetic on an assumed rate, **UNVERIFIED** as a forecast); PIR over the marker table is the fallback if it grows. *Stops:* R-5. *Limit before M4:* until witnesses cosign heads (M4, [D-019]), ADR-0038 has clients cross-check heads through two separate endpoints, both run by Zaru; a malicious operator controlling both can show one device a split view of the log that omits recent markers. It cannot tell which marker belongs to which account (tags are unlinkable), so it must first single out the device, as in R-4, and the split view is caught once that device sees a head everyone else sees. Reasoning from the docs. *Privacy:* the log shows that *some* account rotated at a time, no more: tags are unlinkable without `k_mark`, and the value hides `k_data` by preimage resistance [D-005]. A thief holding `k_mark` learns that a rotation happened, not the new key. Appending the marker together with revocation tags links them as one event, as recovery already does (F-17, F-23, OP-1). *Cost:* M (spec text, new log entry type in E4.1, client in E3.2 and E4.2). *Conflicts:* D-019 lists what the log carries and per-account markers are not on it: owner question Q2. Key transparency systems already put per-account entries in a public log and have clients monitor their own [S5], [S11].

**D5. Rotation authenticated by commitment; conflict alarm.** A device accepts a new `k_data` only if it hashes to the logged `value` for the next tag (D4), and only when it arrives over a channel the thief is not on (re-pairing by QR code in M3, ADR-0057; D6 later). If the log shows a next-epoch tag the device cannot match, or two entries for the same tag, the device stops uploading, keeps queueing locally, and tells the user "your account keys were changed from another device; re-pair or restore from your kit". *Stops:* R-6 succeeds only against devices that ignore the alarm; a thief's rotation is visible to every honest device. *Does not stop:* a thief triggering the alarm to annoy the owner (denial of service), which is the lockout question already given to E0.9 under OP-3 [ADR-0060]. *Cost:* S, plus a regression-app scenario [D-025]. *Privacy:* none. *Conflicts:* none known.

**D6. Pairwise device secrets to carry a new `k_data` (later).** At pairing, the two devices also agree a pairwise secret that is *not* derived from the account keys (from the same hybrid exchange plus QR secret ADR-0057 already requires). A device that rotates `k_data` wraps the new key for each surviving device under its pairwise secret (AES-256-GCM-SIV, symmetric only [D-009]) and stores the wraps as ordinary vault records. A thief who extracted device C holds C's pairwise secrets but not A–B's, so B gets the new key without re-pairing and the thief cannot read it. This is post-compromise security for devices the thief never touched, the goal MLS names [S12], here with symmetric keys and a handful of devices instead of a tree. *Stops:* R-6 by prevention for untouched devices. *Cost:* L, and ★ (part of OP-1 and OP-3). *Privacy:* none new; wraps are padded records. *Conflicts:* ADR-0057 reads D-009 as "never through a key exchange alone" for pairing only and says "No other flow may cite this reading"; D6's secret is born inside pairing, but whether that counts is the owner's call (Q5 note).

**D7. Vault-wide committed root with write receipts (M4).** The vault service commits the whole store each epoch as a sparse Merkle tree keyed by address and logs only the root, so the log gains one entry per epoch, not per user. A writer gets an inclusion promise at write time over the same OHTTP exchange and later checks inclusion against the logged root; a reader fetches the record and a membership or non-membership proof for its address by PIR, as sign-in already fetches Merkle paths [A:121]. Withholding then needs either a root without the record (the writer's receipt proves misbehaviour) or a fork of the witnessed log (witnesses catch it [S10]). Certificate Transparency works this way: a log promises inclusion and anyone can later check it [S14], and cosigned checkpoints stop split views [S10]; CONIKS uses a Merkle prefix tree for per-user non-membership proofs [S5]. *Stops:* R-1, R-3, R-4, provably and publicly. *Does not stop:* R-2 (deleting a committed record is detected, not undone; pair with D8 or D9). *Cost:* L; a PIR answer must also be checked against the committed root, which is a research area (verifiable PIR, **UNVERIFIED** that a ready post-quantum scheme exists). *Privacy:* nothing per user in the log; receipts travel inside the existing write exchange. *Conflicts:* D-019 does not list a vault root (Q2); D-013 append-only wording already changes under ADR-0071.

**D8. Client-held encrypted copies.** (a) *Local copy:* each device keeps every record it wrote or synced, sealed at rest [D-011]. When D1, D2 or D7 shows a record missing, the device re-uploads the same ciphertext with a fresh rate-limit proof. *Stops:* permanent loss by deletion (R-2) for any record a surviving device holds. *Privacy:* a re-upload shows the server that someone holding that address is active now, which a burst of re-uploads in one session can link (reasoning, as ADR-0071's burst note). Spreading re-uploads over time limits it. *Cost:* M. (b) *Export:* an encrypted, padded archive the user stores with a backup host of their choice. *Privacy:* the host learns size and timing and, if the account is the user's own, that this person uses an app built on Zaru. *Conflicts:* D-015 says the printed kit is "the only backup in the MVP"; whether that covers data archives as well as keys is not stated: owner question Q4.

**D9. Copies at independent operators (M4 or later).** The client writes each record to n stores run by different organizations and reads from whichever answers. *Stops:* withholding or deletion by any one operator. *Privacy:* each operator sees ciphertext, address and timing, the same as Zaru; n operators means n parties holding that metadata. *Cost:* L, plus contracts and money (stop condition 6) and an owner task to find operators. *Conflicts:* D-021 is multi-cloud under one operator, which stops cloud failure, not a malicious Zaru. D-014 needs an OHTTP gateway at each operator. Multi-server PIR across non-colluding replicas would be a change to D-013's single-server choice; not proposed. DepSky stores data across several clouds so that faulty clouds are tolerated [S9].

**D10. Erasure coding across operators (later).** Split each padded ciphertext into n shares, any k of which rebuild it (Reed–Solomon), one share per operator. *Stops:* deletion by up to n−k operators at n/k storage instead of n. *Privacy:* as D9; a share leaks less than a ciphertext, but the ciphertext is already encrypted. *Cost:* M to L on top of D9; reads need k PIR queries. HAIL spreads a file across servers with erasure coding to detect and repair corruption [S8]; DepSky combines erasure coding with several clouds [S9].

**D11. Proofs of retrievability (not recommended).** Sentinel-based proofs [S7] are symmetric and so allowed, but an audit names the records being audited, which links them to one auditor, against D-002. A blind variant that spot-checks random addresses for everyone gives only a population-level health signal. D7 gives the same detection without the leak.

## 4. Recommended answer to the secrecy question

**Recommendation: "No: availability only."** A malicious server or relay may make data unavailable or stale in the MVP; it must never make new data readable by a thief. The research shows this is affordable for M3:

- D3 + D4 + D5 make a hidden rotation or revocation impossible beyond the window `W`, and a thief's rotation visible to every honest device.
- The residual risk is stated, not waived: a device may upload under a key rotated less than `W` ago; before M4, a server that singles out one device can show it a split view of the log without the marker (D4, *Limit before M4*), until witnesses arrive; and against a thief holding every account key, the M3 defence is detection plus re-pairing, with prevention for untouched devices left to D6.
- ADR-0056's non-goal then means exactly what its words say ("withheld, rolled back or lost") and is never cited for secrecy.

The other option on the card ("Yes: both are excused in the MVP") would let a server keep a thief reading a user's new writes after a rotation. Nothing in the research makes that necessary.

## 5. Fit with decisions and ADRs

| Item | Design | Status |
|---|---|---|
| D-019 lists the log's contents | D4 (per-event markers), D7 (vault root) | Not listed; owner question Q2 |
| D-015 "the only backup in the MVP" | D8(b) export | Unclear whether data archives count; Q4 |
| ADR-0057 "No other flow may cite this reading" | D6 | Secret born in pairing; owner's call when D6 comes |
| D-013 append-only, ADR-0071 delete levels | D7, D8 re-upload | Consistent; delete markers must be authenticated under the record key so the server cannot fake or omit them undetected |
| D-021 multi-cloud | D9 | Not a substitute: same operator |
| D-014 OHTTP | D9, D10 | Each operator needs a gateway |
| D-002 | D11 | Conflicts; not recommended |
| ADR-0056 | D1–D5 in M3 | Consistent: the ADR asked E0.9 whether detection is cheap enough; this note's answer is yes for D1–D5 |
| ADR-0060 | D5 alarm | A thief can trigger it; lockout already with E0.9 under OP-3 |
| D-004 to D-009 | All | Only SHAKE256, AES-256-GCM-SIV, SLH-DSA and Merkle trees are used; no new primitive |

## 6. Size

Estimates by this note, not measured. Red team (E13) and consultant review come on top, as for every ★ item.

| Design | Size | Agent-weeks | Lands in |
|---|---|---|---|
| D1 high-water marks | S | 0.5–1 | E6.4 |
| D2 version vectors | M | 1.5–2.5 | E0.9 part (2), E6.2, E6.4 |
| D3 freshness floor and local queue | S–M | 1–2 | E4.2 ★, E6.4 |
| D4 epoch markers | M | 2–3 | E0.9 part (1), E4.1, E3.2 ★, E7.2 ★ |
| D5 commitment check and alarm | S | 0.5–1 | E3.2 ★, regression app |
| D8(a) local copy and re-upload | M | 1.5–2 | E6.2, E6.4 |
| **M3 set** | | **7–11** | |
| D6 pairwise device secrets | L | 4–6 | E0.9 (OP-1, OP-3), E3.3 ★ |
| D7 vault root and receipts | L | 6–10 | E4.x, E6.1 ★, E6.3 |
| D8(b) export | M | 1.5–2 | E8.x |
| D9 independent operators | L | 3–6, plus an owner task and contracts | E15.x |
| D10 erasure coding | M–L | 2.5–5 | after D9 |
| **Later set** | | **17–29** | |

## 7. Owner questions

Nothing below is decided. Plain version first, then the technical version for E0.9 and the consultants.

**Plain version**

Q1. **Rolled-back records: is only availability excused?** The research found a cheap way to stop a server from keeping a thief reading new data: every key change leaves an anonymous mark in Zaru's public log, and a device only uploads after checking that log is recent.
- **Availability only (recommended):** a server can delay or hide data but never make new data readable by a thief. About 7 to 11 agent-weeks in the MVP. After a key change, the user's other devices hold their new writes on the device until they are re-paired (in the MVP). Before independent log witnesses (M4), a server that singles out one device could still hide a key change from it for a while.
- **Both excused in the MVP:** no added work; after a key change, a server can keep a thief reading new data until the user re-pairs every device.

Q2. **May Zaru's public log carry anonymous marks of key changes, and later one fingerprint of the whole vault?** The decisions list what the log carries; these are not on it. Each mark shows only that *some* account changed keys at some time.
- **Yes, both (recommended):** makes hidden key changes and, later, hidden deletions provable.
- **Key-change marks only:** the MVP pieces work; vault-wide proof waits.
- **No:** a device can only detect rollback of what it has itself seen.

Q3. **How old may a log check be before a device stops uploading?** Writes are kept on the device meanwhile, not lost.
- **15 minutes, developer may set shorter (recommended):** small exposure window; uploads wait when offline.
- **24 hours:** fewer checks; a thief may read up to a day of new writes after a key change.
- **Developer chooses within a ceiling you set.**

Q4. **May an app offer users an encrypted copy of their data stored where they choose (for example their own cloud drive)?** Your decision says the printed kit is the only backup in the MVP; that may mean keys only.
- **Not in the MVP (recommended):** each device's own encrypted copy covers lost records; revisit later.
- **Yes, as a developer option:** more resilient; the backup host learns size and that the person uses the app.

Q5. **Plan copies at independent storage operators after launch?** Protects against Zaru itself losing or hiding data; needs outside organizations, contracts and money, each approved by you separately.
- **Plan it for after M4 (recommended):** no cost now.
- **Not planned.**

**Technical version**

- **Q1 (E0.6-37).** A: availability only; E0.9 specifies D3 + D4 + D5 under OP-3 for M3, residual risk `W`, the pre-M4 split view (D4) and the all-keys thief stated; until D6, devices other than the rotating one re-pair after a rotation; D1, D2, D8(a) also in M3. B: secrecy effects excused in the MVP, stated as a limit of G5 after compromise. Recommendation A (§4).
- **Q2 (D-019 contents).** A: D4 markers in M3 and a D7 vault root at M4 join the log's listed contents; the D-019 wording change is the owner's to approve (stop condition 3). B: D4 only. C: neither; D1, D2 only. Recommendation A.
- **Q3 (freshness window `W`).** A: `W` = 15 minutes default, developer may lower it; upload fails closed into a local queue. B: 24 hours. C: developer-set with an owner ceiling. Recommendation A; the value is a starting point for E0.9, not a measured optimum (**UNVERIFIED** as to battery and traffic cost).
- **Q4 (D-015 and data archives).** A: no export in M3; D8(a) only. B: D8(b) as a developer option, padded archive, labelled leak. Recommendation A.
- **Q5 (D9, D10).** A: plan independent operators after M4 as a future owner task. B: not planned. Recommendation A. Note for later: D6 relies on a pairing secret; whether ADR-0057's "no other flow may cite this reading" allows it comes back to the owner when D6 is designed.

## 8. What this note does not do

It edits no decision, ADR or plan row; it designs no wire format; it picks no parameters beyond the starting values put to the owner. Sizes are estimates.

## 9. Sources

Checked first-hand on 2026-12-09 by a citation-check subagent of this note (primary PDF or spec opened, quote found in the text) unless marked **UNVERIFIED**. Quotes are word for word.

- **[S1]** J. Li, M. Krohn, D. Mazières, D. Shasha, "Secure Untrusted Data Repository (SUNDR)", OSDI 2004. https://pdos.csail.mit.edu/archive/6.824-2004/papers/li:sundr.pdf — "once a malicious server has 'forked' the state of the file system, it can never again allow deceived users to see any evidence of each other's on-line activity."
- **[S2]** D. Mazières, D. Shasha, "Building secure file systems out of Byzantine storage", PODC 2002, DOI 10.1145/571825.571840. https://www.scs.stanford.edu/~dm/home/papers/mazieres:sundr-podc.ps.gz — "we define a notion of data integrity called fork consistency in which, if the server delays just one user from seeing even a single change by another, the two users will never again see one another's changes".
- **[S3]** A. J. Feldman, W. P. Zeller, M. J. Freedman, E. W. Felten, "SPORC: Group Collaboration using Untrusted Cloud Resources", OSDI 2010. https://www.usenix.org/legacy/events/osdi10/tech/full_papers/Feldman.pdf — fork* consistency "prevents a misbehaving server from equivocating about the order of operations unless it is willing to fork clients into disjoint sets"; "SPORC can automatically recover from such malicious forks".
- **[S4]** P. Mahajan, S. Setty, S. Lee, A. Clement, L. Alvisi, M. Dahlin, M. Walfish, "Depot: Cloud storage with minimal trust", OSDI 2010. https://www.usenix.org/legacy/events/osdi10/tech/full_papers/Mahajan.pdf — "FJC is a slight weakening of causal consistency that can be both safe and live despite faulty nodes."; "Depot can tolerate faults and maintain good availability, latency, overhead, and staleness even when significant faults occur."
- **[S5]** M. S. Melara, A. Blankstein, J. Bonneau, E. W. Felten, M. J. Freedman, "CONIKS: Bringing Key Transparency to End Users", USENIX Security 2015. https://files.usenix.org/s3fs-public/cdn/sec15-paper-melara.pdf — "CONIKS allows clients to efficiently monitor their own bindings and quickly detect equivocation with high probability." That CONIKS uses a Merkle prefix tree for non-membership proofs is from memory: **UNVERIFIED** here.
- **[S6]** The Update Framework Specification, version 1.0.37, last modified 8 October 2026. https://theupdateframework.github.io/specification/latest/ — Indefinite freeze attacks: "An attacker cannot respond to client requests with the same, outdated metadata without the client being aware of the problem."; rollback attacks: "An attacker cannot trick clients into installing software that is older than that which the client previously knew to be available."; the timestamp role "is frequently re-signed to limit the amount of time a client can be kept unaware of interference with obtaining updates." (The spec says "frequently re-signed", not "short expiry".)
- **[S7]** A. Juels, B. S. Kaliski Jr., "PORs: Proofs of Retrievability for Large Files", ACM CCS 2007, DOI 10.1145/1315245.1315317. https://www.arijuels.com/wp-content/uploads/2013/09/JK07.pdf — "our POR protocol encrypts F and randomly embeds a set of randomly-valued check blocks called sentinels." (The ePrint copy is withdrawn; cite the CCS version.)
- **[S8]** K. D. Bowers, A. Juels, A. Oprea, "HAIL: A High-Availability and Integrity Layer for Cloud Storage", ACM CCS 2009. https://khoury.northeastern.edu/home/alina/papers/HAIL.pdf — "a distributed cryptographic system that allows a set of servers to prove to a client that a stored file is intact and retrievable."; "HAIL cryptographically verifies and reactively reallocates file shares."
- **[S9]** A. Bessani, M. Correia, B. Quaresma, F. André, P. Sousa, "DepSky: Dependable and Secure Storage in a Cloud-of-Clouds", EuroSys 2011, DOI 10.1145/1966445.1966449. https://www.dpss.inesc-id.pt/~mpc/pubs/eurosys219-bessani.pdf — "a storage cloud-of-clouds that overcomes the limitations of individual clouds by using an efficient set of Byzantine quorum system protocols, cryptography, secret sharing, erasure codes"; tolerates clouds "at most f of which can be faulty". Title and authors from the Crossref record.
- **[S10]** C2SP, *Transparency Log Cosignatures* (tlog-cosignature, editor's copy) and *tlog-witness*. https://github.com/C2SP/C2SP/blob/main/tlog-cosignature.md — "Log clients can verify a quorum of cosignatures to prevent split-view attacks before trusting an inclusion proof."; tlog-witness: "Witnesses verify that the checkpoint is consistent with their previously recorded state of the log".
- **[S11]** B. McMillion, *Key Transparency Architecture*, draft-ietf-keytrans-architecture-13, 3 December 2026. https://www.ietf.org/archive/id/draft-ietf-keytrans-architecture-13.txt — "Label owners need to be able to monitor their label for as long as they own it."; "This provides ample opportunity for users to detect when a fork has been presented, but is not in itself sufficient for detection." An Internet-Draft, not a standard.
- **[S12]** RFC 9420, *The Messaging Layer Security (MLS) Protocol*, July 2023. https://www.rfc-editor.org/rfc/rfc9420.html — §16.6: "Post-compromise security means that messages are secure even if a group member was compromised at some point in the past." MLS's usual ciphersuites use elliptic curves (banned here); cited for the goal only.
- **[S13]** C. Cachin, I. Keidar, A. Shraer, "Fail-Aware Untrusted Storage", DSN 2009, DOI 10.1109/DSN.2009.5270299 (journal version SIAM J. Computing 2011). https://csaws.cs.technion.ac.il/~shralex/faust-dsn09.pdf — "it requires the service to be linearizable and wait-free when the provider is correct, and to be causally consistent when the provider is faulty."; it must "alert clients of Byzantine server faults whenever the execution is not consistent."
- **[S14]** RFC 9162, *Certificate Transparency Version 2.0*, December 2021. https://www.rfc-editor.org/rfc/rfc9162.html — names the problem of a log "that shows different, inconsistent views of itself to different clients" and leaves the fix "outside the scope of this document". §4: "An SCT is the log's promise to append to its Merkle Tree an entry for the accepted submission", to be kept "within a fixed amount of time known as the Maximum Merge Delay (MMD)" (checked first-hand by the light review).
- Reed–Solomon codes for D10 and verifiable PIR for D7: not looked up for this note: **UNVERIFIED**.
