# Check 3: research-mceliece-h4-2 fix 2 (PR #6)

Check by worker-zaru-check-mceliece (temp), 2026-12-10, on `research-mceliece-h4-2` at tip `a9c0fe9`. Diff `c68b568..a9c0fe9` of `docs/research/mceliece-h4-2.md`, against review 1 (`1-review.md`) as mapped in fix report 2 (`2-fix-report.md`). Line numbers refer to the note at `a9c0fe9`. The checker decides nothing.

## Verdict: PASS

Both blockers (B1, B2) and all three nits (N1 to N3) are fixed as mapped. Every new figure matches arXiv 2610.31196v1, which I read first-hand. The new option (a+) is described fairly. The recommendation (option b) is unchanged and still follows from the evidence. Two new nits below; neither blocks.

## Sources read first-hand for this check (2026-12-10)

- arXiv 2610.31196v1 HTML: §5 "Revisions of the estimates" and "Dependence on the parameters", §7 (all six conclusions, including "Fourth, on the BSI's figure" and "Sixth, on repair"), Open Question 5, and the Table 4 single-run (b) cells (99.3 and 102.4).
- crates.io API for `hqc-kem`: 0.1.0-rc.2 and 0.1.0-rc.1 both created 2026-12-09, rc.0 on 2026-07-11, none yanked.

## Findings

| Finding | Mapped fix | Result |
|---|---|---|
| **B1** BSI figure called "an earlier version" | Line 33 keeps only dates; line 34 quotes [S3] §7 | **Fixed.** The quote on line 34 is exact. 2^99.3–2^102.4 (Table 4, single-run (b), the four sets other than mceliece348864), Weis's count 2^95.4–2^98.4 and his best memory-charged estimate 2^114.0–2^117.2 all match §7 "Fourth". The dates match §5: v0.3 on 25 September, v0.4 on 5 October, so BSI's 29 September falls between them. "Changes of at most 0.3 bits to the figures computed with GIJS's formulas" is in §5. The "earlier version" sentence is gone. |
| **B2** "nobody has proposed or analysed" a larger set | Lines 53, 54 (§1.3) | **Fixed.** Line 53 quotes §5 exactly ("The cost of a run depends on m and t but not on n", "What raises it is m", about eight bits per unit of m), and the UNVERIFIED marker is dropped. Line 54 matches §5: keeping the t and the ISD cost of mceliece348864, mceliece460896 and mceliece6688128, a run costs more than the corresponding NIST level from m = 19, 27 and 34, with keys of 0.65, 2.2 and 7.1 MB (2.5, 4.3 and 6.8 times); with the square-root charge, m = 16, 22 and 29, with keys of 0.47, 1.5 and 5.1 MB. So the level-5 pair is m = 34 at 7.1 MB and m = 29 at 5.1 MB, and the 2.5× and 4.3× sets are categories 1 and 3, as the note says. The "illustrations ... explicitly not as proposals" quote is exact (§5), and so are §7's "a new design whose conservatism would have to be re-established" and the BSI ordering. |
| B2, option (a) | Lines 102, 103, 108 | **Fixed.** "No gain from any standardized set"; the new (a+) bullet and the verdict line state the larger-m path and why it is not recommended. |
| B2, dependent text | Lines 142, 161, 173, 181 | **Fixed.** Q1 lists (a+) in plain words; the summary table has an (a+) row; the [S3] source line and the UNVERIFIED list are updated. |
| **N1** 144 to 175 | Line 55 | **Fixed:** 144 to 174. |
| **N2** `hqc-kem` version | Line 115 | **Fixed:** 0.1.0-rc.2, rc.1 and rc.2 both dated 2026-12-09, confirmed first-hand. |
| **N3** ML-KEM half read as settled | Line 15 | **Fixed:** now this note's proposal, citing ADR-0079 and Q2. |

## Is (a+) fair?

Yes. It states what the paper gives in its favour (it might reach level 5 against this attack) and what it costs: public keys of about 5.1 to 7.1 MB (4.9 to 6.8 times today's 1 044 992 B, which the note rounds to "5 to 7 times"), no standard, no library, no review. The caveats are the paper's own words: Weis does not propose these sets, they extrapolate Assumptions 1 and 4 far beyond the tests, and other attacks at large m were not examined. The table row ("on paper only, unreviewed", no standard, no library) is accurate. "Every renewal would move 5 to 7 MB" uses the same fresh-key-per-renewal framing as option (a), line 107. Q1 offers (a+) to the owner as a real choice.

## New nits (do not block)

- **N4, line 54:** the "..." in the §7 quote drops "which is not exposed to these Goppa-specific attacks but needs its own security analysis". The dropped clause includes a caveat on HQC. Line 112 already says HQC's lack of a structural weakness is "the current view, not a proof", so the note stays balanced, but quoting the full clause would be fairer.
- **N5, line 161:** Q1 says McEliece is "likely below our level-5 bar at every size", then offers (a+), which might reach level 5. "At every standard size" would avoid the apparent contradiction.

## Scope

The PR touches `docs/research/mceliece-h4-2.md` and review records under `docs/reviews/research-mceliece-h4-2/` only. No absolute local paths or personal details in the diff (read by me; the hooks scan it again on commit and push).
