VERDICT: FAIL, one blocker and six should-fix items. All are text fixes; the research itself is sound and the recommendation is well supported. Reviewed docs/research/strict-channel.md at eafbf4f (one file, 291 lines). Line numbers refer to that file. Reviewer decides nothing.

## The six checks

1. **Owner questions answered explicitly: yes.** The owner words on lines 11 and 19 match tasks.json HAG-64 and HAG-65 humanQA "a" word for word. §0 answers each part by name: secure key handling (13), modular (14), "just encrypt / ZK handshake" (15), optimal solution (22), road-map (23, §C).
2. **Sources: mostly correct; one truncated quote and one wrong repo citation** (details below).
3. **Elliptic curves and RSA: no option uses them.** Every option rests on D-005 to D-009 primitives. CONIKS, Contact Key Verification, PQXDH and PQ3 are correctly flagged as elliptic-curve based. TLS appears only as "today's" state and as hygiene, which ADR-0046 and ADR-0076 keep. One gap in labelling (should-fix 5).
4. **Costs and limits: honest overall, except the recommended default against a malicious Zaru** (blocker).
5. **Nothing decided that only the owner may decide, with two exceptions** (should-fix 2 and 3).
6. **Owner questions clear to a non-specialist: not yet.** §D leans on internal labels (should-fix 6). Plain versions are at the end.

## CONFIRMED

- Repo citations, read with git show: D-004, D-007, D-008, D-009, D-010, D-012, D-014, D-019 (main 5b97f6b); architecture.md threat-model table and strict-mode steps [A:25], [A:104]–[A:110]; ADR-0042, 0046, 0048, 0055, 0074, 0076 (e0.6-threat-model); the E0.9 requirement list at bbabe75 [TM:591]–[TM:608] does not list the backend key, as line 45 says; F-28 and F-29 at [TM:553] onward. Every other ADR cited exists at bbabe75.
- Outside sources I fetched and read myself:
  - [S1] RFC 8784: the abstract quote is exact; §5.2.1 says the preshared key is configured "in an out-of-band fashion", which supports line 143.
  - [S5] PQXDH: "Authentication in PQXDH is not quantum-secure. In the presence of an active quantum adversary, the parties receive no cryptographic guarantees as to who they are communicating with." Exact (line 125).
  - [S6] Apple PQ3: "can't be attacked retroactively", "periodic post-quantum rekeying mechanism that has the ability to self-heal", messages signed with P-256 ECDSA. Exact.
  - [S7] RFC 9162: "A log is a single, append-only Merkle Tree"; gossip "is an active area of research and not defined here". Exact.
  - [S8] KEYTRANS draft -13: "detect whether they are being impersonated" exact; the fork sentence is truncated (should-fix 7).
  - [S12] RFC 9881 published October 2025 and RFC 9909 published December 2025, both Standards Track. Correct.
  - [S13] KEMTLS: the abstract has "instead of signatures for server authentication". The "unavoidably" sentence is not in the eprint abstract and the eprint PDF is behind a bot check; I read it in the authors' copy (thomwiggers.nl): "(We unavoidably still rely on signatures by certificate authorities to authenticate long-term KEM keys.)" Exact.
- The five claims the recommendation rests on all hold: a KEM handshake still needs a signed key from an anchor [S13]; large post-quantum deployments still authenticate classically and say so [S5], [S6]; a second secret against record-now-decrypt-later must come from outside the exchange [S1]; logs detect rather than prevent, and fork detection needs third parties or anonymous access [S7], [S8]; post-quantum certificates are standardised [S12].
- The doc marks what it did not read (S14 internals, McEliece key-generation speed) as UNVERIFIED, and labels its own reasoning (line 56).
- The hard limit in §B.2 is correct: against an attacker who records every session, no in-band secret beats the KEM pair at first contact.

## BLOCKER

**B1. The recommended default's limit against a malicious Zaru is understated.** Lines 76, 87, 106, 221.
architecture.md's threat model names a "Malicious Zaru operator or insider" and a "Split-view server" as adversaries. Under `issuerCertified` alone, whoever holds the issuer key can certify a fake key for any backend and, sitting on the network, read that app's channel. The doc says a rogue issuance is "detected by the developer" (76, 106) but not that, until witnesses exist (M4), the same operator also runs the log the developer's monitor reads and can show that monitor a view without the rogue certificate (the split view of F-28 and F-29). So before M4 detection is not assured either. The policy table still rates `issuerCertified` "Meets D-004: Yes".
Smallest fix: in the line-106 row and in A.3 (87), state that a malicious Zaru operator holding the issuer key can impersonate any backend not using the developer pin, and that before M4 even detection depends on Zaru not forking the log. In D.1 Q1 (221) add the option "issuer certificate **and** developer pin by default", with its cost (every developer holds a root key; losing it forces an app update), so the owner can weigh the strongest choice against the simpler one. The doc may still recommend A, with the reason.

## SHOULD-FIX

