VERDICT: FAIL, narrowly (0 blockers, 1 should-fix, 4 notes). All 13 earlier items are resolved. The one new should-fix is a two-line wording change. I changed nothing, committed nothing and contacted nobody. My outside reads were plain public pages and never named the project.

EARLIER FINDINGS (branch owner-pack-week1)
1. RESOLVED. H4:105-113 no longer makes the false claim about the H5 shortlists. The recommendation now covers both H4-1 outcomes, and H4:113 names correctly which of the four firms are on H5 lists. "Keep Trail of Bits free" is gone. H5:101-103 mirrors this, and the two files agree with each other.
2. RESOLVED. queue:65-73 and H4:10-16 quote BSI. I checked every quote against the PDF (29 Sep 2026): the Wei26 2^99-2^102 figure, the 120-bit target, "not yet completed a full peer-review", "do not enable a practical attack", the hybrid sentence about a CLASSICAL scheme, and the early-2027 revision. All are exact. The pack's own reading of the hybrid sentence is labelled as its own. One caveat on the Wei26 line: see NEW 1.
3. RESOLVED. In H4:44 and H5:26 the 404 link is replaced by https://symbolic.software/blog/2026-11-30-massa-audit/. The page loads (200). It is dated November 30, 2026, tagged Post-Quantum and Rust, describes an audit of pq-rerand, and rates "two findings High". This matches the text. The old URL still returns 404.
4. RESOLVED. queue:31 and H1:58 drop "from 2 seats" and mark the seat minimum UNVERIFIED. Prices are confirmed: $15 annual, $16 monthly, $24 Business. H1:61 now quotes the 2FA page exactly ("Organization and company settings do not include 2FA ... use single sign-on"). In the pricing comparison table, single sign-on (SSO) is Business only. "Whether SSO can force 2FA" is correctly marked UNVERIFIED. H1:46 quotes npm exactly ("seven (7) dollars a month per user").
5. RESOLVED. H6:21 now mentions the ES256 compatibility mode, "documented as classical security only". That matches D-012.
6. RESOLVED. The document offers in H4:71 and H5:51 and the AI-agent sentence in H4:61 are now bracketed owner choices. H4:97 and H5:89 list them under "leaves out". H6:10 now also brackets sending the internal docs to counsel. grep finds no remaining unbracketed NDA, "share" or "AI agents" text.
7. RESOLVED. queue:20 and H1:84 quote Cargo exactly ("is generally permanent", "cannot be deleted"). They also quote pub.dev exactly ("typically cannot be unpublished or deleted"), with the mistaken-publish exception if reported "within 48 hours".
8. RESOLVED. H1:77 now says "required for now", which is exact.
9. RESOLVED. H4:24 now says "in all but one set ... anywhere between 21- and 63-bits less secure than the conjectured security". That is exact against eprint 2024/1161.
10. RESOLVED. H5:18 quotes the OSV advisory exactly ("audited twice, once as a part of the audit by KALOS and once by Cantina for v1.0.0"). Zellic and the Cantina-Spearbit link are marked UNVERIFIED.
11. RESOLVED. H6:153 marks the FCC link UNVERIFIED. It still returns 403.
12 and 13. No change was needed and none was made.

NEW FINDINGS
NEW 1. Should-fix. H4:12 and queue:66. Both cite https://eprint.iacr.org/2026/1984 next to "between 2^99 and 2^102 operations", and H4:12 says "[Wei26] ... claims" it. The paper's current page does not say that. It shows 5 revisions, the last on 2026-10-06, after BSI's notes (29 Sep). The current abstract gives a cost per run of 2^89-2^98 if memory access is free, 2^107-2^117 if each operation pays a square-root memory cost, and 2^117-2^128 under the rule in the McEliece security guide. Key recovery takes 1 run by one method and 100-1400 runs by the other. It also says "None of this is close to practical." So the 2^99-2^102 figure is supported by BSI only. It is no longer what the cited paper says, and the paper's newer figures matter to the D-007 question. Fix: write "BSI reports that [Wei26] stated ..." and add one sentence saying the paper was revised after BSI's notes and now gives the figures above, with the same link. How I confirmed: fetched the eprint page and read the abstract and History.
NEW 2. Note. H4:44. The Symbolic Software line still says "some of this firm's PQ work comes from a public dispute with another vendor". It is marked UNVERIFIED because its source returns 404. That meets the marking rule. But it is an unsourced remark about a third party, and nothing depends on it. Dropping it would be cleaner.
NEW 3. Note. queue:54 (H4-1) lists the firms on both shortlists as zkSecurity, Trail of Bits, Least Authority, Quarkslab and Symbolic Software. It leaves out Nethermind and Veridise, which also appear in H4 Shortlist A and H5 Shortlist A. The new H4:113 names Nethermind as an H5 firm, so the queue entry now reads as incomplete next to it. This was already there before the fix.
NEW 4. Note, formatting. At H4:16, the unindented "This pack's own reading" paragraph splits the finding-1 list. The "- Sources" bullets at H4:17-18 then render as a new list. Cosmetic only.
No other new problem. Nothing decides for the owner. Every open choice is bracketed or raised as an H entry. The recommendations rest on facts I verified, or on items marked UNVERIFIED.

OWNER-QUEUE FORMAT
All 7 entries (H1-1, H1-2, H2-1, H4-1, H4-2, H5-1, H6-1, at queue:17-98) have a number, a date, a stop condition, a question, what it blocks, options with pros and cons, and a recommendation, as queue:5-13 requires. H2-1's recommendation is "none yet; ask the H4 consultant, then decide". That is a process recommendation, unchanged from the first draft.

HOW I CHECKED
I read CLAUDE.md and decisions.md on main (D-006, D-007, D-012, D-022, D-028). I read the diffs 7d3f79b..f3e41b8 and main...owner-pack-week1, and the full branch text of owner-queue, H4, H5 and H6. I fetched these pages and matched the quotes exactly: BSI PDF, eprint 2026/1984 and 2024/1161, symbolic massa-audit and the old URL, the OSV API, docker 2fa and pricing, npm upgrading, cargo publishing, pub.dev policy, fcc.gov/calea.

NOT CHECKED
- The full Wei26 PDF, only its abstract.
- The massa-audit PDF.
- Anything the fix did not touch beyond the first review's list: H2 was unchanged; I did not re-read H1 sections the fix left alone.
- Name availability: no lookups, by design.