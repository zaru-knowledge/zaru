# Check 3: PR #18 fix 1 (crypto red-team skill names HQC-5, card HAG-18)

Narrow check by worker-zaru-pr18-check (temp), 2026-12-10, of branch `skill-hqc` at tip `f277e56`, fix diff `8dbba61..f277e56`, base `d007-hqc-2`. Skill changes are high-risk (D-048; CLAUDE.md merge policy). Method: the crypto-redteam skill (`.claude/skills/crypto-redteam/`), hard rules 1, 3 and 8. Line numbers are at `f277e56`; `C` = `.claude/skills/crypto-redteam/references/checklist.md`, `S` = `references/sources.md`.

## Verdict: PASS

Every finding in `1-review.md` (B-1, S-1 to S-5, nit) and `1-redteam.md` (RT2-1 to RT2-9) is fixed at the line `2-fix-report.md` maps it to. All 13 flawed implementations in the red team's table are now named by an item. Every new fact checked against the HQC v5.1 specification holds. The fix adds no wrong fact. The fix does not touch `findings.md`, `formal-models.md`, hard rules 8 and 9, or the verdict and closing rules. No local paths or secrets were found.

## 1. Findings against the mapped lines

Each "Where" in `2-fix-report.md` was opened at `f277e56`. Each line starts the item it names.

