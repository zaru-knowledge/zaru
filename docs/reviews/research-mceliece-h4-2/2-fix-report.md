# Fix report 2: research-mceliece-h4-2

Answers review 1 (`1-review.md`, FAIL at bdcbd92). Line numbers below refer to `docs/research/mceliece-h4-2.md` after this fix. Sources were re-read first-hand on 2026-12-10: arXiv 2610.31196v1 HTML (§5 "Dependence on the parameters" and version history, §7 "Fourth, on the BSI's figure" and "Sixth, on repair", Open Question 5, Table 4) and the crates.io API for `hqc-kem`. Weis's paper (eprint 2026/1984) still serves a bot check to scripts, so its own tables were not read; the note says so where it uses them.

The branch first merged `origin/main` (secure CI, PR #4), so the shared hooks ran on these commits.

| Finding | Fix | Line(s) |
|---|---|---|
| **B1** BSI figure called "an earlier version" | Sentence removed. The dates stay as dates (BSI 29 Sep falls between v0.3 and v0.4, per [S3] §5). New bullet quotes [S3] §7: BSI's 2^99–2^102 is the v0.5 single-run (b) figure with GIJS's formulas (two operations per nonzero entry, memory free) for the four larger sets, 2^99.3–2^102.4; Weis's own count is lower (2^95.4–2^98.4) and his memory-charged best estimate higher (2^114.0–2^117.2). Adds [S3] §5: GIJS-formula figures moved at most 0.3 bits across versions. | 33–34 |
| **B2** "nobody has proposed or analysed" a larger set | §1.3: the reason marked UNVERIFIED is now first-hand ([S3] §5: run cost depends on m and t, not n; about 8 bits per unit of m), and the marker is dropped. New bullet describes Weis's larger-m sets (n < 2^m): at the level-5 t, more than the level-5 target from m = 34 at ~7.1 MB (6.8×), or m = 29 at ~5.1 MB with the square-root memory charge; the 2.5× and 4.3× sets are categories 1 and 3. So they might reach level 5 against this attack, on paper. Quotes [S3]: Weis presents them "explicitly not as proposals", they extrapolate Assumptions 1 and 4, other attacks at large m were not examined, a "new design whose conservatism would have to be re-established", and [S3]'s support for BSI's ordering (HQC first). | 53, 54 |
| B2, option (a) | Floor bullet now says "no gain from any standardized set"; new (a+) bullet describes the larger-m path (5–7 MB keys, no standard, no library, no review) and why it is not recommended; verdict adds [S3] §7's ordering. | 102–103, 108 |
| B2, text that depends on (a) | Q1 lists (a+) as a choice in plain words; summary table gains an (a+) row; [S3] source line and the UNVERIFIED list updated. The recommendation (option b, gated HQC-5) is unchanged: the only level-5 McEliece path is an unreviewed illustration with 5–7× keys, and [S3] backs HQC first. | 142, 161, 173, 181 |
| **N1** 144 to 175 | Now 144 to 174 (272 − 97.6 = 174.4). | 55 |
| **N2** `hqc-kem` 0.1.0-rc.0 | Now 0.1.0-rc.2 (rc.1 and rc.2 both 2026-12-09, crates.io API first-hand), still a pre-release; the libraries bullet no longer says "all read by a fetch helper". | 115 |
| **N3** ML-KEM half "can go ahead" read as settled | Reworded as this note's proposal, noting ADR-0079 makes the ML-KEM pin wait on H4-2, for the owner to approve in Q2. | 15 |

Recommendation changed: no.
