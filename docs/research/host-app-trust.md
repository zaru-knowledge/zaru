# Research: is the host app trusted with its own users' keys and data?

2026-12-09 · Research for owner-queue entry E0.6-34 (hive card HAG-63; threats B-7, C-13; finding F-04) · Status: **research only, decides nothing**

The owner's answer to E0.6-34, word for word: *"Research it first, determine what the secure protocol is and determine the balance of that with how a developer would utilize Zaru in a broad way."* This note lays out where keys can live, what each place protects against a malicious or hacked host app, what it costs a developer, how it fits the owner's rulings, and a candidate default with switchable options. It is not spec text; E0.9 ★ and the consultants own the protocol.

Terms:
- **Host app:** the app (or web page) that embeds the Zaru SDK.
- **Key oracle:** a host app that cannot read a key but can ask for it to be used (decrypt this, prove that) while it runs.
- **Hardware binding:** a key the operating system keeps in secure hardware, which the app can use but cannot export.

## 0. The core fact

Whatever data the app shows or processes is plaintext inside the app. No key placement changes that: a host app that displays a record has that record. Key placement can only change **what the host app keeps after it stops being trusted**: whether it can copy the long-term keys `k_id` and `k_data` off the device and decrypt or impersonate later, offline, in bulk, without the user present.

So the realistic goals, in rising cost, are:
- **G1** No copy of `k_id` / `k_data` ever exists in the app's memory (no key exfiltration).
- **G2** Each use of a key needs the user present (limits the oracle to what the user does).
- **G3** Each use is scoped (one collection, one `app_id`) and shown to the user in UI the app cannot draw over.
- **G4** Data the user did not open is never decrypted inside the app.

Per-app accounts (HAG-13, ADR-0047) already cap the damage at that one app's account; no option below changes that.

## 1–2. Where keys can live

