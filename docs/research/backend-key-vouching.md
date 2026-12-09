# Research: who vouches for a backend server's key

2026-12-09 · Follow-up research for hive card HAG-64, question 1 (owner-queue entry E0.6-35) · Status: **research only, decides nothing**

Starts from [`strict-channel.md`](strict-channel.md) part A (on `main` at `ee50556`) and its review in `docs/reviews/research-strict-channel-key/`. It does not repeat that note's route table; it compares concrete designs on the four axes the owner named and gives a recommendation for each mode. It is not spec text: the channel is specified in E0.9 ★ and reviewed by the consultants.

## 0. The owner's answer, word for word, and the short answer

The question on card HAG-64: **"Who vouches for a backend server`s key?"** The owner's answer (tasks.json, humanQA `a`):

> investigate more on which would be the most secure and maintainable while also being private and not so controlling

**Short answer.**

- **Unlisted (the default the owner chose).** The developer's own **root key** (SLH-DSA-SHAKE-256s, kept offline) is built into the app, with a **backup root** beside it. The root signs a **medium-term signing key** every few months; that key, held by the developer's server, signs **short-lived backend keys** every few days automatically. The backend shows the whole chain in the handshake. Zaru is not in the path at all: it learns nothing, cannot block anything, and a compromised Zaru cannot pose as the backend. Backend keys rotate with no app update; losing one root is recovered with the backup, with no app update (§3.1).
- **Listed (on request).** The same chain, **plus** the client requires proof that the backend key is recorded in Zaru's public log, co-signed by independent witnesses from M4. This note recommends that Zaru **records** the key but does **not certify** it: a Zaru certificate adds no independent lock once the developer's root is in the app, and it would let Zaru refuse or revoke an app (§2.3, §3.2). That differs from the "listed" option as the owner saw it on the card ("Zaru vouches for the backend's key"), so it is owner question 1 (§6).
- **Cost.** Both modes share one client check; listed adds an inclusion-proof check the client already runs for sign-in. Rough size for M3: unlisted about 5 to 8 agent-weeks, listed about 2 to 4 more, both before red team and consultant review (§5). Witnesses are already M4 work (E4.3, H10).

Settled and taken as given (owner answers on HAG-64 unless noted): a key the app already trusts is always needed ("Accept"); no weaker option such as trust on first use ("No"); the developer chooses, default **unlisted** ("Unlisted by default, listed on request"); signatures SLH-DSA-SHAKE-256s only (HAG-67); no elliptic-curve or RSA anywhere (HAG-15, HAG-68); developer options only at or above the security floor (HAG-67).

Citations: `[D-nnn]` is a row of `docs/decisions.md`; `[P:En]` a task row of `docs/implementation-plan.md`; `[ADR-nnnn]` a file in `docs/adr/`; `[SC §x]` a section of `strict-channel.md`; all on `main` at `ee50556`. `[Sn]` is an outside source in §7, read first-hand on 2026-12-09 unless marked **UNVERIFIED**.

Terms:
- **Root key:** the developer's long-lived signing key whose public half is built into the app. Kept offline, used a few times a year.
- **Medium-term signing key:** a key the root certifies for a few months; it lives on the developer's server and signs backend keys automatically.
- **Backend key:** the D-007 key-exchange (KEM) key the backend proves itself with in each handshake, by decapsulating (the KEMTLS approach [SC §A.1]). Valid for days.
- **Chain:** root → medium-term key → backend key, each link an SLH-DSA signature with an expiry.
- **Log, witness:** Zaru's append-only Merkle log (D-019, E4.1); a witness is an independent party that checks the log only grows before co-signing its head [S5].

---

## 1. The four axes, made testable

| Axis | What we score |
|---|---|
| **Security** | Who can pose as the backend: an outsider; a thief of one key; **a compromised Zaru** (operator, insider or stolen Zaru key). Whether a wrong key is *prevented* or only *detected*. |
| **Maintainability** | Rotating backend keys; losing a key; a stolen key; how often an app update is forced; what the developer must run or guard. |
| **Privacy** | What Zaru, or anyone reading public data, learns about which apps use Zaru and which users use which app. |
| **Control** | What any single party, Zaru included, can decide alone: block an app, revoke it, or impersonate it. |

One fact sits under every option (reasoning, as [SC §1] notes): the app store delivers the client code, so a store or a hostile build can swap any pinned key or switch off any check ([ADR-0043], a non-goal). Likewise the developer's build trusts the Zaru SDK it pulls in, checked against the release log ([ADR-0043]). Neither differs between the options below, so the comparison leaves them out.

