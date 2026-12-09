# Fix report 2: strict-channel research

Fixes `docs/research/strict-channel.md` (reviewed at `eafbf4f`) against `1-review.md`. Line numbers below are in the fixed file (325 lines). Owner quotes on lines 11 and 19 are unchanged and match tasks.json HAG-64 and HAG-65 humanQA `a` word for word. No other owner words were added.

| Finding | What changed | Line(s) |
|---|---|---|
| **B1** malicious-Zaru limit understated | Route 6 row: a malicious Zaru operator or insider holding the issuer key can impersonate any backend without the developer pin; before M4 even detection depends on Zaru not forking the log (F-28, F-29) | 76 |
| | A.3 route 6: same limit, named as the `architecture.md` adversary; only the pin closes it | 87 |
| | §0 summary and A.4 step 4 state the limit; A.4 gives the reason A is still recommended over A2 | 13, 96, 98 |
| | Policy table: `issuerCertified` no longer a flat "Yes"; not met against a malicious Zaru; detection assured only from M4 | 106 |
| | D.1 Q1: new option A2 "issuer certificate **and** developer pin by default" with its cost; A's con and reason updated | 239–240 |
| **SF1** ADR-0061 miscited | `app_id` ownership check marked new, unspecified E0.9 work; ADR-0061 cited only as related | 71, 76, 87, 199, 208 |
| **SF2** one-family re-key sent to consultants | T1 cost says a one-family step breaks D-007 and is not proposed; question moved to the owner as D.2 Q2 (plain and technical); consultant list drops it; B.4 reference renumbered | 156, 168, 263, 273 |
| **SF3** "compatibility mode is gone" | Reworded per ADR-0076: D-012's compatibility mode cannot exist; whether another returns is open | 5 |
| **SF4** log-head freshness | Client may need a newer global head (no app-specific fetch); certificate lifetime must fit E0.9 staleness rules (ADR-0049, ADR-0041) | 13, 94 |
| **SF5** unlabelled EC/DH precedents | Sentence after the B.3 table: WireGuard, Rosenpass-via-WireGuard, IKEv2, TLS 1.3, Noise use X25519 or (EC)DH; only the PSK mechanism is borrowed | 162 |
| **SF6** internal labels in owner questions | Section D rewritten: plain versions from the review end first, technical versions kept below, labelled | 216–285 |
| **SF7** truncated [S8] quote | Quoted whole (re-read in draft-13 §3.4); §A.2 paraphrase updated to match | 78, 293 |
| Notes (optional) | Route 6 on Web gets its pin from the code server; the public log tells everyone which apps registered (also in D.1 Q3) | 76, 249 |
