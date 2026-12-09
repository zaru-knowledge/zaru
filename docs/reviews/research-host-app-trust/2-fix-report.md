# Fix report 2: research-host-app-trust

2026-12-09 · Fixes for [review 1](1-review.md) on `docs/research/host-app-trust.md` · Fixer: worker-zaru-fix-host-app · Decides nothing.

Line numbers are in the fixed `docs/research/host-app-trust.md`. `main` (4eafe2a) was merged into the branch first, with no conflicts, so ADR-0047, ADR-0061 and ADR-0073 now exist on the branch and are linked.

Owner words used: HAG-68 `a`, read from `tasks.json` humanQA: "No elliptic-curve signatures in Zaru at all. We must be quantum secure." Ruling passkeys out in every role, extra step included, is marked as an agent reading of that answer (line 42), not owner words.

| Finding | Fix | Line(s) |
|---|---|---|
| B1 passkey needs an EC/RSA signing key | Row D says the passkey and WebAuthn paths are ruled out: a passkey is an EC/RSA key pair that signs at every use. New §3 bullet: WebAuthn L3 default ES256/RS256 (§5.1.3), no known post-quantum platform passkey (not checked), CTAP P-256 transport, agent reading of HAG-68 rules it out in every role, no "hygiene" class under HAG-15. `os_passkey_prf` removed from the mode table and put in a "Ruled out" list with the reason. Old question 4 dropped (settled by HAG-68). | 33, 42, 47, 61, 94–95, 108 |
| B2 `isolated_frame` exposes IP addresses, adds a component | Row E gives the three limits (no OHTTP so a Zaru server sees IP, app and time; new Zaru-run web service against HAG-13; targeted hostile code) and says who hosts: only a Zaru-hosted origin gives G1, developer-hosted gives none. New §3 bullet on OHTTP / D-014; per-app bullet now says E adds a component. Mode table marks it as needing an owner ruling. Origin and OHTTP added to Terms. | 11–12, 34, 44, 45, 89 |
| B3 "the secure protocol" never stated | §5 renamed and opens with "The most secure protocol": `zaru_app` on mobile (G1–G3) with its costs; on the web only a Zaru-hosted frame reaches G1, at the cost of a service that sees IP addresses; so the default is weaker, rationale follows. Intro line updated. | 5, 79, 81 |
| S1 "sealed by device hardware" false on Web | Row A says Web sealing is software only. `in_app_sealed` has a separate Web label and platforms say "Web (software sealing only)". | 30, 87 |
| S2 Web non-extractable keys missing | Row B adds Web Crypto `extractable: false` with its limits (software, still usable while the page runs, sealing key only). Source row added. | 31, 67 |
| S3 "No extra UX" | Row A: "the biometric unlock D-011 already requires, nothing more". | 30 |
| S4 hardware HMAC / AES outside D-005 to D-009 | "HMAC-based derivation step" removed from the EC bullet. New §3 bullet: hardware HMAC as a KDF and hardware AES modes beyond D-011 sealing need an owner ruling. Also in technical question 2. | 39, 40, 113 |
| S5 Apple PQ caveats | New §3 bullet: no parameter sets, X-Wing example uses X25519 (D-007), ML-KEM alone is not the D-007 pair, KEM sealing of own data against D-009. Caveat added to the §4 row, the `in_app_hardware_only` platforms and technical question 3. | 41, 55, 88, 114 |
| S6 split key read as decided; EC argument | Now "Proposed for rejection (owner confirms)" with only the D-002 and host-app reasons. Row F: "Of the designs checked here, Juicebox uses EC; Privy's split is Shamir in an enclave; a hash-only split could be built". Privy §4 row notes no EC maths. | 35, 69, 97 |
| S7 storage partitioning stated as fact | Row E: "target behaviour that varies by browser"; key loss from third-party storage clearing marked UNVERIFIED. §4 row quotes the work-item wording. | 34, 66 |
| S8 "postMessage only" | §4 row: "postMessage, plus a few properties such as `location`, which lets the parent navigate the frame". Row E adds frame navigation to the phishing limit. | 34, 65 |
| S9 CTAP §12.7 unconfirmed | §4 CTAP row splits the verbatim §6.5.6 P-256 claim from the §12.7 hmac-secret claim, marked UNVERIFIED. | 62 |
| S10 Protected Confirmation signs with RSA/EC | New §3 bullet and §4 row note: asymmetric (RSA/EC) key, out under HAG-15 and HAG-68. | 43, 74 |
| N1 ADRs not on the branch base | Merged `main` 4eafe2a (merge commit e0aebb1); ADR-0047, ADR-0061, ADR-0073 linked. | 3, 24, 32, 47 |
| N2 StrongBox source and "3DES" | §4 row marks developer.android.com as the StrongBox list source; §3 says "Triple DES". | 39, 56 |
| N3 ARF quote ellipsis | Full sentence quoted: "private key export is not necessary and therefore it is not supported by a WSCA". | 68 |
| Owner questions (review check 6) | §6 replaced by the review's plain versions 1–3 (verbatim); 4 dropped as settled by HAG-68. Technical versions kept below, labelled, and updated for B1, B2, S4, S5. | 99–114 |

Other change: the developer-chooses principle is marked as said in chat and kept in hive notes, not on a card, as the review noted (line 48).
