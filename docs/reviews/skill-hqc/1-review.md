# Review 1 (second review): crypto red-team skill names HQC-5 (PR #18, card HAG-18)

Second review by worker-zaru-pr18-review (temp), 2026-12-10, of branch `skill-hqc` at tip `8dbba61` against its base `d007-hqc-2` (`3c004c1`, the merge base). Docs only, five files: `.claude/skills/crypto-redteam/SKILL.md`, `references/checklist.md`, `references/formal-models.md`, `references/sources.md`, `docs/reviews/skill-hqc/0-change.md`. Skill changes are high-risk (HAG-82).

Read: the full diff; D-007 and D-041 as written on `d007-hqc-2` (`docs/decisions.md:15`, `:49`); the architecture crypto table (`docs/architecture.md:45`, `:59`); `docs/research/mceliece-h4-2.md` §4(b); `docs/reviews/d007-hqc/1-redteam.md`. Opened first-hand: the HQC specification v5.1 (2026-11-09) from `pqc-hqc.org/doc/hqc_specifications_v5.1.pdf`, SHA-256 `45be0bc16b6a44836a5f6d9f7bafbaf39e368d0bceac6aa1fea64d1320471b2f` (matches `sources.md:43`); changelog p. 2-3, §3.3 vector sampling, §3.5 concatenated code, §3.6 HQC-PKE, §3.7 HQC-KEM, §4 Tables 8 and 9, reference [24]. NIST CSRC `pubs/fips/207/ipd` and `pubs/fips/207/final` both return 404 today.

Line numbers below are at `8dbba61`.

## Verdict: BLOCKED (one blocker), plus five should-fixes

The approved list, §3 and 4.1 are right against D-007 and the HQC v5.1 specification, and nothing weakens the verdict, closing or untrusted-input rules. But checklist 1.2 still names HQC as off-list and does not name Classic McEliece, so the checklist contradicts itself and D-007, and the change record says the line was fixed when it was not.

## Blocker

- **B-1. Checklist 1.2 still says HQC is off the list.** `.claude/skills/crypto-redteam/references/checklist.md:19-21`: "Is every primitive on the approved list? HQC, FrodoKEM, BIKE, ML-DSA (registered id only, not built: D-008), ... are all off the list." This is unchanged from the base. It contradicts 1.3 (`:25`), §3 (`:66-102`), hard rule 3 (`SKILL.md:47-53`) and D-007 (`docs/decisions.md:15`). A reviewer who runs 1.2 as written would report a correct HQC-5 build as an off-list primitive, and 1.2 does not name Classic McEliece, which D-007 now makes registered-not-built (3.5 covers it, 1.2 should agree). `docs/reviews/skill-hqc/0-change.md:25` claims "`checklist.md:19-21` (1.2) ... HQC on the list ... (`1890495`)"; `git diff 3c004c1 8dbba61` shows no change to these lines. Fix needed: HQC-5 off the off-list (gated per D-007), Classic McEliece added as registered id only, and the change-record row corrected.

## Should-fix

- **S-1. 3.1 overstates "same sizes" across HQC revisions.** `checklist.md:73-75`: "keys and ciphertexts of HQC revisions have the same sizes (v5.1 raised the weights without a size change)". v5.1 raised ω and ωr (changelog p. 2; Table 8) and kept n, so the encapsulation key (7,237 B) and ciphertext (14,421 B) are unchanged from v5.0. But v5.1 also made the 32-byte seed the default decapsulation key (changelog p. 2; Table 9), so decapsulation keys differ in size from v5.0's default, and round-4 versions had different sizes again. The conclusion (length checks cannot tell revisions apart) holds for encapsulation keys and ciphertexts; say that, not "keys", and do not claim it for all revisions.
- **S-2. 3.2 does not say where each sampler runs.** `checklist.md:78-80`. In v5.1 the rejection sampler `SampleFixedWeightVect$` is used in HQC-PKE.Keygen and in HQC-PKE.Decrypt (to recompute y from the secret seed, §3.6 p. 39-40), and so runs inside every HQC-KEM.Decaps; Encrypt, which Decaps re-runs on the attacker's ciphertext, uses the non-rejection `SampleFixedWeightVect` (§3.6 Encrypt steps 7-9). [24] in the spec ([HQC-TIMING]) is the attack on rejection sampling in the re-encryption. The item would be sharper asking: does re-encryption use the non-rejection sampler of the final standard, and is the rejection loop over the secret seed in Keygen/Decrypt free of timing that varies with the secret? The current wording is not wrong, so this is not a blocker.
- **S-3. 3.6 is pinned to v5.1, and misses the cache.** `checklist.md:100-102` states the seed-form key as a fact of "HQC v5.1"; confirmed (§3.7 Keygen step 8, `dkKEM ← seedKEM`; Table 9 |dkKEM| = 32). Like 3.1 and 3.3 it should ask for the form the final FIPS 207 specifies. Also, the specification says the Decaps overhead "can be mitigated by caching expanded keys" (changelog p. 2); 3.6 asks only that the expanded form be wiped after use. Add: a cache of expanded keys is a stored secret and falls under 10.1 (wiped) and 10.3 (sealed at rest) like the seed.
- **S-4. 4.1's reason for the HQC ciphertext input is imprecise.** `checklist.md:109-111`: "HQC's shared key does not take the ciphertext as input". In v5.1, `(K, θ) ← G(H(ekKEM)‖m‖salt)` (§3.7 Encaps step 3) and the salt is part of `cKEM` (step 5), so K takes part of the ciphertext and a hash of the encapsulation key, but not `cPKE`. Say "does not take `cPKE` as input". The conclusion (the combiner's HQC ciphertext input is load-bearing) and the D-007 match (both public keys, both ciphertexts, both shared secrets, fixed order and encoding, own label, hybrid id) are right.
- **S-5. Hard rule 3 states only half of the D-007 gate.** `SKILL.md:50-51`: "HQC code written before FIPS 207 is final is a finding (D-007)". D-007: "written only once FIPS 207 is final and a library passes the ADR-0079 checks". 3.1 (`checklist.md:69-71`) has both halves; the hard rule should too, since agents read the hard rules first.

