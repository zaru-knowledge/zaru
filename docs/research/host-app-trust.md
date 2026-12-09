# Research: is the host app trusted with its own users' keys and data?

2026-12-09 · Research for owner-queue entry E0.6-34 (hive card HAG-63, recorded in [ADR-0073](../adr/0073-host-app-trust-research-first.md); threats B-7, C-13; finding F-04) · Revised after [review 1](../reviews/research-host-app-trust/1-review.md) · Status: **research only, decides nothing**

The owner's answer to E0.6-34, word for word: *"Research it first, determine what the secure protocol is and determine the balance of that with how a developer would utilize Zaru in a broad way."* This note lays out where keys can live, what each place protects against a malicious or hacked host app, what it costs a developer, how it fits the owner's rulings, the most secure protocol, and a candidate default with switchable options. It is not spec text; E0.9 ★ and the consultants own the protocol.

Terms:
- **Host app:** the app (or web page) that embeds the Zaru SDK.
- **Key oracle:** a host app that cannot read a key but can ask for it to be used (decrypt this, prove that) while it runs.
- **Hardware binding:** a key the operating system keeps in secure hardware, which the app can use but cannot export.
- **Origin:** a web address's scheme, host and port; the browser keeps pages of different origins apart.
- **OHTTP (Oblivious HTTP):** the relay all Zaru client traffic goes through so that Zaru never sees users' IP addresses (D-014).

## 0. The core fact

Whatever data the app shows or processes is plaintext inside the app. No key placement changes that: a host app that displays a record has that record. Key placement can only change **what the host app keeps after it stops being trusted**: whether it can copy the long-term keys `k_id` and `k_data` off the device and decrypt or impersonate later, offline, in bulk, without the user present.

So the realistic goals, in rising cost, are:
- **G1** No copy of `k_id` / `k_data` ever exists in the app's memory (no key exfiltration).
- **G2** Each use of a key needs the user present (limits the oracle to what the user does).
- **G3** Each use is scoped (one collection, one `app_id`) and shown to the user in UI the app cannot draw over.
- **G4** Data the user did not open is never decrypted inside the app.

Per-app accounts (HAG-13, [ADR-0047](../adr/0047-one-account-per-app-on-each-device.md)) already cap the damage at that one app's account; no option below changes that.

## 1–2. Where keys can live

