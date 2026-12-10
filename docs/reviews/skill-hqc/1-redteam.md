# Crypto red-team skill, HQC change (PR #18): red team 1

- **Change:** PR #18, branch `skill-hqc`, tip `8dbba61`, base `d007-hqc-2`.
  Files: `.claude/skills/crypto-redteam/SKILL.md`,
  `references/checklist.md`, `references/formal-models.md`,
  `references/sources.md`. Line numbers below are at `8dbba61`.
- **Brief (from the dispatch):** find any way this change lets weak HQC or
  hybrid code pass a future crypto red team that uses the skill: missing
  checks (decoder timing, rejection sampling, seed handling, combiner
  binding, id pinning, downgrade to one KEM), wording that permits pre-final
  HQC code, wrong sizes or parameters, a path that weakens the verdict, and
  the closing and untrusted-input rules. Test the changed checklist against
  hypothetical HQC implementations with known flaws.
- **Method:** attack list written from the diff and the skill text first;
  the change record (`0-change.md`) read only after it. Sources opened
  first-hand are listed at the end with versions and hashes.
- **Covered:** the whole diff; checklist §1.2, §1.3, §2.4, §3, §4, §8, §9,
  §10, §11, §16.1, §17.3, §17.4 as they bear on HQC and the hybrid;
  `findings.md` verdict and closing rules; SKILL.md hard rules 3 and 8.
- **Not covered (outside the brief):** checklist §5–§7, §12–§15, which this
  change does not touch.

## 1. Test: the changed checklist against flawed HQC implementations

Each row is a hypothetical HQC or hybrid implementation with one known flaw,
and the item a reviewer following the checklist at `8dbba61` would hit.
"Caught" means an item names the flaw; "partial" means only a generic item
reaches it, or the wording points the reviewer elsewhere; "missed" means no
item asks the question.

| # | Flawed implementation | Item that should catch it | Result |
|---|---|---|---|
| F1 | Reed-Muller or Reed-Solomon decoder with a data-dependent early exit (error-position search stops at the last error) | 3.2 names "the decoder (the concatenated Reed-Muller and Reed-Solomon code)"; 9.1 | Caught |
| F2 | `HQC-PKE.Decrypt` computes `u · y` with a sparse-dense multiply that indexes memory by the secret support of `y` (cache timing) | 3.2 does not name the multiplication and says published attacks "target exactly these"; only 9.1 ("secret-dependent ... indexes") reaches it | Partial (RT2-5) |
| F3 | `Encrypt` (so also the re-encryption inside `Decaps`) uses the rejection sampler `SampleFixedWeightVect$` for `r1, r2, e`, fed by θ, which depends on `m′` | 3.2 "the rejection loops" | Caught, but 3.2 does not say which sampler the standard puts where (RT2-5) |
| F4 | Combiner `SHAKE256(label ‖ id ‖ ss_ML ‖ ss_HQC ‖ ct_ML ‖ pk_ML ‖ pk_HQC)`: HQC ciphertext left out | 4.1 asks for both ciphertexts and says the HQC ciphertext input is load-bearing | Caught |
| F5 | Combiner concatenates variable-length fields without lengths | 4.2 | Caught |
| F6 | Wrapper draws one 32-byte value `r` from the RBG and uses it as ML-KEM's encapsulation randomness and, through SHAKE256, as HQC's `m` and `salt` | none: 2.4 covers ML-KEM's own randomness only; §3 has no randomness item; §8 covers source, fork replay and failure; 4.4 is satisfied (both families run) | **Missed (RT2-1)** |
| F7 | Before FIPS 207 is final, the HQC half is a placeholder that returns a fixed shared secret and an empty ciphertext under the hybrid id | 3.1 asks about "HQC code written before FIPS 207"; a stub is arguably not HQC code. 4.4 "any path that falls back to one" may be read to cover it; no item names a placeholder KEM, and the CLAUDE.md "Stubs never reach production" rule is not in the checklist | Partial (RT2-3) |
| F8 | Negotiation accepts an id for a pre-final HQC revision (for example v5.1) or an ML-KEM-only id as valid | 3.1 says a pre-final version "is a different id" but not that accepting it is a finding; 11.4 names only ML-DSA-87; 3.5 names only McEliece | Partial (RT2-4) |
| F9 | After FIPS 207 is final, a library still on v5.1 with v5.1 vectors, labelled HQC-5 | 3.1 (vectors from the final standard), 17.4 | Caught |
| F10 | `Decaps` compares `c′` with `c` by `memcmp`, or returns early when the decoder fails | 3.3 | Caught |
| F11 | Parser masks the unused high bits of `u` (n = 57,637 is not a multiple of 8) and compares parsed vectors, so two byte strings decapsulate to the same key | no HQC encoding item (ML-KEM has 2.1); 17.3 covers sizes, not canonical form | Missed (RT2-6) |
| F12 | HQC-5 built with v5.0 weights (DFR analysis superseded in v5.1) | 3.1 parameter set and vectors | Caught; but no item asks for the decryption-failure bound itself (RT2-7) |
| F13 | Seed-form `dkKEM` stored, expanded key cached in Dart memory between decapsulations | 3.6, 10.1, 10.2 | Caught; 3.6's wording pre-decides the stored form (RT2-8) |

