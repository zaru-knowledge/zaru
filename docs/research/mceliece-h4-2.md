# Research: should D-007 change after the 2026 attacks on Classic McEliece? (H4-2)

2026-12-10 · Research for owner-queue entry H4-2 (hive card HAG-18; the owner chose on card HAG-82 to research it in-house instead of waiting for a consultant) · Status: **research only, decides nothing**

D-007 binds today: "hybrid ML-KEM-1024 + Classic McEliece (mceliece6960119 or 6688128, ISO-standardized June 2026), joined by a SHAKE256 combiner over both shared secrets and ciphertexts", because "Two unrelated math families (lattices, codes), so both must break". Changing it is stop condition 3; this note only prepares the owner's decision.

Citations: `D-nnn` is a row of `docs/decisions.md`; `[ADR-nnnn]` is a file in `docs/adr/`; `[SC §x]` is `docs/research/strict-channel.md`; `[Sn]` is an outside source in §7. Every claim not read first-hand for this note is marked **UNVERIFIED**. "Read first-hand" means the source itself was opened and read on 2026-12-09/10; "read by a fetch helper" means a helper agent read it and quoted it, which is weaker and is said each time.

## 0. Short answer

**In plain words.** New research from August to October 2026 found a shortcut through Classic McEliece's hidden structure. Nobody has broken a real key, and the cost estimates rest on guesses tested only on tiny keys. But if the estimates are right, every McEliece size, including the largest, now costs roughly 2^107 to 2^128 work to attack, far below the "level 5" strength Zaru promises and below even the weakest NIST level. Picking a bigger McEliece size does not help: the biggest standard size costs the same to attack as the one ADR-0079 picked. Germany's security agency (BSI) now says not to use McEliece in new designs.

ML-KEM-1024 is not touched by these attacks, so Zaru's key exchange is still level 5 today as long as ML-KEM holds. What is weakened is the backup: the promise that "both must break".