## Nits

- `0-change.md:11` lists §3 as 3.1-3.5; 3.6 is only named in the fix 1 table (`:26`).

## What was checked, and the result

| Check | Result |
|---|---|
| Approved list vs D-007 on `d007-hqc-2` | Hard rule 3 (`SKILL.md:47-53`), 1.3 (`checklist.md:24-26`), §3.5 (`:96-98`), formal models (`formal-models.md:29`) and the HPKE note (`checklist.md:384`) name ML-KEM-1024 + HQC-5, HQC gated on final FIPS 207, McEliece and ML-DSA-87 registered not built. Matches D-007 and `architecture.md:45`. Exception: 1.2 (B-1); half gate in hard rule 3 (S-5). |
| 3.2 constant-time sampling and decoding | Correct targets: fixed-weight sampling (`SampleFixedWeightVect$` rejection, `SampleFixedWeightVect`), and the decoder is the concatenated duplicated Reed-Muller / shortened Reed-Solomon code (§3.5, `C.Decode` = dRM.Decode then RS.Decode). RS.Decode "does not signal failure" (p. 27). Precision: S-2. |
| 3.3 implicit rejection | Confirmed. §3.7 Decaps steps 12-14: `K̄ ← J(H(ekPKE)‖σ‖cKEM)`, returned if `m′ = ⊥` or `c′KEM ≠ cKEM`; no error path. HHK FO with implicit rejection (§3.7). "v5.0 changed it": changelog v5.0 "fixing the rejection of the scheme ... salted SFO⊥̸m transform ... adding (ekKEM, salt) within K and θ derivation". The claim the change record asked to verify (`0-change.md:16`) holds. |
| 3.4 sizes | Confirmed. Table 9, HQC-5: |ekKEM| 7,237 B, |cKEM| 14,421 B, |dkKEM| 32 B, |K| 32 B. Above a QR code's binary capacity, so "does not fit a QR code" holds. |
| 3.6 seed-form key | Confirmed for v5.1 (§3.7 Keygen step 8; Table 9). S-3. |
| 4.1 vs D-007 combiner | Every D-007 requirement is asked. Reasoning precision: S-4. |
| Sources | [HQC-SPEC]: real, hash matches my download. [HQC-TIMING]: authors, title and venue match the specification's reference [24] ("IACR TCHES, 2022(3):223-263"); marked UNVERIFIED, correct since the paper itself was not opened. [FIPS207]: "not published" matches my CSRC check (both pages 404) and the research note §4(b). [MCE-SPEC] kept with a reason. |
| Verdict, closing and untrusted-input rules | The SKILL.md diff touches only the description trigger words, hard rule 3 and the E13.2 brief bullet. Hard rules 8 and 9, the verdict and closing rules and `references/findings.md` are unchanged. Nothing weakened. |
| Local paths, secrets | None in the diff. |

## Threat note

A wrong checklist misleads every future crypto red team. B-1 cuts both ways: run as written it reports the approved HQC-5 build as off-list, and it is silent on McEliece in the place a reviewer first looks. S-2 to S-4 would let a red team pass an implementation that leaks timing in the seed-side rejection loop, keeps an unwiped cache of expanded keys, or argues the HQC ciphertext input away from the combiner on a misreading of Encaps.