1. **ADR-0061 is cited for something it does not say.** Lines 71, 76, 87, 197, 206 cite [ADR-0061] for "Zaru's check that the registrant owns `app_id`". ADR-0061 is about how `app_id` is fixed on the device and tied to the calling app. No doc defines an issuer-side ownership check. Fix: say the ownership check is new, unspecified work for E0.9, and cite ADR-0061 only as related.
2. **A step away from D-007 is routed to the consultants, not the owner.** Line 156 proposes re-keying "with ML-KEM between McEliece re-keys", and D.2 Q3(i) (244) gives that question to the consultants "(not the owner)". Any step protected by ML-KEM alone breaks D-007's "both must break" for that step, which is a decisions.md matter (stop condition 3). Fix: move Q3(i) to the owner, or say that a one-family re-key needs a D-007 change and is not proposed.
3. **"Compatibility mode is gone" overstates ADR-0076.** Line 5. ADR-0076 says the answer does not settle whether compatibility mode is deferred or dropped for good. Fix: "Compatibility mode as D-012 defines it cannot exist (ADR-0076); whether a different one returns is open, so only strict mode is considered."
4. **Freshness of log heads under route 6.** Line 94 says the client checks the inclusion proof against "a log head it already holds". A certificate issued or renewed after that head is not in it, and route 6 relies on short-lived certificates (76). Fix: say the client may need a newer global head (no app-specific fetch, so no privacy loss) and that certificate lifetime must fit the root-staleness rules E0.9 sets (ADR-0049, ADR-0041).
5. **Precedents run on elliptic-curve or finite-field handshakes, unlabelled.** Lines 157–158 cite WireGuard [S2], Rosenpass feeding WireGuard [S3], IKEv2 [S1], TLS 1.3 resumption [S4] and Noise [S15]. Their base handshakes use X25519 or (EC)DH; only the preshared-key mechanism is borrowed. The doc labels this for CONIKS and CKV but not here. Fix: one sentence after the T3 row saying so.
6. **Owner questions use internal labels.** D.1 Q1 and Q2 and D.2 Q1 (221–240) depend on "Route 6", "2p", "T1 + T4", policy identifiers, "PIR", "LWE", "split view", "H2-1", "M4". Fix: give each question a plain one-line version and say what each option means for the user and the developer (see below).
7. **[S8] quote truncated without a mark.** Line 259. The draft says "users require a trusted third party, anonymous communication, or peer-to-peer communication". Fix: quote it whole or add an ellipsis. It does not change the argument.

## NOTES

- Route 6 on Web: the pinned issuer root also comes from the code server, as line 70 says for route 1. Worth one clause in the route 6 row (ADR-0044).
- Route 6 also tells everyone, not only Zaru, which apps registered, because the log is public (76). Q3 (230) should mention it.
- The observation on line 56 (store delivery sits under every route) is correct and useful; it is reasoning and is labelled so.

## NOT CHECKED

- [S2], [S3], [S4], [S9], [S10], [S11], [S14], [S15], [S16], [S17] were not reopened; the five load-bearing claims do not rest on them.
- Whether the SHAKE256 combiner, the certificate format or a ratchet design is sound (consultant work).
- KEMTLS text came from my own extraction of the authors' PDF, not a rendered page; the quote matched exactly.

## Owner questions, rewritten plainly

**Card HAG-64: how the app knows it is talking to the real backend.**

Q1. Who vouches for a backend's key?
- **Zaru vouches (recommended in the doc).** Zaru signs each backend's key with a quantum-safe signature and records it in its public log. Nothing extra for developers. Zaru never learns which user uses which app. Limit: someone who controls Zaru's signing key could pose as any backend; it would show up in the log, but until outside witnesses exist (milestone M4) Zaru could hide it.
- **Zaru and the developer both vouch, by default.** The app also carries the developer's own key, and both must check out. Nobody at Zaru can pose as a backend alone. Cost: every developer guards a key, and losing it means shipping an app update.
- **Only the developer vouches.** Zaru is out of the path. Same cost as above, with no Zaru safety net.
- **The app looks the key up in Zaru's log privately.** No signing service, but every app downloads or privately queries a growing list.

Q2. May developers pick a weaker option, such as "trust the first key you see"? Recommended: no; strict mode offers only options that resist your attacker.

Q3. Under the first two options Zaru keeps a public list of which apps have backends (not who uses them). Does that fit your earlier answer that Zaru attributes nothing to a developer (HAG-23)?

Q4. Can a special encrypted or zero-knowledge handshake replace all this? The research says no: any handshake needs one key the app already trusts. Do you accept that finding?

**Card HAG-65: keeping app traffic unreadable.**

Q1. What protects data between the app and its backend?
- **Recommended in the doc:** a fresh quantum-safe key for every session, renewed during long sessions; users' private data goes to the encrypted vault, not over this channel; an optional secret handed over in person for apps that can do that; and the docs state the limit: traffic that is not vault data stays private only while at least one of the two key-exchange families stays unbroken.
- **Require the in-person secret for every app.** Strongest, but most consumer apps cannot hand one over, so they could not use Zaru.
- **Add a third key-exchange family.** Changes a binding decision and uses an algorithm not on the approved list.
- **Accept the key exchange as enough and say nothing more.**

Q2. May the session-renewal steps use one key-exchange family (faster) instead of both? Using one is weaker than your rule that both must break (D-007).