**Recommendation: replace Classic McEliece with HQC-5 as the second family in D-007, but write the HQC half only once NIST publishes its draft standard (FIPS 207) and a library passes the ADR-0079 checks.** HQC is also built on error-correcting codes (a different family from ML-KEM's lattices), BSI says it is not affected, NIST selected it in March 2025, and its keys are about 7 KB instead of about 1 MB, which makes the owner's "always both on every renewal" choice (HAG-65 Q2, D-041) cheap. The cost: HQC is not yet a published standard, and its libraries are young. This note proposes that the ML-KEM half of E1.2 go ahead on its own schedule (pin no earlier than 2026-12-23, E1.1-9), because it is the same under every option; ADR-0079 says the ML-KEM pin waits on H4-2, so this is for the owner to approve (Q2).

**Technically.** Option (b) in §4: D-007 becomes ML-KEM-1024 + HQC-5 under the same SHAKE256 combiner and one hybrid algorithm id (D-044), with Classic McEliece kept as a registered but unbuilt algorithm id, as D-008 already does for ML-DSA-87. HQC-5 parameters are frozen at the FIPS 207 draft, not at the 2026-11-09 v5.1 specification. If FIPS 207 or a usable library is not ready by a gate the owner sets, the question comes back to the owner (§6, Q3); Zaru does not ship ML-KEM alone without an owner decision, because D-041 says "every renewal uses both families".

*Note, 2026-12-10: on HAG-18 the owner chose "ML-KEM + HQC" (option detail "different math family; wait for its standard (expected 2027)"). D-007 gates the HQC half on the final FIPS 207, not on the draft this note proposes, and pins the hybrid id to the final parameter set. D-007 outranks this note.*

## 1. What the sources say

### 1.1 BSI notes of 29 September 2026 (read first-hand) [S1]

- "Classic McEliece should currently no longer be used in new developments or when planning new cryptographic applications. For key agreement, it is advised to use FrodoKEM, ML-KEM or HQC (once the corresponding standard has been published) in accordance with the recommendations of TR-02102-1."
- On [Wei26] = eprint 2026/1984: "For the parameter sets recommended in TR-02102-1, a complexity of between 2^99 and 2^102 operations for key recovery is stated." On [GIJS26] = eprint 2026/1630: a distinguisher at "between 2^120 and 2^124" and heuristic key recovery at "between 2^140 and 2^148".
- Peer review: "the most recent publications in particular have not yet completed a full peer-review process and require thorough analysis. In particular, it must be examined carefully to what extent the claimed complexity estimates are accurate and the cost model is realistic, for example with regard to memory access costs." And: "So far, the results do not enable a practical attack". And: "further developments and improvements of the results published so far are conceivable and to be expected."
- Scope: the results "relate explicitly only to the McEliece cryptosystem"; FrodoKEM and ML-KEM "are not affected"; "The HQC scheme ... is not affected either, even though, like Classic McEliece, it is based on error-correcting codes."
- Hybrid: BSI's recommendation for McEliece is "limited to hybrid use" with "a classical scheme". D-007 pairs it with ML-KEM, not a classical scheme, so that sentence does not speak to D-007 (as the H4-2 queue entry already said).
- Next step: TR-02102-1 will be revised, "expected to be published in early 2027".
- Which sets: BSI says "the parameter sets recommended in TR-02102-1" and does not list them in the notes. Which sets TR-02102-1 recommends was not checked: **UNVERIFIED**.

### 1.2 eprint 2026/1984, Weis, "Improving GIJS Key Recovery for Classic McEliece" [S2]

- **Version.** The eprint page (read first-hand 2026-12-10) shows "2026-09-11: received", "2026-10-06: last of 5 revisions", "Currently on version 0.5". Category "Attacks and cryptanalysis", "Preprint". BSI's notes are dated 29 September 2026, between v0.3 (25 September) and v0.4 (5 October) as [S3] §5 dates them.
- **BSI's 2^99–2^102 is a different cost model, not an older figure.** [S3] §7 ("Fourth, on the BSI's figure", first-hand) reconciles it with v0.5: the range "coincides with the single-run (b) figures of Table 4, the single-run key recovery costed with GIJS's formulas, which charge two operations per nonzero entry and nothing for memory, for the four parameter sets other than mceliece348864 (2^99.3–2^102.4)". For the same four sets, Weis's own count is lower (2^95.4–2^98.4 operations) and his memory-charged best estimate is higher (2^114.0–2^117.2). [S3] §5 adds that the revision history records changes of at most 0.3 bits to the GIJS-formula figures, so the BSI number is still current under that model.
- **The PDF itself could not be opened** (the host serves a bot check to scripts and to the headless browser). The per-set figures below therefore come from the paper's abstract (first-hand) and from the independent assessment [S3], which reproduces the paper's tables (read first-hand from its HTML). They are not read from the paper's own tables: **UNVERIFIED against the paper itself**.
- **Abstract, first-hand:** generic decoding costs "2^151 to 2^287 bit operations for the five parameter sets"; "we lower the cost of a run to 2^89 to 2^98 bit operations. If every operation is charged for the memory that it addresses, at square-root cost, a run costs 2^107 to 2^117. This is our best estimate"; under the security guide's memory rule "a run costs 2^117 to 2^128, against 2^159 to 2^316 for generic decoding". Key recovery: one method "needs 100 to 1400 runs", the other "needs a single run". "None of this is close to practical, and a run at full size cannot be tested. The costs rest on four heuristic assumptions, which we state and test on small keys." The author recovered a toy TII challenge key (m=8, t=9, n=214).

### 1.3 Per parameter set (Weis v0.5 figures as reproduced in [S3] Table 4; log2)

| | 348864 | 460896 | **6688128** | **6960119** | 8192128 |
|---|---|---|---|---|---|
| NIST target (gates of AES key search) | 143 (cat. 1) | 207 (cat. 3) | 272 (cat. 5) | 272 (cat. 5) | 272 (cat. 5) |
| One run, operations, no memory charge | 89.4 | 95.4 | 98.4 | 97.6 | 98.4 |
| One run, "best estimate" (square-root charge per access) | 107.3 | 114.0 | 117.2 | 116.4 | 117.2 |
| One run, security-guide memory rule | 117.1 | 124.5 | 128.1 | 127.2 | 128.1 |
| Generic decoding, security-guide rule | 158.6 | 201.0 | 278.2 | 279.2 | 315.6 |
| Grover on Prange, logical gates (quantum generic attack) | 101 | 124 | 164 | 164 | 183 |
| Machine time for one run on a mesh at 10^9 steps/s (years) | 7 | 110 | 420 | 300 | 420 |

Read from it:

- **All five sets are affected, 6688128 and 6960119 included.** The two candidate sets in D-007 differ by under one bit (6688128 is slightly higher). ADR-0079's "attack-cost split" note can now be settled at that: under one bit, from [S3].
- **A larger set does not help.** 8192128 costs the same per run as 6688128 (117.2 / 128.1). [S3] §5 (first-hand): "The cost of a run depends on m and t but not on n"; "What raises it is m", about eight bits per unit of m. All three level-5 sets share m = 13, so no standardized set is harder to attack. So option (a), "keep McEliece, larger set", has no standardized set to move to.
- **Larger-m sets: illustrations, not proposals.** Weis sketches binary Goppa sets with n < 2^m and larger m, keeping the t and the generic-decoding cost of today's sets ([S3] §5, first-hand). For the level-5 case (the t of mceliece6688128), a run costs more than the level-5 target in bit operations from m = 34, with a public key of about 7.1 MB (6.8 times today's); with the square-root memory charge, m = 29 suffices, at about 5.1 MB. The 2.5× and 4.3× figures (0.65 MB at m = 19, 2.2 MB at m = 27) are for categories 1 and 3, not level 5. So such a set might reach level 5 against this attack, but only on paper: "Weis presents these sets as illustrations of the scaling and explicitly not as proposals: they extrapolate Assumptions 1 and 4 far beyond the tests, and other attacks at large m were not examined" ([S3] §5). [S3] §7 ("Sixth, on repair") calls them "a new design whose conservatism would have to be re-established", and says this "supports the ordering that the BSI recommends: HQC ... as the code-based component to analyse first, and Classic McEliece, if used at all, as an additional component pending re-evaluation". Adopting one would be a new, unstandardized, unreviewed parameter choice, which CLAUDE.md's "never hand-roll a primitive" rules out in spirit. Weis's paper itself was not read (bot check), so these figures are as [S3] reproduces them.
- **Against the floor.** Every estimate for the level-5 sets is 144 to 174 bits below the level-5 target, and also below the category-1 target (2^143). Key recovery by the first method multiplies by 100–1400 runs (+7 to +10.5 bits), which does not change that.