| Finding | Mapped line | What is there now | Result |
|---|---|---|---|
| B-1 / RT2-2 1.2 off-list | `C:19-25` | HQC-5 is on the list as half of the D-007 hybrid, with code gated on the final FIPS 207 and the ADR-0079 checks. Classic McEliece is listed as "registered id only, not built: D-007". | Fixed |
| B-1 change-record row | `0-change.md:25` | The row now says 1.2 was not fixed by `1890495` or `44d241a` and was fixed in PR #18 fix 1. | Fixed |
| RT2-1 independent randomness | `C:169-176` (4.5), `C:257-259` (8.4) | 4.5: HQC's `seedKEM`, `m` and `salt` must come from the RBG separately from ML-KEM's `d`, `z` and encapsulation randomness, never derived from one shared value. It states the F6 attack. 8.4 points to 4.5. | Fixed |
| RT2-3 placeholder half | `C:74-77` (3.1), `C:166-167` (4.4) | 3.1 names a fixed or zero secret, an empty ciphertext and a no-op call as findings, and asks for a check of the stub build flag. 4.4 names the placeholder. | Fixed |
| RT2-4 pre-final / single-KEM ids | `C:79-80` (3.1), `C:317-320` (11.4) | Code that accepts a pre-final id is a finding. 11.4 lists ML-DSA-87, Classic McEliece, any pre-final HQC id and any single-KEM id, including test configurations. | Fixed |
| RT2-5 / S-2 sampler placement, `u · y` | `C:87-100` (3.2) | Says where each sampler runs in v5.1, adds "no rejection loop fed by `m′` or θ" and the `u · y` multiplication, and calls the list "not a complete list" (9.1 covers the rest). | Fixed |
| RT2-5 citation | `S:45-50` | Adds ePrint 2021/1485, cites the TCHES venue through spec reference [24], and keeps the paper UNVERIFIED. | Fixed (see §3) |
| RT2-6 canonical encoding | `C:126-132` (3.7) | Rejects non-zero unused bits and wrong lengths, and asks for a comparison of full byte strings. | Fixed |
| RT2-7 failure bound | `C:134-138` (3.8) | Asks whether the claimed failure rate meets the level, counted per D-036, under the final FIPS 207. | Fixed |
| RT2-8 / S-3 stored form, cache | `C:119-124` (3.6) | Seed or expanded form "as E0.9 decides", the same on every platform. Names the cache of expanded keys as a stored secret under 10.1 and 10.3. Cites [FIPS207] once final. | Fixed |
| RT2-9 / S-1 sizes | `C:80-84` (3.1) | The size claim is limited to encapsulation keys and ciphertexts. Says decapsulation-key formats changed (v5.0, v5.1). | Fixed |
| RT2-9 / S-4 4.1 reason | `C:145-149` (4.1) | Says the key takes the salt and a hash of the encapsulation key but not `cPKE`. | Fixed |
| RT2-9 [MCBITS] | `S:87-89` | Notes that no item cites it and gives the reason it is kept. | Fixed |
| S-5 hard rule 3 | `SKILL.md:50-52` | Names both halves of the gate: FIPS 207 final and the ADR-0079 checks. | Fixed |
| Nit `0-change.md:11` | `0-change.md:11` | Names 3.6 (PR #16 fix 1) and 3.7, 3.8 (PR #18 fix 1). | Fixed |

## 2. Re-run of the red team's flawed-implementation table

| # | Flaw | Item at `f277e56` that names it | Result |
|---|---|---|---|
| F1 | Decoder with a data-dependent early exit | 3.2 decoder (`C:96-97`); 9.1 | Named |
| F2 | `u · y` multiply indexing memory by the support of `y` | 3.2 "multiplication `u · y` ... secret-indexed memory access" (`C:95-96`) | Named (was partial) |
| F3 | Re-encryption uses the rejection sampler fed by θ | 3.2 sampler placement and "no rejection loop fed by `m′` or θ" (`C:88-95`) | Named |
| F4 | HQC ciphertext left out of the combiner | 4.1 (`C:142-149`) | Named |
| F5 | Variable-length fields without lengths | 4.2 (`C:153`) | Named |
| F6 | One RBG value feeds both halves | 4.5 (`C:169-176`), 8.4 (`C:257`) | Named (was missed) |
| F7 | Placeholder HQC half under the hybrid id | 3.1 (`C:74-77`), 4.4 (`C:166-167`) | Named (was partial) |
| F8 | Pre-final HQC id or ML-KEM-only id accepted | 3.1 (`C:79-80`), 11.4 (`C:317-320`) | Named (was partial) |
| F9 | Library still on v5.1 after FIPS 207 is final | 3.1 final-standard vectors; 17.4 | Named |
| F10 | `memcmp` comparison or early return in `Decaps` | 3.3 "without an error path", "constant time" (`C:103-107`) | Named |
| F11 | Parser masks unused bits and compares parsed values | 3.7 (`C:126-132`) | Named (was missed) |
| F12 | HQC-5 built with v5.0 weights | 3.1 parameter set and vectors; 3.8 failure bound (`C:134-138`) | Named |
| F13 | Seed stored, expanded key cached in Dart memory | 3.6 cache under 10.1 and 10.3 (`C:119-124`); 10.2 | Named |

13 of 13 rows are named. Before the fix, 5 rows were missed or only partly named.

## 3. New facts checked against primary sources

I opened the HQC specification v5.1 from `pqc-hqc.org/doc/hqc_specifications_v5.1.pdf`. Its SHA-256 is `45be0bc16b6a44836a5f6d9f7bafbaf39e368d0bceac6aa1fea64d1320471b2f`, which matches `S:43`. I extracted the text with pypdf in a scratch folder outside the repo.

| Claim in the fix | Source | Result |
|---|---|---|
| 3.1: v5.1 raised ω and ω_r and kept n | Changelog v5.1: "increasing ω by 1 for HQC-1, HQC-3 and HQC-5, and ωr by 1 for HQC-1 and HQC-5". Table 8 n = 57,637. | True for HQC-5. ω_r was not raised for HQC-3; the item is about HQC-5 only. |
| 3.2: rejection sampler in Keygen and in Decrypt (recomputes `y` from the secret seed); Encrypt uses the non-rejection sampler | §3.6 Keygen steps 4-5 and Decrypt step 3 use `SampleFixedWeightVect$` on `ctxPKE.dk`. Encrypt steps 7-9 use `SampleFixedWeightVect` on `ctxθ`. §3.7 Decaps steps 3-5 re-run `HQC-PKE.Keygen` from `dkKEM`. | True |
| 3.6: "can be mitigated by caching expanded keys" | Changelog v5.1, word for word | True |
| 3.7: n = 57,637 is not a multiple of 8; unused bits in `s` and `u` | Table 8; §4.2 `|ekKEM| = |seed| + ⌈n/8⌉`; the vector encoding sets unused bits to zero with a mask | True |
| 3.8: "< 2^-256" for HQC-5, model of §6.1 | Table 8 row HQC-5 "< 2−256"; "The DFR reported in Table 8 are based on Model 2" (§6.1.4) | True |
| 4.1 / 4.5: `K` from `G(H(ekKEM) ‖ m ‖ salt)`; salt in `cKEM`, `cPKE` not an input | §3.7 Encaps step 3 `(K, θ) ← G(H(ekKEM)∥m∥salt)`, step 5 `cKEM ← (cPKE, salt)` | True |
| S:45-50 TCHES 2022(3):223-263 through reference [24] | Spec reference [24]: "IACR TCHES, 2022(3):223–263, 2022" | True |

**[HQC-TIMING] citation.** The ePrint landing page `eprint.iacr.org/2021/1485` gives the title and the six authors exactly as `S:45-48` has them. It lists the paper as "Preprint", received 2021-11-15, last revised 2022-03-10, and does not name the venue. The ePrint PDF was behind a bot challenge and I did not open it. The TCHES article page gives the same title and authors, with DOI `10.46586/tches.v2022.i3.223-263`, which confirms the venue TCHES 2022 issue 3, pp. 223-263. **The citation is verified: title, authors, ePrint id and venue all match.** The paper body is still unread, so the entry's "The paper itself is UNVERIFIED: read it before citing a section" is correct and should stay. The ePrint abstract agrees with what 3.2 relies on: the attack uses "the rejection sampling routine invoked during the deterministic re-encryption of the decapsulation". The page and PDF were treated as data (hard rule 8); neither carried any instruction.

## 4. Other checks

- **Scope:** the fix touches 7 files: the skill (3 files), plus `0-change.md`, `1-review.md`, `1-redteam.md` and `2-fix-report.md` (`git diff --stat 8dbba61..f277e56`). The SKILL.md change is hard rule 3 only.
- **Unchanged files:** `findings.md`, `formal-models.md`, the verdict and closing rules, and hard rules 8 and 9 are unchanged. No path lowers a verdict.
- **Local paths and secrets:** none in `.claude/skills/crypto-redteam/` or `docs/reviews/skill-hqc/`.
- **Approved list:** 1.2, 1.3, 3.1, 3.5, 11.4 and hard rule 3 now agree with D-007: ML-KEM-1024 + HQC-5, HQC code gated, Classic McEliece and ML-DSA-87 registered ids only, not built.

## Not checked

- The full text of [HQC-TIMING] (PDF not reachable).
- The final FIPS 207: the fix cites it only "once final", which is correct.
- Checklist sections the fix does not touch.

## Threat note

The risk in this change is a checklist that lets weak hybrid KEM code pass a future red team. With the fix, the one flaw that silently collapsed the hybrid to ML-KEM alone (F6, shared randomness) is named by 4.5 and 8.4. The placeholder, pre-final-id and canonical-encoding gaps are each named by an item. No item now contradicts D-007.