| # | Place | Protects against a malicious/hacked host app | Does not protect | Developer cost |
|---|---|---|---|---|
| A | **In-app SDK, keys sealed by hardware AES** (today's design, D-011) | Other apps; a thief with a locked device; offline theft of the sealed blob | The host app: the SDK unseals `k_id`/`k_data` into the app's own process, so app code can copy them (B-7, C-13). Meets none of G1–G4. On Web there is no hardware: sealing is software only | Lowest: add package, `Zaru.init`. iOS, Android, Web. UX: the biometric unlock D-011 already requires, nothing more |
| B | **In-app SDK, keys never unsealed: every operation runs inside the hardware key store** | G1 for keys the hardware can run: the key stays in the Secure Enclave / Keystore; the app gets results only. With per-use authentication, G2 | Oracle while running. Today hardware runs AES/HMAC, not SHAKE256 KDFs or the STARK prover, so `k_id` (pseudonyms, proofs) and `k_data`'s SHAKE256 derivations cannot run there (see §3). Web has no hardware; the nearest is a Web Crypto key created with `extractable: false`: script cannot export its raw bytes (`exportKey()`/`wrapKey()` "will throw an exception", MDN `CryptoKey.extractable`). That is software, not hardware, the page can still use the key while it runs, and it covers only a sealing key, not `k_id`/`k_data` derivations | Low to medium: same API; biometric prompts per use if G2 is chosen; works only where the hardware supports the operation |
| C | **Separate Zaru app (wallet pattern)**: keys and proving live in one Zaru app; host apps ask it by app switch / IPC | G1 (keys never in host process); G2 and G3 (the Zaru app owns its UI and can show "App X asks to unlock collection Y"); can enforce `app_id` from the caller's verified identity ([ADR-0061](../adr/0061-app-id-binding-requirement-on-e0-9.md)) | Plaintext the host receives. Cross-developer IPC is weak on iOS (no keychain sharing across teams; URL/universal-link round trips only). Users must install a second app. Contradicts the option the owner chose in HAG-13 ("No new component"), so needs an owner ruling | High: SDK becomes a client of the Zaru app; install prompt; app-switch UX on each sign-in/unlock. Android: bound service with caller check. iOS: universal links. Web: not possible as an app; nearest is E |
| D | **OS credential provider / passkey-style service** (WebAuthn PRF, Credential Manager, Digital Credentials API) | The OS binds the credential to the app's / site's relying-party ID, so a hostile app cannot ask under another app's ID (helps F-22). PRF gives a per-credential symmetric secret the page never stores. Digital Credentials API: OS-mediated, user-mediated presentation from a wallet | **Passkey and WebAuthn paths ruled out (§3, HAG-68):** a passkey is an EC (or RSA) signing key pair that signs at every use. The PRF output is also returned *to the page/app*, so the host can copy it (fails G1 for whatever it protects). Standard providers carry only passwords, passkeys and (Android) digital credentials, not custom Zaru proofs. What signatures Digital Credentials presentations need was not checked here | Medium: uses OS APIs the developer may already use. Platform support uneven. Familiar UX (system sheet) |
| E | **Isolated origin / process inside the host** (web: cross-origin iframe on a separate origin; mobile: separate process is still the host's UID, so no gain) | Web: the parent page cannot read the iframe's storage or memory (same-origin policy); keys stay in the iframe; G1 on web against the parent page | **Three limits (§3):** (1) the browser loads the frame straight from its origin's server, not through OHTTP, so if Zaru hosts it a Zaru server sees each user's IP address, which app they are in, and when: this breaks the `CLAUDE.md` non-negotiable and D-014; (2) it adds a Zaru-run web service, a new component, which the chosen HAG-13 option rules out ("No new component"); (3) that server can send different, hostile code to a chosen user. If the developer hosts the frame origin instead, the developer controls its code and the protection is gone, so only a Zaru-hosted origin gives G1. Also: overlay/phishing by the parent page, which can also navigate the frame away by writing its `location`; web is already "lower assurance" (D-016). Storage partitioning by top-level site is target behaviour that varies by browser; whether browsers clear third-party frame storage (for example Safari's tracking prevention), which would lose keys, is UNVERIFIED | Medium: SDK loads an iframe; no extra install. Web only. Needs an owner ruling on who hosts the frame origin |
| F | **Split key with a server share**: device share + server share, combined per use | A copy of the device share alone is useless; the server can rate-limit and revoke | The host app sees the combined key or the plaintext when it is used, so it still exfiltrates (fails G1 unless combined with B/C/E). The server must authenticate the user to release a share, which pulls against D-002 (anonymous) and adds a Zaru-run availability dependency. Of the designs checked here, Juicebox uses EC; Privy's split is Shamir sharing inside an enclave, and a hash-only split could be built (§4) | High: network round trip per unlock, server component, recovery interplay with D-015 |

## 3. Fit with owner rulings

- **No elliptic curve or RSA anywhere (HAG-15 "Banned outright"; HAG-68 "No elliptic-curve signatures in Zaru at all. We must be quantum secure.").** Secure Enclave and StrongBox *asymmetric* keys are EC/RSA (StrongBox lists RSA 2048, AES 128/256, ECDSA/ECDH P-256, HMAC-SHA256, Triple DES). What hardware binding can still do without EC: **AES-256 and HMAC keys** that never leave hardware, gated per use by biometrics (Android Keystore user-auth keys; iOS Keychain items whose secret key "always requires a round trip through the Secure Enclave", ACLs "evaluated inside the Secure Enclave"). That supports sealing (D-011), but not SHAKE256 or the STARK. Key attestation chains are RSA/ECDSA-signed, so attestation cannot be load-bearing.
- **Hardware primitives outside D-005 to D-009 need an owner ruling.** A derivation step with hardware HMAC brings in HMAC-SHA-256 as a KDF, but D-009 builds KDFs on SHAKE256 and D-005 names SHAKE256 for hashing. Hardware AES offers no AES-256-GCM-SIV (the Android pages list "AES 128 and 256" with no mode). Using hardware HMAC or hardware AES modes for anything beyond D-011 sealing is an owner question under "never assume".
- **Apple post-quantum hardware keys (new since 2025).** Apple says iOS 26 CryptoKit ML-KEM and ML-DSA have "Secure Enclave support" (WWDC25 session 314). Parameter sets are unconfirmed: the session names none, and its only code sample is X-Wing (ML-KEM-768 with X25519), a hybrid with an elliptic curve that D-007 bans. ML-KEM alone is not the D-007 pair (ML-KEM-1024 + Classic McEliece), and sealing `k_data` through a hardware KEM key would encrypt a user's own data "through a KEM", which D-009 rules out. Any use must fit D-007 and D-009. Android Keystore pages show no post-quantum algorithm.
- **Passkeys and WebAuthn ruled out.** A passkey is a signing key pair, and every login with it produces a signature; the WebAuthn L3 default when a site names no algorithm is ES256 (P-256) or RS256 (RSA) (§5.1.3 step 10). I know of no shipping platform passkey with a post-quantum algorithm (not checked). CTAP's PIN/UV protocols also carry PRF salts and outputs over a P-256 key agreement. *Agent reading of the owner's HAG-68 answer (not owner words):* "No elliptic-curve signatures in Zaru at all" rules out passkeys and WebAuthn signing as any Zaru mode, including as an extra unlock step that nothing depends on. So `os_passkey_prf` is dropped from the options (§5, ruled out). HAG-15 creates no "hygiene" class beyond the exceptions already in `CLAUDE.md`.
- **Android Protected Confirmation** (trusted UI that would help G3) signs with an asymmetric key, and its page names RSA, so it is out under HAG-15 and HAG-68.
- **OHTTP and the server never learning IP addresses (`CLAUDE.md` non-negotiable, D-014).** A frame on a Zaru-hosted origin (E) is fetched by the browser directly, not through OHTTP, so a Zaru server sees users' IP addresses, app and timing. E as Zaru-hosted breaks this rule; developer-hosted gives no protection. Needs an owner ruling.
- **Per-app accounts (HAG-13).** A and B fit. C (separate app) and E (Zaru-run frame service) each add a new component, reversing the "No new component" text of the chosen option; each needs a new owner answer.
- **D-002 / D-003.** D-003(2) already accepts "the app a user signs into knows that user". Reading the user's *data and keys* goes further and is not in D-003; stating it as an accepted limit would be a change to `decisions.md` (stop condition 3). F needs the server to recognize a share holder, in tension with D-002.
- **[ADR-0061](../adr/0061-app-id-binding-requirement-on-e0-9.md) (`app_id` binding).** C gives OS-verified caller identity (strong on Android); D would have too, but is ruled out. A, B, E rely on whatever E0.9 specifies.
- **Developer-chooses principle** (owner, said in chat on 2026-12-09 and kept in hive notes, not on a card: options per use case, one default per job, swappable behind an interface). The options below are shaped as one interface (`KeyCustody`) with one default.

## 4. Published precedent (read first-hand unless marked)

| Precedent | What it shows | Source |
|---|---|---|
| Apple Keychain: per-item AES-256-GCM keys; secret key round-trips through the Secure Enclave; "shared only between apps from the same developer" | Hardware AES sealing exists; no cross-developer key sharing on iOS (rules out C via keychain) | support.apple.com/guide/security/keychain-data-protection-secb0694df1a/web |
| Apple iOS 26 CryptoKit ML-KEM / ML-DSA with "Secure Enclave support" | PQ hardware binding may be possible on Apple; parameter sets unconfirmed; Apple's example is a hybrid with X25519; any use must fit D-007 and D-009 | developer.apple.com/videos/play/wwdc2025/314/ |
| Android Keystore: "Key material never enters the application process"; keys limited to the creating app; per-operation user authorization; StrongBox algorithm list | Option B mechanics; EC/RSA limits | developer.android.com/privacy-and-security/keystore (StrongBox list); source.android.com/docs/security/features/keystore |
| Android `Binder.getCallingUid()` returns the caller's Linux UID | Option C on Android can verify the calling app | developer.android.com/reference/android/os/Binder#getCallingUid() |
| Android credential provider handles passwords and passkeys (declared type constants) | Standard providers don't carry custom proofs | developer.android.com/identity/sign-in/credential-provider |
| Android Digital Credentials API: "any app [can] begin issuing its own custom digital credentials"; OpenID4VP | OS-mediated wallet presentation, custom types | developer.android.com/identity/digital-credentials |
| W3C Digital Credentials API: user-agent mediation, "all credential interactions are user-mediated" | Web wallet path | w3.org/TR/digital-credentials/ |
| WebAuthn L3: credentials "can only be accessed by origins belonging to that Relying Party"; disabled by default in cross-origin iframes; default algorithms ES256/RS256 when none named | OS/browser enforces RP binding; passkeys sign with EC/RSA | w3.org/TR/webauthn-3/ §1, §5.10, §5.1.3 |
| CTAP 2.2: PIN/UV protocol uses "a fresh, random P-256 private key" (§6.5.6). hmac-secret output = HMAC-SHA-256(CredRandom, salt), "scoped to a credential" (§12.7): UNVERIFIED, not confirmed in a verbatim read | Transport is EC | fidoalliance.org CTAP 2.2 PS §6.5, §12.7 |
| Safari 18 supports WebAuthn `prf` "to use for the encryption of user data" | PRF on Apple web | webkit.org/blog/15865 |
| WebAuthn PRF salt hashing and result format | — | UNVERIFIED (section not reached) |
| Same-origin policy: cross-origin windows give "very limited access"; storage of another origin unreadable; postMessage, plus a few properties such as `location`, which lets the parent navigate the frame | Option E | developer.mozilla.org Same-origin_policy |
| Storage partitioning keyed by top-level site: a PrivacyCG work item ("The actual changes will happen in each impacted standard") | Option E would match per-app accounts; target behaviour, varies by browser | privacycg.github.io/storage-partitioning/ |
| MDN `CryptoKey.extractable`: for a non-extractable key, `exportKey()`/`wrapKey()` "will throw an exception" | Software-only G1-style step for a Web sealing key (row B) | developer.mozilla.org/docs/Web/API/CryptoKey/extractable |
| EU Digital Identity Wallet ARF: wallet app with WSCA/WSCD, "private key export is not necessary and therefore it is not supported by a WSCA"; RPs request via OpenID4VP / DC API; RP authenticated by access certificate | Separate-wallet precedent (option C) at national scale; its RP certificates are classical PKI | eudi.dev/latest/main/04-high-level-architecture/, 06-trust-model/ |
| Privy: keys "only accessible within the enclave", 2-of-2 enclave + auth share | Split-key precedent (F); Shamir sharing in a cloud enclave, not EC maths | docs.privy.io/security/wallet-infrastructure/architecture |
| Privy / Magic iframe isolation | — | UNVERIFIED |
| Juicebox SDK: Shamir sharing, 2HashDH OPRF with DLEQ, Noise_NK_25519 | Split-key-with-PIN precedent uses EC (fails HAG-15 as built) | github.com/juicebox-systems/juicebox-sdk |
| Signal SVR: SGX enclave enforces "maximum failed guess count" | Server share + rate limit; relies on enclave trust (2019 post) | signal.org/blog/secure-value-recovery/ |
| WalletConnect dapp→wallet deep-link signing | — | UNVERIFIED (spec page did not load) |
| Android Protected Confirmation (trusted UI) | Page shows no deprecation; device support unknown; signs with an asymmetric (RSA/EC) key, so it is out under HAG-15 | developer.android.com/privacy-and-security/security-android-protected-confirmation |
| iOS credential provider custom types; Apple PRF on native passkeys | — | UNVERIFIED |

**Finding:** no published system keeps keys from the host app without moving them out of the host's process (separate app, OS service, cross-origin iframe, or hardware). In-process SDKs only reach G1 where the hardware can run the operation.

## 5. The secure protocol, the candidate default and switchable options (for the owner to choose)

**The most secure protocol:** keys and proving in a separate Zaru app on mobile (`zaru_app`, option C), which meets G1 to G3; it costs a second install, app-switch UX, app-store releases and reverses the HAG-13 "No new component" answer. On the web, nothing reaches G1 without a frame on a separate, Zaru-hosted origin (E), which costs a Zaru web service that sees users' IP addresses. Neither works for every developer, so the candidate default below is weaker; the balance with how developers use Zaru is the default rationale after the table.

One interface, `KeyCustody`, with an id per mode. The SDK labels are draft wording.

| Mode | One-line SDK label | Goals met | Platforms |
|---|---|---|---|
| **`in_app_sealed`** (candidate default) | iOS, Android: "Keys live in this app, sealed by device hardware. This app can read your data in this app only." Web: "Keys live in this site, protected by software only. This site can read your data on this site only." | none of G1–G4; per-app cap; thief-proof on mobile | iOS, Android (hardware sealing); Web (software sealing only) |
| `in_app_hardware_only` | "Keys never leave device hardware; each unlock needs your face, fingerprint or PIN." | G1 for hardware-capable keys, G2 | iOS (PQ only if verified and it fits D-007 and D-009), Android; not Web |
| `isolated_frame` (web) | "Keys live in a separate secure frame this site cannot read." | G1 on web against the site, not against the frame's server | Web. Needs an owner ruling: Zaru-hosted breaks the IP-address rule and adds a component; developer-hosted protects nothing |
| `zaru_app` | "Keys live in the Zaru app; it asks you before this app may use them." | G1, G2, G3 | Android strong; iOS weaker; needs owner to revisit HAG-13 |

Why `in_app_sealed` as default: lowest developer cost, works on all three platforms, and the honest statement of its limit is short. Its limit (host app reads its own users' keys and data) must then be written down, which is a `decisions.md` change beside D-003 for the owner to approve. Higher modes are for apps whose users should not have to trust the app vendor (health, finance, journalling).

**Ruled out:**
- `os_passkey_prf` (WebAuthn PRF / device passkey unlock, as sole protection or extra step): a passkey is an EC or RSA signing key that signs at every use, and CTAP carries PRF data over P-256. Agent reading of HAG-68 ("No elliptic-curve signatures in Zaru at all") rules it out in every role.

**Proposed for rejection (owner confirms):** split key with server share (F) as a standalone mode: it does not stop the host app on its own, and it conflicts with D-002.

## 6. Questions for the owner (one reply)

1. **Default.** Out of the box, should an app that uses Zaru be able to read its own users' keys and data inside that app, and nothing in other apps? That is the easiest option for developers and works on iPhone, Android and the web. If yes, we write that limit into the binding decisions, and you approve the wording. If no, the default must be stronger, which costs developers more (see 2).
2. **Stronger options.** Which should the first release offer as choices for apps that need them, such as health or finance apps?
   (a) Keys never leave the phone's security chip; the user confirms each unlock with face or fingerprint. Phones only. Not every operation can run in the chip.
   (b) Web only: keys live in a separate Zaru-hosted frame the site cannot read. Zaru would run a web service that sees users' IP addresses, which breaks a current rule.
   (c) A separate Zaru app holds the keys and asks the user before any app uses them. Strongest. Users must install a second app. It reverses your "no new component" answer and needs app-store releases.
3. **Apple's new security-chip post-quantum keys.** May we test them for the device-key work? Apple has not confirmed the strength level Zaru requires, and its example mixes in an elliptic curve that we would not use.

Device passkeys are not asked: HAG-68 settles them (agent reading, §3).

### Technical versions (for agents and consultants)

1. Accept `in_app_sealed` as default with its limit (host app reads its own users' keys and data) stated beside D-003, a `decisions.md` change? Or require a stronger default?
2. Which other `KeyCustody` modes ship in the MVP (M3): `in_app_hardware_only`; `isolated_frame` (needs a ruling on who hosts the frame origin, against the OHTTP / no-IP non-negotiable, D-014 and HAG-13); `zaru_app` (needs HAG-13 revisited)? Any use of hardware HMAC or hardware AES modes beyond D-011 sealing also needs a primitives ruling (D-005, D-009).
3. May the Apple Secure Enclave ML-KEM/ML-DSA support be evaluated for E3.1 (new platform dependency)? Parameter sets unconfirmed; Apple's example is X-Wing (ML-KEM-768 + X25519); any use must fit D-007 and D-009.