### 1.4 Quantum cost

[S3] §2.6 (first-hand): "we are not aware of a quantum structural attack competitive with the classical attacks discussed below; Weis knows of no quantum speed-up for the computation that dominates them". So a quantum attacker gets no known extra speed-up on the structural attack; the classical figures above are also the best known quantum figures for it. [S3] §7: for the four larger sets "the run stays below the quantum gate count" of Grover-accelerated generic decoding. Whether quantum algorithms speed up this kind of sparse linear algebra "is open" (its Open Question 4). D-036 counts levels "against the D-004 attacker, quantum attacks included"; under these estimates the structural attack, not Grover, sets McEliece's level.

### 1.5 Is it published, and checked by others?

- **Published as preprints only.** GIJS (eprint 2026/1630, received 2026-08-07, revised 2026-08-27; abstract page read by a fetch helper) and Weis (2026/1984, v0.5) are eprints, not peer-reviewed papers. The abstract of GIJS calls its key recovery "heuristic" (fetch helper).
- **Independent assessment [S3]** (Fernandez, arXiv 2610.31196, submitted 22 Oct 2026; abstract and body read first-hand from the HTML): it finds "the cost model is now the main quantitative uncertainty, with about thirty bits between the cheapest and the most expensive model"; "for the four larger parameter sets every model considered leaves the conditional estimates far below the targeted levels"; "none of this is a demonstrated attack, since the underlying heuristics have been tested only on instances tens of thousands to hundreds of thousands of times smaller than the target". It re-checks the cost studies against their versions and analyses the models; it does not re-run the attack at full size (nobody can). It is itself an arXiv preprint.
- **Other cryptanalysts.** Saarinen (eprint 2026/1778 and 2026/1986) gives his own cost analysis (137.48 for 6688128 in [S3]/[S4]) and recovered the larger toy TII-254 challenge key (m=8, t=12, n=223) [S4]; BSI cites Vedenev (2026/1747) building key recovery on GIJS [S1]. These are independent groups reaching the same direction with different numbers.
- **The designers.** [S4] (read first-hand) says "The Classic McEliece team's only statement (21 August) covers the first version of 2026/1630, before its key-recovery revision and the cost papers", and that Bernstein's later forum posts "are personal": he argues data movement dominates and the drop is "definitely much smaller than the papers claim", but "gives no corrected cost for any set and does not claim that any set meets its category". The team statement and forum posts themselves were not read (classic.mceliece.org refused the fetch): **UNVERIFIED** beyond [S4]'s quotes.
- **Industry tracker.** PQShield's `nist-sigs-zoo` merged a change on 2026-11-10 that "Flags every Classic McEliece parameter set as broken", noting "No key of a Classic McEliece parameter set has been recovered" [S4] (first-hand).