| # | Place | Protects against a malicious/hacked host app | Does not protect | Developer cost |
|---|---|---|---|---|
| A | **In-app SDK, keys sealed by hardware AES** (today's design, D-011) | Other apps; a thief with a locked device; offline theft of the sealed blob | The host app: the SDK unseals `k_id`/`k_data` into the app's own process, so app code can copy them (B-7, C-13). Meets none of G1–G4 | Lowest: add package, `Zaru.init`. iOS, Android, Web. No extra UX |
| B | **In-app SDK, keys never unsealed: every operation runs inside the hardware key store** | G1 for keys the hardware can run: the key stays in the Secure Enclave / Keystore; the app gets results only. With per-use authentication, G2 | Oracle while running. Today hardware runs AES/HMAC, not SHAKE256 KDFs or the STARK prover, so `k_id` (pseudonyms, proofs) and `k_data`'s SHAKE256 derivations cannot run there (see §3). Web has no equivalent beyond PRF (option D) | Low to medium: same API; biometric prompts per use if G2 is chosen; works only where the hardware supports the operation |
| C | **Separate Zaru app (wallet pattern)**: keys and proving live in one Zaru app; host apps ask it by app switch / IPC | G1 (keys never in host process); G2 and G3 (the Zaru app owns its UI and can show "App X asks to unlock collection Y"); can enforce `app_id` from the caller's verified identity (ADR-0061) | Plaintext the host receives. Cross-developer IPC is weak on iOS (no keychain sharing across teams; URL/universal-link round trips only). Users must install a second app. Contradicts the option the owner chose in HAG-13 ("No new component"), so needs an owner ruling | High: SDK becomes a client of the Zaru app; install prompt; app-switch UX on each sign-in/unlock. Android: bound service with caller check. iOS: universal links. Web: not possible as an app; nearest is D or E |
| D | **OS credential provider / passkey-style service** (WebAuthn PRF, Credential Manager, Digital Credentials API) | The OS binds the credential to the app's / site's relying-party ID, so a hostile app cannot ask under another app's ID (helps F-22). PRF gives a per-credential symmetric secret the page never stores. Digital Credentials API: OS-mediated, user-mediated presentation from a wallet | The PRF output is returned *to the page/app*, so the host can copy it (fails G1 for whatever it protects). Standard providers carry only passwords, passkeys and (Android) digital credentials, not custom Zaru proofs. Passkey signatures and the CTAP transport use P-256 (§3) | Medium: uses OS APIs the developer may already use. Platform support uneven. Familiar UX (system sheet) |
| E | **Isolated origin / process inside the host** (web: cross-origin iframe on a Zaru-controlled origin; mobile: separate process is still the host's UID, so no gain) | Web: the parent page cannot read the iframe's storage or memory (same-origin policy); keys stay in the iframe; G1 on web | Overlay/phishing by the parent page; the iframe origin's server (Zaru) is trusted for the code it serves (web already "lower assurance", D-016). Browser storage partitioning keys the iframe's storage by top-level site, which matches per-app accounts | Medium: SDK loads an iframe; no extra install. Web only |
| F | **Split key with a server share**: device share + server share, combined per use | A copy of the device share alone is useless; the server can rate-limit and revoke | The host app sees the combined key or the plaintext when it is used, so it still exfiltrates (fails G1 unless combined with B/C/E). The server must authenticate the user to release a share, which pulls against D-002 (anonymous) and adds a Zaru-run availability dependency. Published designs use EC primitives (§4) | High: network round trip per unlock, server component, recovery interplay with D-015 |

## 3. Fit with owner rulings

- **No elliptic curve or RSA anywhere (HAG-15 "Banned outright"; HAG-68 "No elliptic-curve signatures in Zaru at all").** Secure Enclave and StrongBox *asymmetric* keys are EC/RSA (StrongBox lists RSA 2048, AES 128/256, ECDSA/ECDH P-256, HMAC-SHA256, 3DES). What hardware binding can still do without EC: **AES-256 and HMAC keys** that never leave hardware, gated per use by biometrics (Android Keystore user-auth keys; iOS Keychain items whose secret key "always requires a round trip through the Secure Enclave", ACLs "evaluated inside the Secure Enclave"). That supports sealing (D-011) and an HMAC-based derivation step inside hardware, but not SHAKE256 or the STARK. **New since 2025:** Apple says iOS 26 CryptoKit ML-KEM and ML-DSA have "Secure Enclave support" (WWDC25 session 314). That would allow a post-quantum hardware-bound key on Apple devices; API names and key sizes (ML-KEM-1024? ML-DSA-87?) are UNVERIFIED, and Android Keystore pages show no post-quantum algorithm. Key attestation chains are RSA/ECDSA-signed, so attestation cannot be load-bearing.
- **WebAuthn PRF** output is HMAC-SHA-256 over a per-credential secret (no number theory in the output), but CTAP's PIN/UV protocols carry salts and outputs over a P-256 key agreement. For roaming authenticators that transport is EC; whether platform passkeys use it is UNVERIFIED. Treat PRF as hygiene or one input among several, never sole protection, or ask the owner.
- **Per-app accounts (HAG-13).** A, B, D, E fit. C (separate app) reverses the "No new component" text of the chosen option; it needs a new owner answer.
- **D-002 / D-003.** D-003(2) already accepts "the app a user signs into knows that user". Reading the user's *data and keys* goes further and is not in D-003; stating it as an accepted limit would be a change to `decisions.md` (stop condition 3). F needs the server to recognize a share holder, in tension with D-002.
- **ADR-0061 (`app_id` binding).** D and C give OS-verified caller identity; A, B, E rely on whatever E0.9 specifies.
- **Developer-chooses principle** (owner, 2026-12-09: options per use case, one default per job, swappable behind an interface). The options below are shaped as one interface (`KeyCustody`) with one default.

## 4. Published precedent (read first-hand unless marked)

| Precedent | What it shows | Source |
|---|---|---|
| Apple Keychain: per-item AES-256-GCM keys; secret key round-trips through the Secure Enclave; "shared only between apps from the same developer" | Hardware AES sealing exists; no cross-developer key sharing on iOS (rules out C via keychain) | support.apple.com/guide/security/keychain-data-protection-secb0694df1a/web |
| Apple iOS 26 CryptoKit ML-KEM / ML-DSA with "Secure Enclave support" | PQ hardware binding possible on Apple | developer.apple.com/videos/play/wwdc2025/314/ |
| Android Keystore: "Key material never enters the application process"; keys limited to the creating app; per-operation user authorization; StrongBox algorithm list | Option B mechanics; EC/RSA limits | developer.android.com/privacy-and-security/keystore; source.android.com/docs/security/features/keystore |
| Android `Binder.getCallingUid()` returns the caller's Linux UID | Option C on Android can verify the calling app | developer.android.com/reference/android/os/Binder#getCallingUid() |
| Android credential provider handles passwords and passkeys (declared type constants) | Standard providers don't carry custom proofs | developer.android.com/identity/sign-in/credential-provider |
| Android Digital Credentials API: "any app [can] begin issuing its own custom digital credentials"; OpenID4VP | OS-mediated wallet presentation, custom types | developer.android.com/identity/digital-credentials |
| W3C Digital Credentials API: user-agent mediation, "all credential interactions are user-mediated" | Web wallet path | w3.org/TR/digital-credentials/ |
| WebAuthn L3: credentials "can only be accessed by origins belonging to that Relying Party"; disabled by default in cross-origin iframes | OS/browser enforces RP binding | w3.org/TR/webauthn-3/ §1, §5.10 |
| CTAP 2.2 hmac-secret: output = HMAC-SHA-256(CredRandom, salt), "scoped to a credential"; PIN/UV protocol uses "a fresh, random P-256 private key" | PRF math is symmetric; transport is EC | fidoalliance.org CTAP 2.2 PS §12.7, §6.5 |
| Safari 18 supports WebAuthn `prf` "to use for the encryption of user data" | PRF on Apple web | webkit.org/blog/15865 |
| WebAuthn PRF salt hashing and result format | — | UNVERIFIED (section not reached) |
| Same-origin policy: cross-origin windows give "very limited access"; storage of another origin unreadable; postMessage only | Option E | developer.mozilla.org Same-origin_policy |
| Storage partitioning keyed by top-level site | Option E matches per-app accounts | privacycg.github.io/storage-partitioning/ |
| EU Digital Identity Wallet ARF: wallet app with WSCA/WSCD, "private key export is not … supported"; RPs request via OpenID4VP / DC API; RP authenticated by access certificate | Separate-wallet precedent (option C) at national scale; its RP certificates are classical PKI | eudi.dev/latest/main/04-high-level-architecture/, 06-trust-model/ |
| Privy: keys "only accessible within the enclave", 2-of-2 enclave + auth share | Split-key precedent (F); relies on a cloud enclave | docs.privy.io/security/wallet-infrastructure/architecture |
| Privy / Magic iframe isolation | — | UNVERIFIED |
| Juicebox SDK: Shamir sharing, 2HashDH OPRF with DLEQ, Noise_NK_25519 | Split-key-with-PIN precedent uses EC (fails HAG-15 as built) | github.com/juicebox-systems/juicebox-sdk |
| Signal SVR: SGX enclave enforces "maximum failed guess count" | Server share + rate limit; relies on enclave trust (2019 post) | signal.org/blog/secure-value-recovery/ |
| WalletConnect dapp→wallet deep-link signing | — | UNVERIFIED (spec page did not load) |
| Android Protected Confirmation (trusted UI) | Page shows no deprecation; device support unknown | developer.android.com/privacy-and-security/security-android-protected-confirmation |
| iOS credential provider custom types; Apple PRF on native passkeys | — | UNVERIFIED |

**Finding:** no published system keeps keys from the host app without moving them out of the host's process (separate app, OS service, cross-origin iframe, or hardware). In-process SDKs only reach G1 where the hardware can run the operation.

## 5. Candidate default and switchable options (for the owner to choose)

One interface, `KeyCustody`, with an id per mode. The SDK labels are draft wording.

| Mode | One-line SDK label | Goals met | Platforms |
|---|---|---|---|
| **`in_app_sealed`** (candidate default) | "Keys live in this app, sealed by device hardware. This app can read your data in this app only." | none of G1–G4; per-app cap; thief-proof | iOS, Android, Web |
| `in_app_hardware_only` | "Keys never leave device hardware; each unlock needs your face, fingerprint or PIN." | G1 for hardware-capable keys, G2 | iOS (incl. PQ if verified), Android; not Web |
| `isolated_frame` (web) | "Keys live in a separate secure frame this site cannot read." | G1 on web | Web |
| `zaru_app` | "Keys live in the Zaru app; it asks you before this app may use them." | G1, G2, G3 | Android strong; iOS weaker; needs owner to revisit HAG-13 |
| `os_passkey_prf` (add-on, not sole) | "Unlock with your device passkey." | binds to app/site ID; hygiene under HAG-15 | iOS, Android, Web where supported |

Why `in_app_sealed` as default: lowest developer cost, works on all three platforms, and the honest statement of its limit is short. Its limit (host app reads its own users' keys and data) must then be written down, which is a `decisions.md` change beside D-003 for the owner to approve. Higher modes are for apps whose users should not have to trust the app vendor (health, finance, journalling).

Rejected as a standalone mode: split key with server share (F): it does not stop the host app on its own, conflicts with D-002, and published designs are EC-based.

## 6. Questions for the owner (one reply)

1. Accept `in_app_sealed` as default with its limit stated beside D-003 (a `decisions.md` change)? Or require a stronger default?
2. Which other modes ship in the first release: `in_app_hardware_only`, `isolated_frame`, `zaru_app` (needs HAG-13 revisited), `os_passkey_prf`?
3. May the Apple Secure Enclave ML-KEM/ML-DSA support be evaluated for E3.1 (new platform dependency)?
4. WebAuthn PRF rides on a P-256 transport for roaming keys: allowed as an extra input, or banned under HAG-15?
