VERDICT: PASS. Checked fix commit e7f0fd9 against the review of 68ca92a (1-review-PASS-with-fixes.md). All 5 should-fix items and all 5 notes are resolved. Every new citation says what the line claims. The two quoted owner answers match the hive cards word for word. The document still decides nothing. The commit touches only docs/research/pairing-k-data.md (67 insertions, 27 deletions). Line numbers below refer to that file at e7f0fd9. Checker: worker-zaru-pairing-integrate (stand-in agent check). I wrote neither commit.

SHOULD-FIX ITEMS
1. RESOLVED. The unsourced "24 words, as the printed kit's word list does [P:155]" is gone. Line 111 now says no doc gives the kit's word-list size, that [P:155] only says the kit has one, and gives 24 words as arithmetic on an assumed 2048-word list; line 173 lists it as the note's own reasoning. The conflict with "QR, not typed" is removed: line 62 now allows "a QR code, or another carrier of the full 256 bits such as a long word list; never a short code the user types".
2. RESOLVED. Option E gains "Stale kit" at line 123 ([A:82] rotation after device compromise, [A:154] rotation in recovery, both verified), a comparison row at line 140, and the stale kit in E's cons at line 210.
3. RESOLVED.
   (a) Downgrade: line 100 (bind the pairing mode and the presence of `s` into the transcript, no KEM-only fallback), C's cons at line 208, the recommendation's condition at line 212, consultant question 2 at line 221, and E13.5 in the blocks line at 228. Its citations hold: [P:92] is E1.5 "downgrade rejection", [P:236] is E13.5 listing "downgrade".
   (b) Correlated failure: line 101 for C, the matching pro for D at lines 110 and 209, consultant question 6 at line 225.
4. RESOLVED. A's con at line 206 now reads "suggests, without ruling, that the owner wants more. Under A the data is still encrypted, through the KEM", matching the hedged wording at line 79.
5. RESOLVED. Phone-to-web screen exposure (screen sharing, remote desktop, browser extensions, video calls) at line 99 for C, line 87 for B, and in C's cons at line 208.

NOTES
- RESOLVED. Line 58: "about 1 MB [D:15], D-007". [D:15] is D-007 and says "McEliece public keys are ~1 MB".
- RESOLVED. Lines 41 and 87 now cite [D:22] (D-014, "All client traffic goes through Oblivious HTTP") for the key transfer going through OHTTP, with [A:144] kept for the public key.
- RESOLVED. Line 68: `s` is "generated fresh every time a QR code is shown (a QR code shown again carries a new `s`)".
- RESOLVED. Mailbox retention moved from the consultant questions to owner ruling 3 at line 217, labelled a data-retention policy.
- RESOLVED. The D-009 reading now comes first (section 5.1, lines 179-185) and the rulings are asked "together and in this order" (lines 214-216). The plain-language question at line 202 now names A to E instead of yes/no. E0.6-25 is no longer open; line 191 says D's case was tied to it and that it is now settled as in scope.

NEW CITATIONS (all read on main 55fed50, or with git show on e0.6-threat-model at a5d9b5b, which is that branch's tip)
- [D:15], [D:22], [A:44], [A:82], [A:144], [A:153], [A:154], [P:92], [P:155], [P:236]: each says what the line claims.
- [TM:549] is F-25 "A deceptive pairing QR code"; [TM:543] is F-19 (kit passphrase against unlimited memory); [OQ:197] is the E0.6-20 heading; [OQ:266] is the E0.6-25 heading.

OWNER ANSWERS (hive tasks.json, read directly)
- Card "Zaru E0.6-25" (HAG-41): humanQA[0].a = "In scope"; the note quotes *"In scope"* (lines 7, 189). The note's quote of the chosen option's text, "what the existing device must show or require before it sends the keys" (line 189), matches the option detail.
- Card "Zaru E0.6-20" (HAG-40): humanQA[0].a = "Every level counts against the D-004 attacker"; the note quotes it exactly (lines 7, 68, 193). The quote "E0.9 sets one minimum and checks each parameter against it; the consultants supply the number" (line 193) matches the option detail.

DECIDES NOTHING
- The status line still reads "research only, decides nothing" (line 3). The recommendation is labelled "this note's, not a decision" (line 212). Line 198 says neither owner answer chooses an option. The rulings are left to the owner (lines 214-217). No change to decisions.md or architecture.md.

NIT (does not block)
- A's con at line 206 says A does not fit "under the strict D-009 reading", while line 185 says A fits neither reading, and line 79 offers a third reading (records only) under which A fits. These are not contradictory, but the owner may find three framings of A's fit harder to read than one.

RECORD NOTE
- 1-review-PASS-with-fixes.md is the `body` of the reviewer's report, byte for byte. It held no absolute local path, so nothing was removed.