**Reading.** Not a demonstrated break; a credible, independently reproduced *direction* with a ~30-bit model spread that does not reach level 5 under any model. A conservative design should not count McEliece at level 5 any more.

## 2. What this means for D-007 as it stands

- **Level-5 confidentiality still holds while ML-KEM-1024 holds**, provided the SHAKE256 combiner is sound (D-007's design; the combiner's proof is E0.9/E1.2 work, not checked here). These attacks do not touch ML-KEM [S1].
- **"Both must break" is weakened.** If ML-KEM-1024 falls, McEliece no longer backs it up at level 5 but at an estimated 2^107–2^128 (heuristic), possibly more if the data-movement objection holds. D-041's stated limit, "confidential while at least one of ML-KEM-1024 and Classic McEliece holds", stays literally true but promises less than readers will assume.
- **D-036 / D-045.** E0.9 has not yet written the floor; the dispatch for this note names NIST level 5. Under these estimates McEliece alone does not meet level 5, so a developer option "McEliece only" could never be offered (D-045), and McEliece cannot be the component that carries the level-5 claim.
- **Nothing is built yet.** ADR-0079: "no KEM code is written and no KEM crate is added" before H4-2. So changing now costs documents, not code.

## 3. Sizes and speed facts used in the comparison

| Algorithm | Public key | Ciphertext | Secret key | Source |
|---|---|---|---|---|
| ML-KEM-1024 | 1,568 B | 1,568 B | 3,168 B | FIPS 203, **UNVERIFIED** (not re-read for this note) |
| mceliece6688128 | 1,044,992 B | 208 B | 13,932 B | [ADR-0079] (`classic.mceliece.org/impl.html` plus a local build); liboqs page via fetch helper agrees |
| mceliece6960119 | 1,047,319 B | 194 B | 13,948 B | same |
| mceliece8192128 | 1,357,824 B | 208 B | 14,120 B | liboqs page via fetch helper, **UNVERIFIED** first-hand |
| HQC-5 | 7,237 B | 14,421 B | 32 B seed (7,333 B expanded per liboqs, fetch helper) | pqc-hqc.org (first-hand) |
| HQC-3 / HQC-1 | 4,514 / 2,241 B | 8,978 / 4,433 B | 32 B seed | pqc-hqc.org (first-hand) |

Speed:

- **HQC** (pqc-hqc.org, first-hand; desktop, "AVX2 instructions on an Intel Core i7-11850H"): HQC-5 keygen 355 k, encaps 712 k, decaps 1,624 k cycles, i.e. well under 1 ms each on that machine. **Phone figures: none read, UNVERIFIED.** Phones have no AVX2; a portable or NEON build is slower by an unmeasured factor.
- **ML-KEM-1024**: sub-millisecond on phones is widely reported, **UNVERIFIED** for this note.
- **Classic McEliece**: key generation is the slow step (it builds and inverts a large matrix); [SC] already lists "Classic McEliece key generation is slow" as **UNVERIFIED**, and no phone measurement was read for this note either. ADR-0079's benchmark item 4 is where it would be measured.
- **QR codes**: the largest QR code holds 2,953 bytes in binary mode (**UNVERIFIED**, common reference value). So neither McEliece (1 MB) nor HQC-5 (7 KB) fits; ML-KEM-1024 (1.5 KB) would.

