# Review 1: research-host-app-trust

2026-12-09 · Independent review of `docs/research/host-app-trust.md` at 4db4007 (branch `research-host-app-trust`), written for owner card HAG-63 (owner-queue E0.6-34) · Reviewer: worker-zaru-review-host-app · Decides nothing.

**Verdict: FAIL.** There are three blockers. Two of them are about rules: one option needs an elliptic-curve signing key, and another option has a Zaru server see users' IP addresses. The doc does not say either plainly. The third blocker is that the doc never says in plain words what the secure protocol is. Each blocker is a small text fix. The research itself is careful, and most of its sources say what the doc claims.

## What I checked

- The owner's words, read from `tasks.json` humanQA. HAG-63 `a`: *"Research it first, determine what the secure protocol is and determine the balance of that with how a developer would utilize Zaru in a broad way."* (no `chosen`). HAG-15 `a`: "Banned outright …". HAG-68 `a`: "No elliptic-curve signatures in Zaru at all. We must be quantum secure." The developer-choice direction (2026-12-09 ~15:05Z) is from god's memory notes. It is not in humanQA.
- `docs/decisions.md` D-002, D-003, D-005 to D-011, D-015 and D-016. `CLAUDE.md` non-negotiables. ADR-0047 and ADR-0061, which exist only on the unmerged branch `e0.6-threat-model` and not on this branch's base (see N1).
- 26 cited sources, opened through a fetch tool. The results are in the table at the end.

## Blockers

**B1 · line 31, 38, 82, 93: the passkey option needs an elliptic-curve (or RSA) signing key, and HAG-68 bans that.** WebAuthn PRF only works through a passkey. A passkey is a signing key pair, and every login with it produces a signature. The WebAuthn L3 default when a site names no algorithm is ES256 (P-256 elliptic curve) or RS256 (RSA) (§5.1.3 step 10). I know of no shipping platform passkey with a post-quantum algorithm. The doc did not check this, and neither did I. Line 31 mentions "Passkey signatures … use P-256", but §3 (line 38) and owner question 4 (line 93) only talk about the CTAP transport. Line 82 calls the mode "hygiene under HAG-15". HAG-15 leaves only the exceptions already in `CLAUDE.md` (TLS, and the compat token that HAG-68 has since removed). It creates no new "hygiene" class. **Smallest fix:** in §3, add a bullet saying `os_passkey_prf` needs an EC/RSA passkey that signs at every use, so it conflicts with HAG-68 as written. Remove "hygiene under HAG-15" from line 82. Rewrite question 4 to ask about the passkey key itself, not only the transport.

