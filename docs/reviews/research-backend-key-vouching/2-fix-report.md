# Fix report 2: `docs/research/backend-key-vouching.md`

2026-12-09 · Fixes every finding of [review 1](1-review.md) (commit `70e3387`), one commit on top of it · For hive card HAG-64, question 1 · Decides nothing.

Line numbers refer to `docs/research/backend-key-vouching.md` after this commit.

| Finding | Fix | Line(s) |
|---|---|---|
| **B1** clock floor lets Zaru block unlisted apps | Step 7 states the limit (a Zaru-signed time only raises the floor; a future head time makes valid chains look expired; denial of service, not impersonation; nothing stops it before M4) and asks E0.9 to bound it (margin of the device clock, or witnessed heads only from M4). Short answer and "Against a compromised Zaru" softened to "cannot impersonate or observe; can block only through the clock floor, if E0.9 keeps it". | 89; 15; 91 |
| **B2** listed: refusing to log is in effect revocation | C7 control cell now "− Zaru can block the app within one backend-key lifetime by refusing to log; it cannot forge". §3.2 says the app stops within about 7 days, in effect revocation, and the developer can switch to unlisted with an app update. Short answer says the same. Q1 (card text) says it too. | 71; 101; 16; 141–147 |
| **S1** ~1 MB McEliece key left out | Step 4 quotes D-007 "McEliece public keys are ~1 MB": about 1 MB per renewal for a client without the key cached. §3.2 step 2: log entry can carry the key or its SHAKE256 hash, for E0.9. §5 table gains a size row. | 86; 96; 133 |
| **S2** "a hardware token" | Example dropped from the list; kept only "if one signs with SLH-DSA-SHAKE-256s", noting none was found or surveyed (H2-1), so in practice an offline machine and a printed seed. | 83 |
| **S3** backup root doubles theft targets | C3 row says two roots give a thief two keys and are weaker against theft than C2. New row for three roots, any two to rotate. Step 6 says the two-key set is weaker against theft than one key, gives the middle design (backup signs only rotation statements) and its limit, and the 2-of-3 design with its residual risk. Short answer, step 1, step 5 and the §3.1 heading now speak of a root set of two or three (owner question 2; the card recommends three). | 65; 66; 88; 15, 81, 83, 87 |
| **S4** SLH-DSA-only witnesses presented as required | §4 bullet now "owner question 3, not settled": Ed25519 banned (HAG-15, HAG-68); ML-DSA-44 ruled out only if HAG-67 covers witnesses; cost effect on E4.3 and H10. §5 witness cell says the same. Q3 on the card asks it. | 117; 132; 158–164 |
| **S5** "the owner's own description of listed" | Now "as the card described \"listed\"". | 101 |
| **S6** C7 "+ prevented for backend keys" | Now "0 stolen backend key: already logged, expires in days, as C2; a stolen root's new keys must be logged, so they are detected". | 71 |
| **N1** APK v3 key types | S3 source note: APK v3 signing keys are RSA, DSA or ECDSA (banned here); cited for the lineage model only. | 172 |
| **N2** HAG-67 gate | Settled list now "SLH-DSA-SHAKE-256s only (HAG-67, gated on decapsulation per `plan-simplification.md` §5)". | 19 |
| **N3** TUF UNVERIFIED marks | Both removed; step 5 and S1 quote TUF §5.3 word for word, as review 1 found it. | 87; 170 |
| **Owner questions** | §6 replaced by the three questions on card HAG-64 (the last three `humanQA` entries in hive `tasks.json`, asked 2026-12-09T20:47:22.816Z), copied by script, with each option and the card's recommended option marked. Kept in text blocks so the card's backtick-for-apostrophe shows as written. | 137–164 |

Not changed: the S7 (FIPS 205 sizes) UNVERIFIED mark stays, as review 1 did not reopen the PDF either.

How §6 was made: a Python script read `tasks.json`, took task `HAG-64`, `humanQA[-3:]`, and wrote each `q`, then `- label (recommended): detail` per option, using `recommended` as the option index. No text was retyped; only trailing spaces were trimmed.