## 4. Options

Each option is scored against: the floor (level 5 against the D-004 attacker, D-036), D-044 (one algorithm per job), library maturity, QR pairing E3.3 [ADR-0036], and "always both families on every renewal" (HAG-65 Q2, D-041).

### (a) Keep Classic McEliece, larger set

- **Floor:** no gain from any standardized set. 8192128 is no harder to attack than 6688128 (§1.3).
- **(a+) Larger-m set, not standardized:** Weis's illustrative sets (§1.3) might reach level 5 against this attack with public keys of about 5.1 to 7.1 MB (5 to 7 times today's ~1 MB), but he does not propose them, they extrapolate his assumptions far beyond the tests, other attacks at large m were not examined, and [S3] calls them a new design whose conservatism would have to be re-established. No standard, no library, no review; every renewal would move 5 to 7 MB. Listed so the owner sees the path; not recommended.
- **D-044:** fine (one hybrid id).
- **Libraries:** libmceliece is the designers' code with constant-time tests [ADR-0079]; the Rust crate is idle; liboqs plans to remove McEliece [ADR-0079].
- **E3.3:** unchanged (commitment in the QR code, 1 MB key through the mailbox).
- **Renewal:** every renewal needs a fresh ~1 MB key and slow key generation, unchanged.
- **Verdict:** keeps a second family that no longer reaches level 5 and goes against BSI's advice. Same as option (a') "keep 6688128 as is". The larger-m path (a+) would trade that for an unreviewed, unstandardized design with keys 5 to 7 times larger; [S3] §7 puts HQC first and McEliece "if used at all, as an additional component pending re-evaluation".

### (b) Replace Classic McEliece with HQC-5 (recommended, gated)