**B2 · line 32, 80: `isolated_frame` has a Zaru server learn users' IP addresses and adds a Zaru-run web service. The doc does not say so.** A cross-origin frame "on a Zaru-controlled origin" (an origin is a web address scheme, host and port) is loaded by the browser straight from Zaru's server, not through OHTTP (Oblivious HTTP, the relay that hides users' IP addresses). So that server sees each user's IP address, which app they are in, and when. That breaks the `CLAUDE.md` non-negotiable "The server must never learn identities or IP addresses … All client traffic goes through OHTTP." It is also a new component, which the chosen HAG-13 option rules out ("No new component"). And the server can send different, hostile code to a chosen user. The doc admits only that "the iframe origin's server (Zaru) is trusted for the code it serves". If the developer hosts the frame instead, the developer controls its code and the protection is gone. **Smallest fix:** add these three limits to row E and to §3. Mark the mode as needing an owner ruling, as `zaru_app` already is. Say who would host the frame origin.

**B3 · §0 and §5: the doc never says what "the secure protocol" is.** The owner asked for it in so many words. The pieces are there: line 70's finding, and the goals column on lines 76 to 82. But no sentence says "the most secure protocol is X; it meets G1 to G3; it costs Y". **Smallest fix:** add one sentence at the top of §5. For example: "Most secure: keys and proving in a separate Zaru app on mobile (G1 to G3). On the web, nothing reaches G1 without a frame on a separate origin. Neither works for every developer, so the candidate default is weaker." The trade-off with how developers use Zaru is then the default rationale on line 84, which already exists.

## Should-fix

| # | Where | Problem | Smallest fix |
|---|---|---|---|
| S1 | line 78 | The `in_app_sealed` label says "sealed by device hardware" and lists Web. A web page has no hardware sealing (line 29 says so). The label is false on Web. | Say on that row that Web is sealed by software only, or give Web its own label. |
| S2 | line 29 | "Web has no equivalent beyond PRF" leaves out Web Crypto keys created with `extractable: false`. Script cannot export their raw bytes (MDN `CryptoKey.extractable`: `exportKey()`/`wrapKey()` "will throw an exception"). That is software, not hardware, and the page can still use the key while it runs. It is still a G1-style step for the sealing key on Web. | Add it to row B for Web, with its limit. |
| S3 | line 28 | Row A says "No extra UX". D-011 already requires biometric-gated hardware keys (`biometryCurrentSet`, Keystore AES with user authentication), so the biometric prompt is already in today's design. | Say "biometric unlock as D-011 already requires". |
| S4 | line 37 | "an HMAC-based derivation step inside hardware" brings in HMAC-SHA-256 as a key derivation. D-009 says KDFs are built on SHAKE256, and D-005 names SHAKE256 for hashing. Hardware AES offers no AES-256-GCM-SIV either: the Android pages list "AES 128 and 256" with no mode. Using either would mean a primitive outside D-005 to D-009, which is an owner question under "never assume". The doc does not flag it. | Add one line: using hardware HMAC or hardware AES modes for anything beyond D-011 sealing needs an owner ruling on primitives. |
| S5 | line 37, 49, 92 | Apple post-quantum: the WWDC25 314 transcript names no parameter set. Its only code sample is X-Wing (`XWingMLKEM768X25519…`), which is ML-KEM-768 with **X25519**, banned by D-007. Sealing `k_data` with a hardware ML-KEM key would also be encrypting a user's own data "through a KEM", which D-009 rules out. ML-KEM alone, without McEliece, is not the D-007 pair. Line 49 says "PQ hardware binding possible on Apple" with no caveat. | Add "parameter sets unconfirmed; Apple's example is a hybrid with X25519; any use must fit D-007 and D-009" to line 49 and to question 3. |
| S6 | line 86 | "Rejected as a standalone mode" reads as decided. Also, "published designs are EC-based" stands on one example (Juicebox). Privy's split is Shamir sharing inside an enclave, not elliptic-curve maths. A hash-only split could be built. The real reasons are D-002 and that a split does not stop the host app. | Change to "Proposed for rejection (owner confirms)". Drop the EC argument, or make it "the published designs checked here (Juicebox) use EC". |
| S7 | line 32, 60 | Storage partitioning is cited as fact. The PrivacyCG page is a work item ("The actual changes will happen in each impacted standard"), and browsers differ. Not checked: whether browsers clear third-party frame storage (for example Safari's tracking prevention), which would lose keys. | Mark it "target behaviour, varies by browser". Add key-loss risk to row E as unverified. |
| S8 | line 59 | "postMessage only" overstates the MDN page. Cross-origin windows can also write `location`, so the parent page can navigate the frame away or replace it. That matters for the phishing limit. | Write "postMessage, plus a few properties such as `location`, which lets the parent navigate the frame". |
| S9 | line 56 | The hmac-secret formula and "scoped to a credential" (CTAP §12.7) could not be confirmed in a verbatim read. The P-256 PIN/UV claim (§6.5.6) is verbatim. The doc marks the row as read first-hand. | Mark the §12.7 part UNVERIFIED, or quote it. |
| S10 | line 67 | Android Protected Confirmation signs with an asymmetric key, and the page names RSA. As trusted UI for G3 it would hit HAG-15/HAG-68. | Add "signs with an asymmetric (RSA/EC) key, so it is out under HAG-15". |

## Nits

- N1: ADR-0047, ADR-0061 and ADR-0073 are cited, but they exist only on `e0.6-threat-model`, which is not merged into this branch's base. Merge order matters.
- N2: line 50 cites source.android.com for the StrongBox list. The list is on developer.android.com/privacy-and-security/keystore, and it says "Triple DES", not "3DES".
- N3: line 61: the ARF sentence is "private key export is not necessary and therefore it is not supported by a WSCA". The ellipsis drops "necessary and therefore". The meaning holds.

## Answers to the six checks

1. **Every owner question answered explicitly?** Partly. The developer balance is covered: the cost column and line 84. "What the secure protocol is" is not stated (B3).
2. **Claims match the sources?** Mostly yes. The five that the recommendation rests on are confirmed verbatim: Keystore "Key material never enters the application process"; Keychain "round trip through the Secure Enclave" and "shared only between apps from the same developer"; WWDC25 "Secure Enclave support"; the CTAP P-256 PIN/UV key; WebAuthn RP binding and cross-origin iframes disabled by default. Overstated or unconfirmed: S5, S7, S8, S9, N2, N3. The UNVERIFIED markings elsewhere are honest.
3. **Forbidden EC/RSA use not disclosed?** Yes, in `os_passkey_prf` (B1). Partly in Protected Confirmation (S10) and the Apple example (S5).
4. **Costs and limits honest; default the strongest reasonable one?** Limits are mostly honest, except B2, S1 and S3. The default is the weakest mode, chosen on developer cost, and the doc says so openly and routes the limit to the owner as a `decisions.md` change, which is right. Whether a stronger default is reasonable is the owner's call. The doc should show the strongest option next to it (B3) so the owner can weigh them.
5. **Anything presented as decided that only the owner can decide?** Line 86 (S6). Lines 40 and 84 correctly route the D-003 change to the owner.
6. **Owner questions clear to a non-specialist?** No. They use "D-003", "`decisions.md` change", "E3.1", "P-256 transport", "roaming keys" and mode ids. See the rewrite below.

## Owner questions, rewritten plainly (for the card)

1. **Default.** Out of the box, should an app that uses Zaru be able to read its own users' keys and data inside that app, and nothing in other apps? That is the easiest option for developers and works on iPhone, Android and the web. If yes, we write that limit into the binding decisions, and you approve the wording. If no, the default must be stronger, which costs developers more (see 2).
2. **Stronger options.** Which should the first release offer as choices for apps that need them, such as health or finance apps?
   (a) Keys never leave the phone's security chip; the user confirms each unlock with face or fingerprint. Phones only. Not every operation can run in the chip.
   (b) Web only: keys live in a separate Zaru-hosted frame the site cannot read. Zaru would run a web service that sees users' IP addresses, which breaks a current rule.
   (c) A separate Zaru app holds the keys and asks the user before any app uses them. Strongest. Users must install a second app. It reverses your "no new component" answer and needs app-store releases.
3. **Apple's new security-chip post-quantum keys.** May we test them for the device-key work? Apple has not confirmed the strength level Zaru requires, and its example mixes in an elliptic curve that we would not use.
4. **Device passkeys.** Passkeys sign with elliptic-curve or RSA keys today. Using them, even only as an extra unlock step, would put an elliptic-curve signature in Zaru, which you banned. Keep them out entirely, or allow them as an extra step that nothing depends on?

## Sources opened

| Source | Result |
|---|---|
| Apple Keychain data protection | Confirmed (per-row and table AES-256-GCM keys; round trip; ACLs in the Secure Enclave; same-developer sharing) |
| WWDC25 314 | "Secure Enclave support" confirmed; no parameter sets; example is X-Wing with X25519 |
| CryptoKit SecureEnclave docs | Did not render; type names unconfirmed |
| Android Keystore (developer) | Confirmed; StrongBox list is here; no PQ; no GCM-SIV |
| Android Keystore (AOSP) | No StrongBox list; access "normally limited" to the creating app, grants possible |
| Android Digital Credentials | Confirmed verbatim |
| Binder.getCallingUid | Confirmed |
| Android Protected Confirmation | No deprecation; asymmetric key, RSA named |
| CTAP 2.2 PS | §6.5.6 P-256 confirmed; §12.7 not read verbatim |
| WebAuthn L3 | §1 and §5.10 confirmed; PRF section not read verbatim; default ES256/RS256 (§5.1.3) |
| WebKit Safari 18 | Confirmed verbatim |
| PrivacyCG storage partitioning | Confirmed as a work item, not shipped behaviour |
| MDN same-origin policy | "very limited access" confirmed; "postMessage only" overstated |
| MDN CryptoKey.extractable | Non-extractable raw export throws |
| EUDI ARF 04 and 06 | WSCA/WSCD, OpenID4VP + DC API, access certificates confirmed; export wording narrower |
| Privy architecture | Confirmed; no iframe mention |
| Juicebox SDK README | Confirmed (Shamir, 2HashDH + DLEQ, Noise_NK_25519_ChaChaPoly_BLAKE2s) |
| Signal SVR blog | Confirmed; dated 19 Dec 2019 |