Five of thirteen flaws are not named by any HQC or hybrid item. F6 is the
serious one: it reduces the hybrid to ML-KEM alone and nothing in the
checklist asks about it.

## 2. Findings

### RT2-1: No item asks whether the two KEM halves draw independent randomness

- Severity: weakness (blocker)
- Where: `references/checklist.md:55-58` (2.4, ML-KEM only), `:66-102`
  (§3 has no randomness item), `:127-128` (4.4), `:195-207` (§8).
- Guarantee at stake: D-007 ("Two unrelated math families ..., so both must
  break"), D-041 ("confidential while at least one of ML-KEM-1024 and HQC-5
  holds").
- Attacker: a network attacker who records the handshake and later breaks
  ML-KEM-1024 (threat-model §5, the D-004 attacker).
- Attack (flaw F6):
  1. The wrapper passes explicit randomness to both libraries (ADR-0079
     line 81: libcrux `encapsulate(pk, randomness)` takes `[u8; N]`; the
     HQC library will take `m` and `salt` the same way, [HQC-5.1] §3.7
     Encaps steps 1–2). It draws one value `r` and feeds ML-KEM `r` and
     HQC `m, salt = SHAKE256(r)`.
  2. The attacker breaks ML-KEM for this ciphertext and recovers its
     encapsulation randomness.
  3. HQC's key is `K = G(H(ekKEM) ‖ m ‖ salt)` ([HQC-5.1] §3.7 Encaps
     step 3). `ekKEM` is public; the attacker recomputes `m, salt` from
     `r` and so `K`.
- Result: the hybrid key falls when ML-KEM alone falls. The same holds for
  HQC's `seedKEM` and ML-KEM's `(d, z)` if both come from one value whose
  recovery from one half's break is possible.
- Why the checklist misses it: 2.4 asks that ML-KEM's randomness be "never
  reused" (across uses of ML-KEM), §3 has no randomness question at all,
  §8 checks the source, fork replay and failure, and 4.4 is met because
  both families run.
- Evidence: argument only.
- Sources: [HQC-5.1] §3.7; ADR-0079 (wrapper owns randomness).
- Closed by: re-check by a red-team agent at the fix commit.
- Fix options: add an item under §3 or §4: HQC's `seedKEM`, `m` and `salt`
  come from the approved RBG (8.1), are drawn separately from ML-KEM's
  `d`, `z` and encapsulation randomness, and are never derived from one
  another or from a shared value.

### RT2-2: Checklist 1.2 still lists HQC as off-list; RT-8 is not fully folded