- **Floor:** HQC-5 targets NIST level 5 (liboqs, fetch helper; pqc-hqc.org does not state it on its home page). BSI says it is not affected by the McEliece attacks [S1]. Its security rests on decoding random quasi-cyclic codes, a different problem from Goppa-code structure; that it has no comparable structural weakness is the current view, not a proof (**UNVERIFIED** beyond BSI's sentence).
- **Two families kept:** codes (HQC) plus lattices (ML-KEM), so D-007's reason "two unrelated math families" survives with one swap.
- **Standard status:** NIST selected HQC on 2025-03-11 (CSRC news, fetch helper). **Draft FIPS 207 is not published**: the CSRC PQC news page (updated 2026-12-09, fetch helper) lists none, and `csrc.nist.gov/pubs/fips/207/ipd` returns 404 (first-hand, 2026-12-10). NIST's stated plan was a draft after about a year and a final standard in 2027 (news coverage via search, **UNVERIFIED**). The HQC team published a new spec v5.1 dated 2026-11-09 (first-hand, resources page), so details may still move; this note's sizes are from the current home page.
- **Libraries (read by a fetch helper unless said otherwise; none audited):** RustCrypto `hqc-kem` 0.1.0-rc.2 (rc.1 and rc.2 both 2026-12-09, per the crates.io API read first-hand 2026-12-10; still a pre-release), pure Rust, MIT/Apache, described as "HQC-KEM as described in FIPS 207"; liboqs HQC: reference code only, support tier 2, "No branching-on-secrets checked by valgrind? False"; `pqcrypto-hqc` unmaintained (PQClean); `hqcr` "learning project, not production-ready"; libcrux has no HQC. None meets the ADR-0079 bar today. HQC reference code has had timing-attack fixes in the past (**UNVERIFIED** for this note).
- **D-044:** fine; the job "key exchange" keeps one hybrid algorithm id; McEliece stays registered and unbuilt.
- **E3.3:** the mailbox design stays (7 KB does not fit a QR code), but the transfer drops from ~1 MB to ~7 KB, and the 14 KB ciphertext comes back. Pairing gets simpler to make reliable; ADR-0036's reason "~1 MB" would be reworded.
- **Renewal:** "always both" becomes cheap: a fresh HQC-5 key per renewal is ~7 KB plus ~14 KB and fast key generation, against ~1 MB and slow key generation. This removes the cost argument [SC §Q2] gave for one-family renewals.
- **Cost:** a `decisions.md` change (D-007, and D-041's limit wording), ADR-0036 and ADR-0079 rewording, and a new library choice when FIPS 207 is out (a new dependency, so an owner question by CLAUDE.md).
- **Risk:** timing. If FIPS 207 slips past M3, E1.2's second half has nothing standard to wrap.

### (c) ML-KEM-1024 alone

- **Floor:** level 5 while ML-KEM holds; nothing behind it.
- **D-044:** the simplest reading of "one algorithm per job".
- **Libraries:** the most mature (`libcrux-ml-kem` pinned in ADR-0079).
- **E3.3:** the public key (1.5 KB) could even go straight into the QR code.
- **Renewal:** contradicts the owner's HAG-65 Q2 "Always both" and D-041 ("every renewal uses both families"), and D-007's "both must break". It would need the owner to reverse two answers. BSI's notes also stress hybrids "proved its worth" [S1].
- **Verdict:** not recommended; listed because the dispatch asked.

### (d) Other

- **(d1) Keep McEliece and add HQC (three families).** Strongest defence in depth, but three KEMs per exchange, still 1 MB per renewal, and against D-044's simplicity. Not recommended.
- **(d2) FrodoKEM-1344 instead of McEliece.** BSI recommends it [S1], but it is a lattice scheme, the same family as ML-KEM, so "two unrelated families" is lost. Its sizes (~21 KB key and ciphertext) are **UNVERIFIED**. Not recommended.
- **(d3) Keep D-007 unchanged until BSI's TR-02102-1 revision (early 2027) and FIPS 207's draft.** No document churn now; but the only code-based candidate still has to be chosen then, and E1.2 stays blocked. This is the fallback if the owner wants more certainty before touching a binding row; it differs from (b) only in when D-007's text changes.

### Summary

| | Level 5 if ML-KEM breaks | Two families | Standard today | Library today | Pairing transfer | Renewal cost |
|---|---|---|---|---|---|---|
| (a) McEliece, any set | no (est. 2^107–2^128) | yes, weakened | ISO, yes | libmceliece, good | ~1 MB | ~1 MB + slow keygen |
| (a+) McEliece, larger m | on paper only, unreviewed | yes | no | none | ~5–7 MB | ~5–7 MB + slow keygen |
| **(b) HQC-5** | yes, as far as known | yes | no (FIPS 207 draft pending) | young, unaudited | ~7 KB + 14 KB | ~21 KB, fast |
| (c) ML-KEM alone | no | no | yes | best | 1.5 KB | small |
| (d1) all three | yes | three | partly | mixed | ~1 MB | ~1 MB |

## 5. Recommendation

**Plain words.** Swap McEliece for HQC. It keeps the "two different kinds of math" safety net, is the one BSI points to, and makes the frequent key renewals the owner asked for cheap. Do not write the HQC code until NIST's draft standard is out and a library passes our checks; go ahead with the ML-KEM half meanwhile. If HQC is late, the owner decides again; we never quietly ship ML-KEM alone.

**Technical.**

1. Change D-007 to "hybrid ML-KEM-1024 + HQC-5 (as in FIPS 207 once its initial public draft is published), joined by a SHAKE256 combiner over both shared secrets and ciphertexts", keep the rationale "Two unrelated math families (lattices, codes)", and record Classic McEliece as a registered, unbuilt algorithm id (as ML-DSA-87 is in D-008), so it can come back by signed policy if later analysis rehabilitates it (D-044). *(Superseded: D-007 gates on the final FIPS 207; see the note in the summary.)*
2. Update D-041's limit wording to name HQC-5, and ADR-0036 / ADR-0007 / ADR-0079 where they cite "~1 MB" or the McEliece pick.
3. E1.2: build the ML-KEM half and the combiner with known-answer tests on the ADR-0079 schedule; the HQC half waits for (i) the FIPS 207 draft (superseded: the final FIPS 207, per D-007), (ii) a library choice question to the owner (new dependency), with the ADR-0079 checks (constant-time evidence on phones, test vectors from the draft, maintenance).
4. E1.1 benchmarks: replace item 4 (McEliece) with HQC-5 on each phone.
5. Re-check when BSI's TR-02102-1 revision appears (early 2027) and if a team response or a new cost paper appears.

## 6. Questions for the owner

**Q1. Should Zaru swap Classic McEliece for HQC as the second kind of key exchange?** New research says McEliece may be much weaker than promised (not proven, but likely below our level-5 bar at every size). HQC is the code-based option BSI and NIST point to, and it is much smaller. *Recommended: yes, swap (option b).* Other choices: keep McEliece (a); move to a new, larger McEliece size that research only sketches as an illustration (keys 5 to 7 MB, not standardized or reviewed, (a+)); use ML-KEM alone (c); keep all three (d1), or wait until early 2027 before deciding (d3).

**Q2. HQC's official standard is not out yet. Is it all right to wait for NIST's draft before writing the HQC part, while the ML-KEM part goes ahead?** *Recommended: yes.* The alternative is to build now from the 2026-11-09 HQC spec, which may still change.

**Q3. If NIST's HQC draft is not out by a date you choose, what then?** *Recommended: we come back to you at that date; until you answer, nothing ships with only one kind of key exchange.* Please name the date (for example the start of M3 work on pairing, E3.3).

**Q4. Should we keep McEliece "on the shelf" (registered but not built) so it can return later if the research turns in its favour?** *Recommended: yes; it costs only a line in the algorithm list.*

## 7. Sources

- **[S1]** BSI, "Notes on recent developments concerning Classic McEliece", 29 Sep 2026, https://www.bsi.bund.de/SharedDocs/Downloads/EN/BSI/Crypto/Notes_Classic_McEliece.pdf?__blob=publicationFile&v=2 — read first-hand (all four pages), 2026-12-10.
- **[S2]** S. A. Weis, "Improving GIJS Key Recovery for Classic McEliece", eprint 2026/1984, v0.5, https://eprint.iacr.org/2026/1984 — abstract page read first-hand 2026-12-10; PDF not reachable (bot check).
- **[S3]** R. Fernandez, "Structural cryptanalysis of classic McEliece: Assessment of claims, costs and evidence", arXiv 2610.31196v1, 22 Oct 2026, https://arxiv.org/abs/2610.31196 and https://arxiv.org/html/2610.31196v1 — abstract, §2.6, §5 (including "Dependence on the parameters"), §7 (including "Fourth, on the BSI's figure" and "Sixth, on repair"), Open Question 5 and Table 4 read first-hand 2026-12-10.
- **[S4]** PQShield `nist-sigs-zoo` pull request 74, merged 2026-11-10, https://github.com/PQShield/nist-sigs-zoo/pull/74 — read first-hand 2026-12-10.
- **[S5]** HQC team site, https://pqc-hqc.org/ and https://pqc-hqc.org/resources.html — sizes, cycle counts and the "2026-11-09" spec link read first-hand 2026-12-10; the v5.1 PDF itself not read.
- **[S6]** NIST CSRC, PQC news https://csrc.nist.gov/projects/post-quantum-cryptography/news (read by a fetch helper, page "Updated December 09, 2026"); `https://csrc.nist.gov/pubs/fips/207/ipd` returned 404 (first-hand, 2026-12-10).
- **[S7]** liboqs algorithm pages for HQC and Classic McEliece, https://openquantumsafe.org/liboqs/algorithms/kem/hqc.html and https://openquantumsafe.org/liboqs/algorithms/kem/classic_mceliece.html — read by a fetch helper.
- **[S8]** Rust crate pages `hqc-kem`, `pqcrypto-hqc`, `hqcr` on lib.rs, and https://github.com/RustCrypto/KEMs, https://github.com/cryspen/libcrux — read by a fetch helper.
- **[S9]** GIJS, eprint 2026/1630, https://eprint.iacr.org/2026/1630 — abstract page read by a fetch helper.

Not checked first-hand (**UNVERIFIED**): the per-set figures in the Weis paper's own tables (taken from [S3]); which sets TR-02102-1 recommends; the Classic McEliece team's 21 August statement and Bernstein's forum posts (only as quoted in [S4]); FIPS 207 timing beyond the 404 and the CSRC news page; FIPS 203 sizes; QR capacity; all phone speeds; FrodoKEM sizes; HQC's past timing fixes; Weis's larger-m example sets in his own paper (taken from [S3] §5).
