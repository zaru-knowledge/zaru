# Fix check 3: research-host-app-trust

2026-12-09 · Independent check of fix diff `2f4e5f0..e0b39c5` (includes merge of `main` `4eafe2a` at `e0aebb1`) on `docs/research/host-app-trust.md` against [review 1](1-review.md) and [fix report 2](2-fix-report.md) · Checker: worker-zaru-research-merge · Decides nothing.

**Verdict: PASS, with one wording fix made by the checker.** All three blockers, all ten should-fix items and the three nits are fixed in the text. No new owner-only decision is presented as decided. Owner quotes are exact. No elliptic-curve or RSA option is offered. The branch merges into `main` without conflicts.

**Checker's fix (`5f9b736`):** plain owner question 2 (line 102) said "the first release"; it now says "the MVP (M3)", matching technical question 2 (line 113). One line, no other change. `main` (`63b5eba`) was then merged into the branch (`1270648`) so the review index row merges cleanly.

## Findings, line by line (fixed file at `e0b39c5`)

| Finding | Checked at | Result |
|---|---|---|
| B1 passkey needs an EC/RSA key | 33, 42, 95, 108 | Fixed. Row D and §3 say a passkey is an EC or RSA signing key that signs at every use (WebAuthn L3 §5.1.3 default ES256/RS256); `os_passkey_prf` moved to "Ruled out"; "hygiene under HAG-15" removed; ruling it out in every role is labelled an agent reading of HAG-68, not owner words |
| B2 `isolated_frame` IP exposure, new component | 11–12, 34, 44, 45, 89, 104 | Fixed. Row E names the three limits (no OHTTP so a Zaru server sees IP, app and time; new Zaru-run service against HAG-13; targeted hostile code) and who hosts (only Zaru-hosted gives G1). Mode table and owner question 2(b) mark it as needing an owner ruling |
| B3 secure protocol never stated | 5, 79, 81 | Fixed. §5 opens with "The most secure protocol": `zaru_app` on mobile (G1–G3), Zaru-hosted frame on web, with costs; the default rationale follows (92) |
| S1 Web sealing | 30, 87 | Fixed. Web is software sealing only, with its own label |
| S2 Web `extractable: false` | 31, 67 | Fixed, with its limits |
| S3 "No extra UX" | 30 | Fixed: "the biometric unlock D-011 already requires" |
| S4 hardware HMAC/AES outside D-005 to D-009 | 40, 113 | Fixed. Flagged as needing an owner ruling |
| S5 Apple PQ caveats | 41, 55, 88, 106, 114 | Fixed. No parameter sets; X-Wing uses X25519; ML-KEM alone is not the D-007 pair; KEM sealing of own data against D-009 |
| S6 split key read as decided | 35, 69, 97 | Fixed. "Proposed for rejection (owner confirms)"; EC argument narrowed to Juicebox |
| S7 storage partitioning | 34, 66 | Fixed. "Target behaviour, varies by browser"; key loss UNVERIFIED |
| S8 "postMessage only" | 34, 65 | Fixed, `location` navigation added |
| S9 CTAP §12.7 | 62 | Fixed. Marked UNVERIFIED |
| S10 Protected Confirmation | 43, 74 | Fixed. Out under HAG-15 and HAG-68 |
| N1–N3 | 3, 24, 32, 47, 56, 68 | Fixed |

## The other checks

- **Owner-only decisions.** Status line and §5 heading say research only, for the owner to choose. The D-003 limit is routed to the owner as a `decisions.md` change (46, 92, 112). Dropping passkeys is labelled an agent reading (42, 95, 108) and goes in the stricter direction under HAG-15 ("Banned outright", which covers RSA as well as EC) and HAG-68; it offers nothing the owner banned. The "developer-chooses principle" (48) is marked as said in chat and kept in hive notes, not on a card, and is not quoted as owner words.
- **Owner quotes.** HAG-63 `a` (5), HAG-15 "Banned outright" and HAG-68 `a` (39) match `tasks.json` humanQA word for word. The questions god put on HAG-63 at 19:00Z are unanswered; the doc presents none of them as answered.
- **Elliptic curves and RSA.** No option rests on them. Every EC or RSA mention is labelled as banned or ruled out (33, 39, 41, 42, 43, 55, 61, 62, 71, 74, 95, 114).
- **"First release".** One instance (102), fixed by the checker as above.
- **Merge.** Clean against `main` `4eafe2a` and again after the merge of `63b5eba`.

## Notes (not blocking, for the next pass or E3.1)

- Line 41 says X25519 is "an elliptic curve that D-007 bans". The ban is D-004 and HAG-15; D-007 only names the KEM pair. Meaning unchanged.
- Rows B (31) and §3 (39) present hardware AES/HMAC keys that "never leave hardware" as working on iOS as well as Android. On iOS the checker knows of no app-usable symmetric key held inside the Secure Enclave: Keychain items are decrypted and returned to the app, and CryptoKit's Secure Enclave keys are P-256 (banned) or, from iOS 26, the unconfirmed post-quantum ones. If so, `in_app_hardware_only` on iOS (88) depends entirely on the Apple post-quantum test (owner question 3). The checker did not verify this against Apple's documentation; E3.1 or the next fix pass should.