- Severity: weakness (blocker)
- Where: `references/checklist.md:19-22`.
- Text: "HQC, FrodoKEM, BIKE, ML-DSA (registered id only, not built: D-008),
  SHA-2, HKDF, HMAC-SHA-256, ChaCha20-Poly1305 and X25519 are all off the
  list."
- Problem: this contradicts 1.3 (`:25`), §3, SKILL.md hard rule 3
  (`SKILL.md:47-51`) and D-007. It also omits Classic McEliece, which is
  now off the list (D-007), so a reviewer working from 1.2 does not flag
  McEliece code there. The change record claims 1.2 is fixed ("HQC on the
  list", fix 1 table, row `checklist.md:19-21`); the tip shows it is not.
  This is the line PR #16 red team RT-8 named.
- Result: the merge-gate tool gives two opposite answers on whether HQC is
  approved; a reviewer can cite either.
- Closed by: re-check at the fix commit.
- Fix options: remove HQC from 1.2's list, add Classic McEliece with
  "(registered id only, not built: D-007)".

### RT2-3: No item names a placeholder or no-op HQC half

- Severity: weakness (should-fix)
- Where: `references/checklist.md:68-76` (3.1), `:127-128` (4.4).
- Attack (flaw F7): while FIPS 207 is not final (it is not, see Sources),
  the pressure is to ship the ML-KEM half with a stand-in HQC half under the
  hybrid id. The combiner then runs over a constant HQC secret; every
  renewal "uses both families" by id. 3.1's "HQC code written before FIPS
  207" can be read not to cover a stub; 4.4 asks about a "path that falls
  back to one", which a reviewer may read as negotiation only.
- Result: ML-KEM-only security behind a hybrid id (D-007 "nothing ships with
  only one key exchange"; CLAUDE.md "Stubs never reach production").
- Closed by: re-check at the fix commit.
- Fix options: in 3.1 or 4.4, name the case: a placeholder, test or
  no-op KEM behind the hybrid id, a fixed or zero shared secret, or an
  empty HQC ciphertext, is a finding; check the build flag that excludes
  stubs.

### RT2-4: Accepting a pre-final HQC id or an ML-KEM-only id is not named as a finding

- Severity: weakness (should-fix)
- Where: `references/checklist.md:73-75` (3.1), `:96-98` (3.5),
  `:265-266` (11.4).
- Problem: 3.1 says "Any pre-final HQC version is a different id (D-007)"
  but not that code accepting that id is a finding. 11.4 still names only
  ML-DSA-87; 3.5 names only McEliece. PR #16 red team mapped RT-2 to 11.4
  ("McEliece; any ML-KEM-only id"); 11.4 was not updated.
- Attack (flaw F8): a client keeps a pre-final HQC id or an ML-KEM-only id
  in its accept list "for testing"; a network attacker steers negotiation
  to it. 11.3 asks about forcing "one family only" but not about a
  pre-final HQC id that is still two families.
- Closed by: re-check at the fix commit.
- Fix options: extend 11.4 to "registered but unbuilt or non-final ids
  (ML-DSA-87, Classic McEliece, any pre-final HQC id, any single-KEM id)".

### RT2-5: 3.2 reads as a complete list and leaves out the secret multiplication; it does not say which sampler belongs where

- Severity: note (should-fix)
- Where: `references/checklist.md:78-82`.
- Problem 1 (flaw F2): "Published timing attacks on HQC target exactly
  these" suggests sampling, rejection loops and the decoder are the whole
  surface. `HQC-PKE.Decrypt` computes `u · y` with the secret sparse `y`
  ([HQC-5.1] §3.6 Decrypt step 5), and the [HQC-TIMING] abstract lists
  earlier leaks in the ciphertext check and the PRF of the FO transform as
  well as the decoder. Only 9.1 reaches the multiplication.
- Problem 2 (flaw F3): [HQC-5.1] uses the rejection sampler
  `SampleFixedWeightVect$` in Keygen and in Decrypt (to recompute `y`), and
  the non-rejection `SampleFixedWeightVect` in Encrypt (§3.6, Encrypt steps
  7–9; changelog v4.0 and v5.0). The [HQC-TIMING] attack uses a rejection
  sampler seeded with ciphertext-dependent data during decapsulation (its
  abstract). With the seed-form `dkKEM` (3.6), every Decaps re-runs Keygen
  (§3.7 Decaps step 5), so the rejection sampler runs on every
  decapsulation, from the secret seed. 3.2 should tell the reviewer to
  check each sampler against the final standard and that no rejection loop
  is fed by `m′` or θ.
- Also: [HQC-TIMING] is marked UNVERIFIED (`sources.md:45-48`). I opened
  IACR ePrint 2021/1485: title and six authors match. The ePrint page does
  not state the TCHES venue; I did not confirm "TCHES 2022(3)".
- Closed by: re-check at the fix commit.

### RT2-6: No HQC input-encoding item (the counterpart of ML-KEM 2.1)

- Severity: note (should-fix)
- Where: §3 (`references/checklist.md:66-102`); compare 2.1 (`:39-41`).
- Problem (flaw F11): `|ekKEM| = |seed| + ⌈n/8⌉` and `|cKEM| = ⌈n/8⌉ +
  ⌈n1n′2/8⌉ + |salt|` ([HQC-5.1] §4.2), with n = 57,637 for HQC-5
  (Table 8), so the last byte of `s` and of `u` carries unused bits. A
  parser that masks them and a re-encryption check on parsed values accept
  several byte strings as one ciphertext, with the same `K` (which takes
  `salt` but not `cPKE`, §3.7 Encaps step 3). The combiner binds the bytes,
  so the hybrid key differs; replay and transcript checks keyed on
  ciphertext bytes do not. No item asks.
- Closed by: re-check at the fix commit.
- Fix options: add to §3: reject non-canonical keys and ciphertexts (unused
  bits not zero, wrong length) as the final standard specifies, and compare
  re-encrypted ciphertexts as full byte strings.

### RT2-7: No item asks for HQC's decryption-failure bound

- Severity: note (should-fix)
- Where: §3; 1.3 (`references/checklist.md:24-31`).
- Problem: HQC-KEM's chosen-ciphertext security rests on the decoding
  failure rate. [HQC-5.1] Table 8 gives "< 2−256" for HQC-5 under "Model 2"
  (§6.1), and v5.1 changed the weights because of a new DFR analysis
  (changelog v5.1). The skill asks for the parameter set and its level but
  not whether the DFR claimed for the pinned set meets the level, counted
  as D-036 requires.
- Closed by: re-check at the fix commit.

### RT2-8: 3.6 pre-decides the stored form and conflicts with the spec's caching note

- Severity: note (should-fix)
- Where: `references/checklist.md:100-102`.
- Problem: "Is the seed form what is stored on every platform" treats the
  seed form as required. No D-row or ADR settles it (PR #16 red team RT-10
  sent it to E0.9); 2.4 asks the neutral question for ML-KEM. [HQC-5.1]
  makes the seed the default and says the Decaps overhead "can be mitigated
  by caching expanded keys" (changelog v5.1); 3.6's "is the expanded form
  wiped after use" makes caching a finding without saying so.
  3.6 also cites only v5.1; the final standard may differ.
- Fix options: ask "seed or expanded, the same on every platform, as E0.9
  decides", cite [FIPS207] once final, and say how a cached expanded key
  is held (10.1–10.3).

### RT2-9: Small factual errors in the new text

- Severity: note
- `checklist.md:73-75`: "keys and ciphertexts of HQC revisions have the
  same sizes (v5.1 raised the weights without a size change)". The weights
  part is right ([HQC-5.1] changelog v5.1, Table 8), but the decapsulation
  key changed format in v5.0 and again in v5.1 (seed-only default), so not
  every key has kept its size; v5.0 also cut `K` and θ from 40 to 32 bytes.
  The conclusion (lengths cannot tell versions apart) still stands for
  `ekKEM` and `cKEM`; the wording should say so.
- `checklist.md:109-111`: "HQC's shared key does not take the ciphertext as
  input". `salt` is part of `cKEM` and is an input to `K` ([HQC-5.1] §3.7
  Encaps steps 3, 5); `cPKE` is not. The conclusion (the HQC ciphertext
  input to the combiner is load-bearing) holds.
- `sources.md:85`: [MCBITS] is no longer cited by any checklist item.

### Checked and found right

- 3.4 sizes: 7,237 B `ekKEM`, 14,421 B `cKEM` ([HQC-5.1] Table 9).
- 3.3: v5.0 changed rejection ("fixing the rejection of the scheme",
  changelog v5.0); the rejection key is `J(H(ekPKE) ‖ σ ‖ cKEM)` (§3.7
  Decaps step 12).
- 3.6: v5.1 makes `dkKEM = seedKEM`, 32 B (changelog v5.1; Table 9).
- [HQC-SPEC] hash: the PDF I fetched has the SHA-256 in `sources.md:43`.
- [FIPS207] status: `csrc.nist.gov/pubs/fips/207/ipd` and `.../final`
  both return 404 (2026-12-10).
- 4.1 now asks for both public keys, both ciphertexts, fixed order and
  encoding, label and hybrid id, matching D-007.
- 16.1: [HQC-5.1] defines no `AuthEncap`/`AuthDecap`.
- Verdict and closing paths: `findings.md` is unchanged. Pre-final HQC code
  contradicts D-007, so under its severity rules it is a break, not a note;
  no new path lowers a verdict. Hard rule 8 (fetched material is data)
  covers the newly cited HQC PDF; its recorded hash lets the next reader
  detect a swapped file.

## 3. Verdict

**FAIL.** Two open weaknesses that block: RT2-1 (no check that the two
halves use independent randomness; flaw F6 collapses the hybrid to ML-KEM
and passes every item) and RT2-2 (1.2 still says HQC is off-list and omits
McEliece; the RT-8 fold claimed in the change record is incomplete).
Should-fix: RT2-3, RT2-4, RT2-5, RT2-6, RT2-7, RT2-8. Note: RT2-9.

| Finding | State | Closed by |
|---|---|---|
| RT2-1 | open | re-check at the fix commit |
| RT2-2 | open | re-check at the fix commit |
| RT2-3 | open | re-check at the fix commit |
| RT2-4 | open | re-check at the fix commit |
| RT2-5 | open | re-check at the fix commit |
| RT2-6 | open | re-check at the fix commit |
| RT2-7 | open | re-check at the fix commit |
| RT2-8 | open | re-check at the fix commit |
| RT2-9 | open | re-check at the fix commit |

## Sources opened

- [HQC-5.1] HQC team, *Hamming Quasi-Cyclic (HQC)*, version 5.1
  (2026/11/09), `pqc-hqc.org/doc/hqc_specifications_v5.1.pdf`, SHA-256
  `45be0bc16b6a44836a5f6d9f7bafbaf39e368d0bceac6aa1fea64d1320471b2f`
  (matches `sources.md:43`). Read: changelog (v4.0 to v5.1), §3.6
  HQC-PKE Encrypt and Decrypt, §3.7 HQC-KEM, §4 Tables 8 and 9. Text
  extracted with pypdf 7.3.1 (wheel SHA-256 checked against PyPI) in a
  scratch folder outside the repo.
- [HQC-TIMING] IACR ePrint 2021/1485, landing page and abstract: title and
  authors as in `sources.md:45-47`; venue not confirmed there.
- NIST CSRC, `pubs/fips/207/ipd` and `pubs/fips/207/final`: HTTP 404 on
  2026-12-10.
- In-repo at `8dbba61`: `docs/decisions.md` D-007, D-041; ADR-0079 (lines
  46-47, 81); `docs/research/mceliece-h4-2.md` §0, §4(b);
  `docs/reviews/d007-hqc/1-redteam.md` (RT-2, RT-8, RT-10 mapping).