## 2. The candidates

### 2.1 What each candidate is

| # | Candidate | How it works |
|---|---|---|
| C1 | **Developer key built into the app** | The backend's key itself is pinned in the build. [SC route 1] |
| C2 | **Developer root, offline, signs short-lived backend keys** | The root is pinned; the backend presents root → (medium-term key →) backend key. Precedents: TLS delegated credentials, short-lived keys signed by the certificate key, 7 days at most by default [S2]; Tor directory authorities, whose offline identity key certifies a medium-term (3 to 12 months) signing key [S4]. |
| C3 | **C2 plus a backup root** | Two roots pinned. Either can sign; a **rotation statement** signed by the surviving root retires a lost one and the backend presents it in the handshake. Precedents: TUF, where root keys "should be kept offline" and a new root version must be signed by a threshold of the old keys [S1]; Android APK Signature Scheme v3, where "the cert in each node sign[s] the next in the list" so an app can change its signing key in an update [S3]. |
| C4 | **Zaru-issued certificate plus log (listed)** | Zaru's issuer signs `(app_id, backend key, expiry)` and logs it; the backend presents certificate and inclusion proof. [SC route 6, A.4] |
| C5 | **Independent witnesses co-sign the log** | From M4, at least two independent witnesses co-sign each log head after checking it is consistent with what they saw before [S5]; D-019, E4.3, H10. Chrome's rule for web certificates is the same idea: "at least two SCTs must be issued from distinct CT log operators" [S6]. An add-on to any option that uses Zaru's log. |
| C6 | **Developer-run key transparency** | The developer runs their own log of their backend keys; clients check inclusion against a log key pinned in the app. [SC route 3] |
| C7 | **C3 plus required entry in Zaru's log, no Zaru certificate (listed, recommended)** | The developer's chain as in C3, and the client also requires an inclusion proof that the backend key is in Zaru's log; witnesses from M4 (C5). Zaru records, it does not approve. Precedent: Certificate Transparency logs record what a CA issued without being the CA [SC S7]. |

### 2.2 Scores

`+` good, `0` neutral, `−` weak, `−−` fails the axis. "Compromised Zaru" means whoever controls Zaru's signing or issuer keys or its servers.

| # | Outsider | Thief of one developer key | **Compromised Zaru** | Rotation without app update | Key loss without app update | Developer effort | What Zaru learns | Single-party control |
|---|---|---|---|---|---|---|---|---|
| C1 | + prevented | −− impersonates until app update | **+ not in path** | −− every rotation | −− | low (one key) but frequent releases | **+ nothing** | + developer only |
| C2 | + prevented | 0 backend key: expires in days; root: −− until app update | **+ not in path** | **+** | −− root loss forces update | medium: offline root, automated renewal | **+ nothing** | + developer only |
| C3 | + prevented | 0 as C2; one stolen root still impersonates until both roots are replaced (see §3.1) | **+ not in path** | **+** | **+** one root lost: backup recovers | medium-plus: two offline roots in separate places | **+ nothing** | + developer only |
| C4 | + prevented | n/a (no developer key) | **−− impersonates any app; before M4 even detection rests on Zaru not forking the log** [SC §A.3] | + | + Zaru re-issues | lowest | − the app list (public) | **−− Zaru can refuse, revoke or forge** |
| C4 + developer root | + prevented | + needs Zaru too, *if* Zaru's ownership check does not rest on the stolen root (§2.3) | + needs the developer root too | + | 0 as C2 or C3 | medium-plus | − the app list (public) | **− Zaru can block the app by refusing to issue** |
| C5 | adds detection | adds detection | turns "Zaru could hide a fork" into "Zaru and its witnesses must collude" ([ADR-0066] accepts that residual risk) | n/a | n/a | none for developers | none extra | spreads log control over Zaru plus witnesses |
| C6 | + | detects a stolen root's keys, if clients check | + not in path | + | − the log key is one more pinned key | high: run a log, find witnesses [SC §A.3] | + nothing | + developer only |
| **C7** | **+ prevented** | **+ prevented for backend keys; a stolen root's new keys must be logged, so they are detected** | **+ cannot impersonate (no developer root); can only refuse to log** | **+** | **+** as C3 | medium-plus, plus a log monitor the server SDK runs | − the app list (public), by choice | **0 Zaru can delay by refusing to log, visibly; cannot revoke or forge** |

### 2.3 Two findings that change the picture

