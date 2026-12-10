# Fix report 1: PR #18 (crypto red-team skill names HQC-5, card HAG-18)

Fixes for `1-review.md` (second review, BLOCKED) and `1-redteam.md` (crypto red team 1, FAIL), both merged into `skill-hqc` first. Base stays `d007-hqc-2`. Line numbers are at this fix commit; `C` = `.claude/skills/crypto-redteam/references/checklist.md`, `S` = `references/sources.md`. Facts about HQC v5.1 are taken from the two reports, which opened the specification (SHA-256 `45be0bc1…471b2f`); they were not re-derived.

## Red team

| Finding | Fix | Where |
|---|---|---|
| RT2-1 no independent-randomness item (blocker) | New 4.5: HQC's `seedKEM`, `m`, `salt` drawn from the approved RBG separately from ML-KEM's `d`, `z` and encapsulation randomness, never derived from one another or one shared value; states the F6 attack. New 8.4 points the randomness section at it. | `C:169`, `C:257` |
| RT2-2 1.2 still lists HQC as off-list (blocker) | 1.2 now says HQC-5 is approved as half of the D-007 hybrid, code waiting for the final FIPS 207 and the ADR-0079 checks; Classic McEliece added as "registered id only, not built: D-007". The change-record row that claimed this was fixed is corrected. | `C:19`; `docs/reviews/skill-hqc/0-change.md:25` |
| RT2-3 placeholder HQC half | 3.1: a placeholder, test or no-op HQC half behind the hybrid id (fixed or zero secret, empty ciphertext, no-op call) is a finding; check the stub build flag. 4.4 names the case. | `C:71`, `C:165` |
| RT2-4 pre-final or single-KEM ids | 3.1: code accepting a pre-final HQC id is a finding (11.4). 11.4 now covers ML-DSA-87, Classic McEliece, any pre-final HQC id and any single-KEM id, including test configurations that can reach a release. | `C:71`, `C:317` |
| RT2-5 sampler placement and `u · y` | 3.2 rewritten: which sampler runs where in v5.1, the rejection loop over the secret seed, no rejection loop fed by `m′` or θ, the `u · y` multiply with secret `y`, the decoder; says these are the published attack points, not a complete list (9.1 covers the rest). [HQC-TIMING] now cites IACR ePrint 2021/1485 (title and authors confirmed by the red team) and the spec's reference [24] for the venue; the paper stays UNVERIFIED. | `C:87`; `S:45` |
| RT2-6 canonical encoding | New 3.7: reject non-zero unused bits and wrong lengths as the final standard specifies; compare re-encrypted ciphertexts as full byte strings. | `C:126` |
| RT2-7 decryption-failure bound | New 3.8: the claimed failure rate for the pinned set must meet its level, counted per D-036, under the final FIPS 207. | `C:134` |
| RT2-8 3.6 pre-decides storage | 3.6 now asks seed or expanded "as E0.9 decides", the same on every platform and as the final FIPS 207 specifies; a cache of expanded keys is a stored secret under 10.1 and 10.3. | `C:119` |
| RT2-9 small errors | 3.1 size wording limited to encapsulation keys and ciphertexts, with decapsulation-key format changes named; 4.1 says HQC's key takes the salt and a key hash but not `cPKE`; [MCBITS] kept with a note that no item cites it. | `C:71`, `C:142`; `S:87` |

## Review

| Finding | Fix | Where |
|---|---|---|
| B-1 1.2 off-list | As RT2-2. | `C:19` |
| S-1 3.1 "same sizes" | As RT2-9. | `C:71` |
| S-2 3.2 sampler placement | As RT2-5. | `C:87` |
| S-3 3.6 pinned to v5.1, cache | As RT2-8. | `C:119` |
| S-4 4.1 reason imprecise | As RT2-9: "does not take `cPKE`". | `C:142` |
| S-5 hard rule 3 half gate | Hard rule 3 now names both halves: before FIPS 207 is final, or with a library that has not passed the ADR-0079 checks. | `.claude/skills/crypto-redteam/SKILL.md:50` |
| Nit: `0-change.md:11` lists 3.1–3.5 | Now names 3.6 (PR #16 fix 1) and 3.7, 3.8 (this fix). | `docs/reviews/skill-hqc/0-change.md:11` |

## By class: items that cover ML-KEM but not the whole hybrid

`grep -n -i "kem\|shared secret\|encapsul\|decapsul"` over `C`. §2 is ML-KEM by design and now has an HQC counterpart for each item in §3: input checks (2.1 → 3.7), implicit rejection (2.2 → 3.3), binding (2.3 → 4.1), seeds and randomness (2.4 → 3.6, 4.5), timing (2.5 → 3.2). The one gap was randomness across the two halves, closed by 4.5 and 8.4. 16.1 already names both KEMs. No other item says ML-KEM alone where the hybrid needs both.
