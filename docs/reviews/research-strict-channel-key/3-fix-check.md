# Fix check 3: research-strict-channel-key

2026-12-09 · Independent check of fix diff `ca3803d..6e57972` on `docs/research/strict-channel.md` against [review 1](1-review.md) and [fix report 2](2-fix-report.md) · Checker: worker-zaru-research-merge · Decides nothing.

**Verdict: PASS.** The blocker and all seven should-fix items are fixed in the text. No new owner-only decision is presented as decided. Owner quotes are exact. No elliptic-curve or RSA option is offered. The branch merges into `main` (`4eafe2a`) without conflicts.

## Findings, line by line (fixed file at `6e57972`)

| Finding | Checked at | Result |
|---|---|---|
| B1 malicious-Zaru limit | 13, 76, 87, 96, 98, 106, 225–226, 239–240 | Fixed. Route 6 row, A.3, A.4 step 4 and the policy table now state that whoever holds the issuer key (including a malicious operator or insider) can impersonate any backend without the developer pin, and that before M4 detection depends on Zaru not forking the log (F-28, F-29). `issuerCertified` is no longer a flat "Yes". D.1 Q1 offers A2 "issuer certificate and developer pin by default" with its cost. A is still recommended, with the reason given |
| SF1 ADR-0061 miscited | 71, 76, 87, 199, 208 | Fixed. The `app_id` ownership check is called new, unspecified E0.9 work; ADR-0061 is cited only as related |
| SF2 one-family re-key | 156, 263, 273, 277 | Fixed. T1 says a one-family step breaks D-007 and is not proposed; the question is the owner's (D.2 Q2, plain and technical, "stop condition 3"); the consultant list (Q4) no longer has it |
| SF3 compatibility mode | 5 | Fixed, matches ADR-0076: D-012's compatibility mode cannot exist; whether another returns is open |
| SF4 log-head freshness | 13, 94 | Fixed. A newer global head may be needed, same for every app; certificate lifetime must fit E0.9 staleness rules (ADR-0049, ADR-0041) |
| SF5 EC/DH precedents unlabelled | 162 | Fixed. One sentence after the B.3 table names X25519 / (EC)DH bases as banned; only the PSK mechanism is borrowed |
| SF6 internal labels | 216–277 | Fixed. Section D gives the review's plain questions first, technical versions below |
| SF7 truncated [S8] quote | 78, 293 | Fixed. Quoted whole |

## The other checks

- **Owner-only decisions.** Section D opens "Nothing below is decided" (218). Every recommendation is labelled as the note's. Q3 (249) says the HAG-23 reading is "the owner's call, not an agent's (D-028)". The SDK rules on line 113 are "proposed, not decided". The D.2 technical B line (269) says strict "is now the only mode (HAG-68)", which follows ADR-0076 as stated on line 5; not a new decision.
- **Owner quotes.** Lines 11 and 19 match `tasks.json` HAG-64 and HAG-65 humanQA `a` word for word. The questions god put on those cards at 18:59Z are unanswered, and the doc presents none of them as answered.
- **Elliptic curves and RSA.** Every option rests on D-005 to D-009 primitives. Line 51 restates the ban (HAG-15, HAG-68). CONIKS (78), PQXDH and PQ3 (125) and the PSK precedents (162) are each labelled as elliptic-curve based.
- **"First release".** Not used anywhere in the doc. No change needed.
- **Merge.** `git merge-tree main research-strict-channel-key` is clean.

## Notes (not blocking)

- Line 25 says `docs/threat-model.md` and `docs/adr/` are on `e0.6-threat-model` at `bbabe75`, "not yet merged". They are now on `main` (`4eafe2a`). Line references still hold for the cited rows; a later pass may update the citation base.
- The plain questions in §D.1 differ slightly in wording from the questions on card HAG-64; the card is what the owner answers.