**(a) A Zaru certificate adds no independent lock once the developer's root is in the app.** The value of "Zaru and the developer both vouch" is that an attacker must break both. But a Zaru issuer must decide whom to certify for an `app_id`, and no doc defines that check (new E0.9 work [SC §A.2]). The natural check, "the request is signed by the developer's root", passes for anyone who stole that root, so the second lock is the same lock. A check on something else (a web domain, an account login) rests on TLS or passwords, which D-004 and D-010 do not let us rely on. So the certificate gives little extra security, while it costs an issuance service, an issuer root to guard (no managed KMS holds SLH-DSA-SHAKE-256s, owner-queue H2-1) and the power to refuse or revoke any listed app. Reasoning, not from a source; the consultants should test it.

**(b) The log is what a second party adds, and it adds detection, not prevention.** Requiring the backend key to be in a public log means a thief of the developer's root cannot use new keys quietly: they must be logged, and the server SDK's monitor sees any key under its root it did not request ([ADR-0067] already asks E0.9 which log checks the server SDK runs). Witnesses (C5) make that detection independent of Zaru [S5], [SC S8]. Zaru logging is mechanical: it checks the entry is well formed and signed by the chain it names, not who the developer is.

## 3. Recommended designs

### 3.1 Unlisted (default): C3, the developer's root and backup root, three tiers

1. **Root set.** The developer generates two SLH-DSA-SHAKE-256s roots, primary and backup, kept offline in separate places (a hardware token, a printed seed, a safe). Both public keys are built into the app. Public keys are 64 bytes each ([`plan-simplification.md`](plan-simplification.md), citing FIPS 205).
2. **Medium-term signing key.** The primary root signs `(app_id, medium-term key, expiry)` a few times a year. Tor's equivalent lives 3 to 12 months [S4]; E0.9 sets the maximum.
3. **Backend key.** The developer's server, through the server SDK, renews the backend's D-007 KEM key and signs `(app_id, backend key, expiry)` with the medium-term key, on a timer, with no person involved. RFC 9345's default ceiling of 7 days [S2] is a reasonable starting point for E0.9.
4. **Handshake.** The backend presents the chain; the client checks every signature back to a pinned root, every expiry, that `app_id` matches its own (bound as [ADR-0061] requires), then authenticates the backend by its decapsulation. The client fetches nothing, so nobody learns anything per user. The client may cache a chain it has checked, so the ~30 KB signatures ([`plan-simplification.md`](plan-simplification.md)) need not cross on every sign-in.
5. **Losing a root.** The surviving root signs a **rotation statement**: "root set is now {surviving root, new backup}". The backend presents it with the chain; clients that still pin the old pair accept it because a pinned root signed it, as in TUF's chained root versions [S1] (TUF's step-by-step rule was read only in summary: **UNVERIFIED** word for word) and Android v3's signing lineage [S3]. The next app release pins the new pair; no forced update.
6. **A stolen key.** A stolen backend key expires within days. A stolen medium-term key lasts until its expiry (months) unless clients learn of revocation, which they cannot without a fetch; shorter medium-term lifetimes trade developer effort for exposure. **A stolen root** lets the thief sign their own chain and rotation statements; with "either root may sign", the developer cannot out-vote the thief and must ship an app update with a new root set. A rule of "any 2 of 3 roots for a rotation statement" (TUF-style thresholds [S1]) fixes that at the cost of a third offline key; owner question 2.
7. **Clock.** Expiries need a trustworthy clock, and a network attacker may set a device's clock back to revive an expired stolen key. The client can use the newest Zaru log head it already holds (signed time, fetched the same for every app) as a lower bound. For E0.9; this reuses Zaru's log only as a public clock, not as a voucher.

