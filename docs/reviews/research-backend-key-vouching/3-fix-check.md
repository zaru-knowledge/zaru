# Fix check 3: `docs/research/backend-key-vouching.md`

2026-12-09 · Independent check of the fix diff `70e3387..5a196d8` (branch `agent/worker-zaru-review-vouch`, base `main` at `ee50556`) against [review 1](1-review.md) and [fix report 2](2-fix-report.md) · For hive card HAG-64, question 1 · The checker decides nothing.

**Verdict: PASS.** Every blocker, should-fix and nit of review 1 is fixed at the lines named. Nothing only the owner decides is presented as decided. Section 6 matches the card word for word. No option uses elliptic-curve or RSA cryptography. The branch merges into `main` with no conflict.

Owner words used, read from hive `tasks.json` humanQA on HAG-64 and HAG-67 (not from a dispatch): HAG-64 "investigate more on which would be the most secure and maintainable while also being private and not so controlling"; "No" (chosen option 0); "Accept" (chosen option 0); "Unlisted by default, listed on request" (chosen option 1). HAG-67 "if SLH-DSA is quantum resistant, then let's go with SLH-DSA as one signature"; "Only at or above the floor" (chosen option 0).

Line numbers refer to `docs/research/backend-key-vouching.md` at `5a196d8`.

## Findings of review 1, line by line

| Finding | Opened at | Result |
|---|---|---|
| B1 clock floor lets Zaru block unlisted apps | 89 (Limit: only raises the floor; denial of service, not impersonation; nothing stops it before M4; E0.9 bound by device-clock margin or witnessed heads from M4); 15 and 91 softened | Fixed |
| B2 refusing to log is in effect revocation | 71 (C7 control cell, review's wording); 101 (stops within about 7 days, "in effect that is revocation", switch to unlisted with an app update); 16; card Q1 line 145 | Fixed |
| S1 ~1 MB McEliece key | 86 (quotes D-007 "McEliece public keys are ~1 MB"); 96 (key or SHAKE256 hash, for E0.9); 133 (size row) | Fixed |
| S2 hardware token | 83 (only "if one signs with SLH-DSA-SHAKE-256s"; none found or surveyed; offline machine and printed seed) | Fixed |
| S3 backup root doubles theft targets | 65 (weaker against theft than C2); 66 (three roots, two to rotate); 88 (two-key set weaker against theft; middle design and its limit; 2-of-3 and its residual risk) | Fixed |
| S4 SLH-DSA-only witnesses presented as required | 117 ("owner question 3, not settled"; ML-DSA-44 ruled out only if HAG-67 covers witnesses; E4.3 and H10 cost); 132; card Q3 161–163 | Fixed |
| S5 "the owner's own description" | 101 ("as the card described \"listed\"") | Fixed |
| S6 C7 thief cell | 71 ("0 stolen backend key: already logged, expires in days, as C2 …") | Fixed |
| N1 APK v3 key types | 172 (RSA, DSA or ECDSA, banned here; lineage model only) | Fixed |
| N2 HAG-67 gate | 19 ("gated on decapsulation per `plan-simplification.md` §5") | Fixed |
| N3 TUF UNVERIFIED marks | 87 and 170 (marks gone; §5.3 quoted word for word) | Fixed |

The fix diff touches only the note and `2-fix-report.md`.

## Other checks

- **Nothing decided that only the owner decides.** The number of roots (15, 83, 88), Zaru record-only versus certify (16) and the witness signature type (117, 132) are all named as owner questions 1 to 3. "Recommends" and "the card recommends" are marked as recommendations. Lifetimes, the clock bound and the log entry contents are left to E0.9. The settled list (19) matches the humanQA answers quoted above.
- **Section 6 against the card.** A script read `tasks.json`, took HAG-64 `humanQA[-3:]` (asked 2026-12-09T20:47:22.816Z, not yet answered) and rebuilt each `q` and `- label (recommended): detail` line using the `recommended` index. All three text blocks (lines 143–147, 151–156, 160–164) match exactly, trailing spaces aside.
- **No elliptic-curve or RSA option.** Every signature is SLH-DSA-SHAKE-256s; Q3's alternative is ML-DSA, which is post-quantum. Classical sources (S2, S3, S4, C2SP's Ed25519) are flagged as cited for the model only, and Ed25519 is stated as banned (117).
- **Milestone wording.** No "first release" in the note or the fix report; it says "M3" (17, 120) and "the MVP" (101, 108), as the plan's "M3 · MVP" row does.
- **Merge.** Merge base is `main` at `ee50556`; the branch adds three files under `docs/research/` and `docs/reviews/`; no conflict.

## Observation, not a finding

Card Q1 (line 144, card text copied word for word) says "Zaru is not involved for unlisted apps". The note itself qualifies this at lines 15, 89 and 91 (the clock floor, if E0.9 keeps it). The card text is god's, not the note's, and must stay word for word; god may want to add that qualification on the card.