**Against a compromised Zaru:** Zaru holds no key in this chain and is asked nothing, so it cannot impersonate, block, revoke or observe. What remains is shared by every option: the SDK Zaru ships (checked by the developer's build against the release log, [ADR-0043]).

### 3.2 Listed (on request): C7, the same chain plus a required log entry, witnessed from M4

1. Everything in §3.1.
2. When the server SDK makes a new medium-term or backend key, it appends `(app_id, root set, key, expiry, chain)` to Zaru's log (through OHTTP like every other request) and receives an inclusion proof.
3. The client requires that inclusion proof, checked against a log head it already holds for sign-in or a newer global head, the same for every app, so no app-specific fetch [SC §A.4 step 2]. The backend presents the proof in the handshake.
4. The server SDK monitors the log for entries under its root set it did not make and alerts the developer.
5. From M4, heads carry at least two independent witness co-signatures (E4.3, H10); clients require them.

What listing buys: anyone can see the app's key history, and a stolen root is detected rather than silent. What it costs: the app's name is public (the owner's own description of "listed"), and Zaru can delay a new key by refusing to log it. That refusal is visible to the developer, and clients keep accepting the last logged key until it expires. Reducing that further means letting the client accept any one of several logs run by different operators, as Chrome's rule does with log operators [S6]; that is post-M4 work and not proposed for the MVP.

### 3.3 Why not the others

- **C1 alone:** every rotation is an app release and a lost key strands the app. C2/C3 keep its privacy and control with none of that.
- **C4 alone:** fails the owner's "not so controlling" (Zaru can forge, refuse or revoke any app) and, before M4, its security against a compromised Zaru.
- **C4 plus the developer root:** what the card called "Zaru and the developer both". By §2.3 (a) it adds Zaru's power to refuse issuance without an independent second lock; C7 keeps the useful part (public record, detection) without the power to approve.
- **C6:** pushes running a log and finding witnesses onto every developer for detection that C7 gives through one shared log. Fine as a later option for unlisted developers who want detection without being named; not for the MVP.

## 4. Fit with what is already decided

- D-004, D-005 to D-009: SLH-DSA-SHAKE-256s signatures (HAG-67), D-007 KEM backend keys, SHAKE256 hashes. Nothing else.
- D-010 pins **Zaru's own** server keys in the SDK and logs them. Unchanged: these designs are about developers' backends.
- D-019: the log already carries server keys; C7 adds an entry type for developers' backend keys. Witnesses are already due at M4.
- HAG-64 "a trusted starting key is always needed": the developer's root set is that key.
- Plan-simplification gate ([`plan-simplification.md`](plan-simplification.md) §5): the backend proves itself by decapsulating with its certified KEM key, so no per-handshake signature. These designs meet it.
- Witness co-signatures must also be SLH-DSA-SHAKE-256s. The public witness specification uses ML-DSA-44 or Ed25519 ("Witnesses SHOULD use ML-DSA-44" [S5]); neither is allowed here (HAG-67, HAG-15), so existing public witnesses cannot be used as they are. E4.3 and the witness agreements (H10) must require it.
- Custody: the developer's roots are the developer's; Zaru holds no key for either mode, so H2-1 (where Zaru's own SLH-DSA keys live) gains no new key from this work. That is one reason this note prefers C7 to C4.

## 5. What it costs to build for M3

Estimates by this note, not measured; S, M, L as the plan uses them. Red team (E13) and consultant review come on top, as for every ★ item.

| Piece | Unlisted (C3) | Listed adds (C7) | Fits under |
|---|---|---|---|
| Chain format: root set, medium-term key, backend key, rotation statement; spec text | M | log entry type: S | E0.9 ★ |
| Client check: signatures, expiries, `app_id`, rotation statements, clock floor from log head; policy fixed at build time and in the transcript [SC §A.5] | M | require inclusion proof and (M4) witness co-signatures: S, reuses E4.2 | E5.3 ★, E1.x core |
| Server SDK: automatic backend-key renewal, presenting the chain | M | append to log, log monitor and alert: M | E12.3 |
| Developer tooling: generate root pair offline, sign medium-term keys, sign rotation statements; docs on keeping roots | S to M | none | E8.x, E12.x |
| Regression app scenarios (D-025): rotation, root loss, expired key, wrong `app_id`, missing log entry | S | S | E9.x |
| Zaru-side service | **none** | log accepts the new entry type: S (E4.1) | E4.1 |
| Witnesses | none | already M4 (E4.3, H10); must use SLH-DSA | E4.3 |

Rough total: unlisted about 5 to 8 agent-weeks; listed about 2 to 4 more. Not building a Zaru issuer (C4) saves an issuance service, an `app_id` ownership check that no doc defines, and an issuer root in custody.

## 6. Owner questions

**Q1. For listed apps, should Zaru only record the backend's key in its public log, or also sign a certificate for it?**
- **Record only (recommended).** The developer's own key vouches; Zaru's log makes every key public and witnessed, so a stolen developer key is caught. Zaru cannot forge, revoke or approve an app; it can only refuse to log, which the developer sees. No Zaru signing service to build or guard.
- **Record and certify** (as the card first described "listed"). Zaru also signs each backend key. Adds Zaru's approval, but no real second lock, because Zaru would have to trust the developer's own key to decide whom to certify; and it gives Zaru the power to refuse or revoke any listed app.

**Q2. If a developer's offline root key is stolen, should recovery work without an app update?**
- **No, keep two keys (recommended for the MVP).** A main key and a backup. Losing one is fixed with no app update; a stolen one needs an app update with new keys. Simplest for developers.
- **Yes, require three keys.** Changing keys needs any two of three, so a thief holding one cannot block the fix and no app update is needed. One more key for every developer to keep safe in a separate place.

## 7. Sources

Read first-hand on 2026-12-09 unless marked **UNVERIFIED**. Sources marked `[SC Sn]` were read first-hand for `strict-channel.md` and checked by its reviewer; not reopened here.

- **[S1]** The Update Framework Specification, version 1.0.37, last modified 8 October 2026. https://theupdateframework.github.io/specification/latest/ — §2.1.1: "The root role's private keys MUST be kept very secure and thus should be kept offline."; "If less than a threshold of Root keys are compromised, the repository should revoke trust on the compromised keys."; "If a threshold of root keys is compromised, the Root keys should be updated out-of-band". §4.3: THRESHOLD is "A positive integer number of keys (>=1) of that role whose signatures are required". The client's root-update steps (§5.3.1, §5.3.4: version N+1 signed by a threshold of version N's keys and of its own) were read only in a summary of the truncated page: **UNVERIFIED** word for word.
- **[S2]** RFC 9345, *Delegated Credentials for TLS and DTLS*, July 2023. https://www.rfc-editor.org/rfc/rfc9345.html — §3: "The private key used to sign a credential corresponds to the public key of the peer's X.509 end-entity certificate"; "In the absence of an application profile standard specifying otherwise, the maximum validity period is set to 7 days."; §1: "Short-lived certificates may be used to limit the exposure of keys". Its certificates are typically RSA or ECDSA (banned here); cited for the delegation model only.
- **[S3]** Android Open Source Project, *APK signature scheme v3* (undated page). https://source.android.com/docs/security/features/apksigning/v3 — "gives apps the ability to change their signing key as part of an APK update"; "The proof-of-rotation data structure is built by having the cert in each node sign the next in the list"; "imbuing each new key with evidence that it should be as trusted as the older key(s)". The page does not say in so many words that devices holding the old key accept the update; that is inferred from the design.
- **[S4]** Tor directory protocol, version 3 (undated). https://spec.torproject.org/dir-spec/ and its outline and key-certificate pages — identity keys "stored offline, and used to certify medium-term signing keys that can be rotated"; "Every key certificate contains a medium-term (3-12 months) “authority signing key”." Tor's keys are not post-quantum; cited for the key tiers only.
- **[S5]** C2SP, *tlog-witness* and *tlog-cosignature* (editor's copies, undated; cite tlog-cosignature v1.1.0). https://github.com/C2SP/C2SP/blob/main/tlog-witness.md, https://github.com/C2SP/C2SP/blob/main/tlog-cosignature.md — "Witnesses verify that the checkpoint is consistent with their previously recorded state of the log."; "Log clients can verify a quorum of cosignatures to prevent split-view attacks."; "Witnesses SHOULD use ML-DSA-44."; two algorithms are specified, ML-DSA-44 and Ed25519.
- **[S6]** Chrome Certificate Transparency Policy (undated). https://googlechrome.github.io/CertificateTransparency/ct_policy.html — "at least two SCTs must be issued from distinct CT log operators as recognized by Chrome."
- **[S7]** FIPS 205, *Stateless Hash-Based Digital Signature Standard*, published 13 August 2024. https://csrc.nist.gov/pubs/fips/205/final — date read first-hand. The SLH-DSA-SHAKE-256s sizes used here (signature 29,792 bytes, public key 64 bytes) are taken from `plan-simplification.md`, which cites FIPS 205; this note could not extract the PDF table: **UNVERIFIED** here.
- **[SC S7]** RFC 9162, Certificate Transparency 2.0. **[SC S8]** IETF KEYTRANS architecture draft (fork detection needs "a trusted third party, anonymous communication with the transparency log, or peer-to-peer communication"). **[SC S13]** KEMTLS (server authenticated by a KEM key, which still needs a signature from an anchor).

[ADR-0043]: ../adr/0043-client-code-delivery-non-goal.md
[ADR-0061]: ../adr/0061-app-id-binding-requirement-on-e0-9.md
[ADR-0066]: ../adr/0066-colluding-witnesses-accepted-cross-check-to-e4-3.md
[ADR-0067]: ../adr/0067-backend-split-view-requirement-on-e0-9.md
