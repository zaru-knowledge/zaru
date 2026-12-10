# Research: the strict-mode channel — how the client learns the backend's key, and what protects the traffic.

2026-12-09 · Research for owner-queue entries E0.6-35 (hive card HAG-64, red-team finding S4) and E0.6-36 (hive card HAG-65, red-team finding S5) · Status: **research only, decides nothing**

This note answers the owner's two questions, lays out options built from approved primitives only, and gives a recommended default for each. It is not protocol or spec text. The channel is specified in E0.9 ★ and built in E5.3 ★, E8.1 and E12.3; the consultants review it. Compatibility mode as D-012 defines it cannot exist ([ADR-0076], card HAG-68); whether a different one returns is open, so only strict mode is considered.

## 0. The owner's questions, word for word, and the short answers

**HAG-64 (E0.6-35).** The owner's answer:

> Using red team's findings, do more research to determine what the best answer is for a secure means of public key handling; is this something that is modular that the developer can determine how to handle? Is this something easy to just encrypt and have a specific ZK handshake?

- **"A secure means of public key handling."** Recommended default (§A.4): the backend's channel key is certified by a Zaru-run issuer with an SLH-DSA key, recorded in the transparency log, and **presented by the backend itself during the handshake** together with a log inclusion proof. The client checks the proof against log heads it already holds for sign-in, or a newer global head that is the same for every app (§A.4). The client asks Zaru nothing per app, so Zaru does not learn which app a client uses (the red team's objection to "fetch from Zaru's log"). The developer may add their own key pinned in the app, so that both must fall. Limit: without that pin, whoever holds the issuer key (including a malicious Zaru operator or insider) can impersonate any backend, and before witnesses exist (M4) even detecting that depends on Zaru not forking the log (§A.3).
- **"Is this something modular that the developer can determine?"** Yes, technically: a key-source interface with a small set of implementations (§A.5). But some choices do not meet D-004 (trust on first use alone, out-of-band alone at scale), and whether those may be offered at all in strict mode is the owner's call. The SDK must label each choice with what it rests on (§A.5 table).
- **"Is this something easy to just encrypt and have a specific ZK handshake?"** No, not on its own (§A.6). Encrypting to a key you have not authenticated means encrypting to whoever answers, which is the attacker in a man-in-the-middle. A zero-knowledge proof proves a statement *about something the verifier already trusts*; it cannot create that trust. The user's own sign-in proof authenticates the *client to the backend*; the problem here is the *backend to the client*. A handshake can prove "I hold the private key for a key that is in the log under a root you trust", which is exactly the recommended default, and it needs no zero knowledge because nothing in that statement is secret.

**HAG-65 (E0.6-36).** The owner's answer:

> Do the research to come up with an optimal solution to prevent hackers from accessing or decoding/reading. Determine a road-map for how the flow of this data can best be exchanged for security.

- **The hard limit (§B.2).** At a first contact between a fresh install and a backend, no secret exists that the D-004 attacker cannot also obtain, except one carried by a person outside the network. A secret built from an earlier session was itself sent under the key exchange, so an attacker who records every session (D-004 "records all traffic") and later breaks both key-exchange families unwinds the whole chain. A secret placed in the app binary is shared by every install and can be read by anyone who downloads the app.
- **"Optimal solution" (§B.5).** Recommended default, in layers: (1) user data the backend does not need in plaintext never rides the channel; it goes to the vault under symmetric keys only (D-009), so a later break of the key exchange yields only ciphertext; (2) the channel uses the D-007 pair with a fresh ephemeral exchange per session and a periodic re-key (ratchet), so stealing a key later does not open past or future traffic; (3) an optional out-of-band pre-shared secret for apps that can hand one over in person or on paper, so that for them both must fall; (4) the docs state plainly that, without (3), what does cross the channel is safe only while one of the two key-exchange families holds.
- **"A road-map for how the flow of this data can best be exchanged" (§C).** Every flow in `architecture.md`, what protects it today, what it rests on, what record-now-decrypt-later still yields, and an order of fixes.

Citations: `[A:n]` is `docs/architecture.md` line n on `main` (`5b97f6b`); `[D-nnn]` is a row of `docs/decisions.md` on `main`; `[TM:n]` is `docs/threat-model.md` and `[ADR-nnnn]` is a file in `docs/adr/`, both on branch `e0.6-threat-model` at `bbabe75` (merged to `main` since, as `4eafe2a`); `[P:En]` is a task row of `docs/implementation-plan.md` on `main`; `[Sn]` is an outside source in §E, read first-hand unless marked **UNVERIFIED**. The red-team findings S4 and S5 are quoted from its report to god (2026-12-09T14:51Z).

Terms used here:
- **KEM (key encapsulation mechanism):** public-key key exchange. Here, the hybrid of ML-KEM-1024 and Classic McEliece joined by a SHAKE256 combiner (D-007). "Both families" means lattices and codes.
- **Backend channel key:** the long-lived public key a strict-mode backend uses to prove who it is on the channel. It may be a KEM key (the backend proves itself by decapsulating) or a signature key (SLH-DSA or ML-DSA, D-008) that signs a fresh KEM key.
- **Trust anchor:** the first key a client trusts without being told to by anyone over the network.
- **Record now, decrypt later:** recording ciphertext today and decrypting it once the scheme protecting it breaks.
- **Forward secrecy:** stealing a long-lived key later does not open past sessions. It does **not** protect against a cryptanalytic break of the KEM itself.
- **Inclusion proof:** a Merkle path showing that an entry is in a log whose signed head the client holds.

---

## 1. The problem as the docs and the red team state it

| Fact | Source |
|---|---|
| D-010: "server keys are pinned in the SDK and published in the transparency log". Written for Zaru's own servers | [D-010], [A:27] |
| D-010 covers every security-relevant link, with no scope limit | [ADR-0055] |
| Strict mode: the backend issues the challenge, verifies the proof and "runs its own session from there" | [A:106]–[A:110] |
| The owner put the channel in scope: the SDKs provide it and the proof is tied to a key exchange with the backend | [ADR-0048] |
| How the backend's key reaches the client was sent to E0.9 but is missing from the E0.9 list (still so at `bbabe75`; [ADR-0074] says it is to be added) | S4; [TM:591]–[TM:608] |
| Pinned in the app binary: rests on store delivery, a non-goal | S4; [ADR-0043] |
| Fetched from Zaru's log: tells Zaru which app, against [ADR-0041] and [ADR-0042], and opens a split view of backend keys that F-29 does not cover | S4; [ADR-0067] |
| Whoever steals the backend's channel key can pose as the backend, pick challenges (linking users via F-09), feed a fake session, and read channel traffic | [ADR-0048] Consequences (from S4) |
| The channel carries app and user data under the hybrid key exchange alone; record now, decrypt after a break of both families | S5 |
| D-009 reading "never through a key exchange alone" covers pairing only and may not be cited for this channel | [ADR-0057], [ADR-0075] |
| No elliptic curve or RSA anywhere except TLS as transport, which nothing may rely on | HAG-15 ([ADR-0046]), HAG-68 ([ADR-0076]), D-010 |
| Every security level counts against the D-004 attacker | HAG-40 ([ADR-0059]) |
| Zaru attributes nothing to a tenant; the anonymity set stays global | HAG-23 ([ADR-0042]) |
| Client-code delivery by stores, registries and operating systems is a non-goal; the developer's build checks SDK artifacts against the release log | HAG-24 ([ADR-0043]) |

**One observation that changes how S4 reads (reasoning, not in any doc).** Every option below runs inside client code that the app store delivered. A store that ships a hostile build can swap a pinned key, and it can equally switch off a log check or a certificate check. So the store-delivery non-goal ([ADR-0043]) is under *every* route, not only under pinning. Pinning does not add a new dependency; it just makes the existing one visible. What differs between routes is (a) what *else* the key rests on, (b) how a key is rotated or revoked, (c) what Zaru learns, and (d) whether a wrong key is prevented or only detected.

---

## Part A — How the client learns the backend's key

### A.1 What the client must end up with

An authentic copy of one public key per backend, bound to the right `app_id`, current (not revoked), obtained without telling Zaru which app the client uses ([ADR-0041], [ADR-0042]), and resting only on approved primitives (D-005 to D-009). A KEM key alone can authenticate a server without any signature in the handshake (the KEMTLS design [S13]), but its public key still has to reach the client by one of the routes below.

### A.2 The six routes

| # | Route | How it works | Rests on (beyond store delivery, which all share) | What Zaru learns | Wrong key: prevented or detected? | Rotation and revocation |
|---|---|---|---|---|---|---|
| 1 | **Pinned in the app** | The developer bakes the backend key (or, better, the developer's own SLH-DSA root that signs rotating channel keys) into the app build | Nothing else | Nothing | Prevented, if the build is genuine | Rotating a pinned leaf key needs an app update. Pinning a developer root lets leaf keys rotate without one, but losing that root needs an app update. Web: the code server delivers the pin, so it is only as strong as the web lower-assurance statement ([ADR-0044]) |
| 2 | **Zaru-run key log, fetched by the client** | Zaru's log carries `(app_id, backend key)`; the client looks it up | SLH-DSA log heads; witnesses from M4; a check that the registrant owns `app_id` (new, unspecified work for E0.9: no doc defines it; related: [ADR-0061], which fixes how `app_id` is bound on the device) | **Which app the client uses**, unless the lookup is private | Detected (log), not prevented | Log entries; the client re-fetches |
| 2p | **…fetched privately** | As 2, but the client downloads every backend key (small while tenants are few) or looks it up by PIR (D-013) | As 2, plus LWE for PIR (F-24) if PIR is used | Nothing per app | Detected | As 2 |
| 3 | **Developer-run log (key transparency)** | The developer runs their own log of their keys; clients check inclusion | The developer's log key, which must itself reach the client (back to route 1 or 6); witnesses the developer must find | Nothing | Detected | Developer-run |
| 4 | **Trust on first use** | The client takes whatever key the backend shows the first time and remembers it, as SSH does [S9] | That the first contact was not intercepted | Nothing | Neither, at first contact; a later key change is caught | Any key change looks like an attack, or is accepted blindly |
| 5 | **Out-of-band** | A person compares a fingerprint, scans a code at a desk, or types one from a letter | A human channel the network attacker does not control | Nothing | Prevented, if people do the check | Repeat the check |
| 6 | **Post-quantum certificate, presented by the backend** | An issuer with an SLH-DSA root (or ML-DSA intermediate, D-008) signs `(app_id, channel key, expiry)`. The backend sends the certificate and a log inclusion proof in the handshake. The root is pinned in the SDK (as D-010 already does for Zaru's servers). Web: the pinned root also comes from the code server, as in route 1 ([ADR-0044]) | The issuer's root key (where it lives is open: owner-queue H2-1); its check that the requester owns `app_id` (new, unspecified work for E0.9; related: [ADR-0061]); the log and, from M4, witnesses | **Which apps registered**, at issuance only; the log is public, so everyone learns that list, not only Zaru. Nothing per client, because the client fetches nothing | Prevented for anyone without the issuer key; a rogue issuance by the issuer itself is **detected** in the log by the developer, who monitors their own `app_id` (the Certificate Transparency model [S7]). **Limit against a malicious Zaru:** an operator or insider holding the issuer key can impersonate any backend that does not also use the developer pin; and until witnesses exist (M4), the same operator runs the log the developer's monitor reads and can show that monitor a view without the rogue certificate (split view, F-28, F-29), so before M4 even detection depends on Zaru not forking the log | Short-lived certificates; the backend renews; no client-side revocation fetch needed |

Public precedent for each route (§E): pinning and TOFU in SSH [S9]; public CA plus append-only logs in Certificate Transparency [S7]; key transparency directories with client lookups in the IETF KEYTRANS work [S8], CONIKS [S10] and WhatsApp's directory [S11]; key transparency plus optional human comparison of short codes in Apple's Contact Key Verification [S16]; out-of-band comparison of identity keys as the only defence against a malicious server in Signal's X3DH and Sesame [S17]; post-quantum certificates in RFC 9881 (ML-DSA) and RFC 9909 (SLH-DSA), and certificates that integrate public logging in the IETF Merkle Tree Certificates draft [S12]. Two cautions from the sources: Certificate Transparency leaves the detection of a log that shows different views to different clients ("gossip") undefined [S7], and the key transparency architecture says detecting forks needs a trusted third party, anonymous communication with the log, or peer-to-peer communication [S8] — which is why witnesses (D-019, M4) matter for routes 2, 3 and 6. Note: the privacy-preserving lookups in CONIKS use an elliptic-curve verifiable random function [S10], which is banned here (HAG-15, HAG-68); any private lookup must use PIR or a full download instead.

### A.3 What each route still costs under D-004

- **Route 1** is honest about its base but makes every developer a key custodian and ties rotation to app releases. Alone, it is the strongest against Zaru (Zaru is not in the path at all).
- **Route 2** as the red team described it fails [ADR-0041]/[ADR-0042]. **Route 2p** fixes the privacy leak but asks every client to download or PIR-query a growing table, and still leaves Zaru able to show a split view of a backend's key to one client until witnesses exist (M4, D-019).
- **Route 3** moves the bootstrap problem one level up: the client still needs the developer's log key.
- **Route 4** fails D-004 outright at the moment that matters most: the first sign-in, which carries the enrollment proof and the first session. A D-004 attacker who intercepts it can pose as the backend for that client indefinitely.
- **Route 5** is sound but does not scale to consumer apps; useful for enterprise and high-assurance apps, and as a second factor.
- **Route 6** concentrates trust in the issuer's root key, but the backend presents the proof, so Zaru learns nothing per client; a rogue certificate is caught by the developer in the log rather than prevented. **Against a malicious Zaru operator or insider** (an adversary in `architecture.md`'s threat model, beside the split-view server): whoever holds the issuer key can impersonate any backend that does not use the developer pin, and before M4 even detection depends on Zaru not forking the log the developer's monitor reads (F-28, F-29). Only the developer pin (A.4 step 4) closes this. Its new costs: an issuance service (and its `app_id` ownership check, new and unspecified work for E0.9) that Zaru must run; the H2-1 question of where an SLH-DSA-SHAKE-256s root lives; and Zaru holding a list of registered apps (whether that fits "Zaru attributes nothing to a tenant" is an owner question, see §D.1 Q3).

### A.4 Recommended default (for the owner to accept or change)

**Route 6, with route 1 as an optional second lock.**

1. Each backend holds an SLH-DSA or ML-DSA signing key and a rotating D-007 KEM key. The issuer certifies `(app_id, backend signature key, validity)`; the certificate goes into the transparency log.
2. In the handshake the backend sends its certificate, its log inclusion proof, and its current KEM key signed by the certified key. The client verifies the chain to the root pinned in the SDK and checks the inclusion proof against a log head it already holds and has checked for consistency (E4.2) — the same heads it needs for sign-in, so no app-specific fetch happens. A certificate issued or renewed after that head is not in it, so the client may need a newer global head (the same for every app, so no app-specific fetch and no privacy loss), and the certificate lifetime must fit the root-staleness rules E0.9 sets ([ADR-0049], [ADR-0041]).
3. The server SDK monitors the log for any certificate naming its own `app_id` that it did not request, and alerts the developer ([ADR-0067] already asks E0.9 which log checks the server SDK runs).
4. **Optional, developer's choice:** the app also pins the developer's own SLH-DSA root, and the client requires *both* the Zaru-issued certificate and a signature from that root. Then a rogue Zaru issuer alone cannot impersonate the backend, and a stolen developer root alone cannot either. Without this pin, the default does not protect against a malicious Zaru operator holding the issuer key (§A.3).

Why this default: it is the only route that (a) needs nothing from the developer beyond running the server SDK, (b) tells Zaru nothing per client, (c) rests only on SLH-DSA/ML-DSA and SHAKE256, and (d) reuses machinery the plan already builds (the log E4.1, client checks E4.2, pinned SDK keys D-010). It matches the owner's simplicity rule: one default behind an interface, with a stronger option for those who want it. The stronger alternative, making the developer pin part of the default, is set out for the owner in §D.1 Q1 (option A2); this note still recommends A because A2 makes every developer a key custodian and turns a lost root into a forced app update.

### A.5 Question (1): can it be modular, and what must the SDK label?

Yes. The client SDK can take a `BackendTrust` policy with a small closed set of implementations, each carrying an identifier the way suites do ([A:48]). What the SDK must show the developer, per choice:

| Policy | Meets D-004 for the channel? | Rests on | Prevents or detects a rogue key | Label the SDK shows |
|---|---|---|---|---|
| `issuerCertified` (default) | Against outside attackers, yes, while the issuer root and the log hold. **Not** against a malicious Zaru operator or insider holding the issuer key: they can impersonate the backend | Zaru issuer root (SLH-DSA), log, witnesses from M4 | Prevents outsiders; a rogue issuer is detected only if Zaru does not fork the log, which is assured only from M4 (witnesses) | "Backend key certified by the Zaru issuer and logged" |
| `issuerCertified + developerPinned` | Yes; both must fall | As above plus the developer root in the build | Prevents a rogue issuer too | "Two independent keys must both be compromised" |
| `developerPinned` only | Yes, while the build is genuine | The developer root in the build | Prevents | "Key pinned in this app; rotation needs an app update if the root is lost" |
| `privateLogLookup` (route 2p) | Yes, while the log holds | Log; PIR (LWE) or full download | Detects | "Fetched privately from the log" |
| `outOfBand` | Yes, if the human check happens | A person | Prevents | "Verified by a person outside the network" |
| `trustOnFirstUse` | **No** | An unintercepted first contact | Neither at first contact | Should it exist at all? Owner question (§D.1 Q2). If kept: "Not protected against an attacker present at the first sign-in" |

Rules the SDK should enforce whatever the choice (proposed, not decided): the choice is fixed at build time, not by the server (else the attacker picks the weakest); a failed check stops the sign-in with no fallback (the same rule [ADR-0057] states for pairing: no path may skip the secret); the selected policy is part of the handshake transcript, so it cannot be downgraded in flight.

### A.6 Question (2): can an encrypted or zero-knowledge handshake replace a trusted starting key?

No. Reasoning (standard; no outside source needed, but see KEMTLS [S13] for how a KEM key authenticates once you have it):

- **Encryption alone.** To encrypt to the backend you need its public key. If the client takes that key from the network unchecked, the attacker swaps in their own, decrypts, re-encrypts to the real backend, and relays. Encryption gives confidentiality *towards whoever holds the key*; it says nothing about *who* that is.
- **What a zero-knowledge proof can prove.** That the prover knows a secret satisfying a public statement, without showing the secret. For the backend the useful statement is "I know the private key for public key `K`, and `K` is listed for `app_id` under log root `R`". The client accepts only if it already trusts `R`. So the proof needs a trust anchor; it moves trust, it does not create it.
- **Nothing here needs hiding.** The backend's key, its `app_id` and its log position are public. A plain inclusion proof plus a signature (or a KEM decapsulation) proves the same statement more cheaply. A STARK would add a 0.2–1 MB proof and prover cost ([A:53]) for no extra secrecy.
- **What the user's sign-in proof does.** It proves the *user* is a member, and once tied to the channel ([ADR-0048]) stops a relay of the proof. It authenticates the client to the backend. It cannot authenticate the backend to the client.
- **Password-style handshakes (PAKE).** A PAKE authenticates both sides from a shared low-entropy secret. Generic transformations from a KEM to a PAKE exist in the literature [S14], and the leading IETF draft for a hybrid post-quantum PAKE is an individual draft with no formal standing [S14]; none is standardised, and none is an approved primitive (D-005 to D-009). It also needs a secret shared in advance, which is route 5.

- **What large deployments did.** Signal's PQXDH and Apple's PQ3 protect confidentiality with a post-quantum KEM but still authenticate with elliptic-curve keys; PQXDH states that against an active quantum attacker "the parties receive no cryptographic guarantees as to who they are communicating with" [S5], and Apple argues classical authentication "can't be attacked retroactively" [S6]. That argument does not carry over here: D-004 assumes the attacker exists now, so authentication must already be post-quantum (SLH-DSA, ML-DSA or a KEM key, never ECDSA; HAG-15, HAG-68). KEMTLS shows a server can authenticate with a KEM key alone, but it "unavoidably" still relies on a certificate authority's signature over that key [S13] — the same trust-anchor point.

**What a handshake *can* add on top of a trust anchor:** binding the sign-in proof to the channel transcript (stops relay), key confirmation, downgrade protection (policy and suite in the transcript), and fresh ephemeral keys per session. All of these belong in E0.9.

---

## Part B — What protects the traffic

### B.1 What the attacker gets from a recording

The D-004 attacker "records all traffic" ([A:25]). Authentication only matters while the session runs: a later break cannot retroactively impersonate anyone. Confidentiality matters for as long as the data matters. So Part B is about confidentiality of what crosses the channel, after a future break of **both** ML-KEM-1024 and Classic McEliece.

### B.2 The hard limit

To make a recording useless after a break of both families, the session key must also depend on a secret the attacker never saw. Where could it come from for an app talking to its backend?

| Candidate second secret | Does the D-004 recorder have it? | Why |
|---|---|---|
| A secret derived in an earlier session | **Yes** | It was sent under the same KEM pair. A recorder who breaks the first session gets it, then the next, and so on. RFC 8784 makes the same point: its post-quantum preshared key must come from outside the exchange [S1] |
| A per-user value the backend already knows (pseudonym `P`, nullifier `N`) | **Yes** | They crossed the channel as public values of the sign-in proof ([A:104]) |
| A secret in the app binary | **Yes** | Every install has it; the attacker downloads the app |
| The user's account keys (`k_id`, `k_data`) | Not usable | The backend never has them, and must not (D-002) |
| A secret a person carries outside the network (printed, scanned at a desk, typed from a letter) | **No** | Not on the network at all |

So for a first contact, nothing in-band beats the KEM pair. The card's note ("a second secret needs something shared in advance, and a first sign-in has none") holds; this table is the research behind it. After first contact, a chained secret helps only against an attacker who missed at least one exchange — which is outside D-004's "records all traffic".

### B.3 Options for protecting the traffic

| # | Design | Rests on | Record now, decrypt later yields, after both families break | Cost |
|---|---|---|---|---|
| T0 | **KEM pair alone, one exchange per session** (today's implied design) | D-007 | All traffic of every recorded session | None extra |
| T1 | **T0 plus ephemeral keys and periodic re-keying (ratchet)** inside a session and per session, as Signal's post-quantum ratchet [S5] and iMessage PQ3 [S6] do | D-007 | Still all traffic, after a structural break. Against a break that costs effort *per key exchange*, the attacker must pay once per re-key. Against *key theft* (a stolen backend key, a breached server), past and future epochs stay closed (forward and post-compromise secrecy) | Small: more KEM operations; McEliece key generation is slow and keys are ~1 MB [A:51], so a ratchet that re-keys with ML-KEM alone between McEliece re-keys would be cheaper; but any step protected by ML-KEM alone breaks D-007's "both must break" for that step, which needs a change to D-007 (stop condition 3). It is not proposed here; whether to allow it is an owner question (§D.2 Q2) |
| T2 | **T1 plus a pre-shared secret from an earlier session** (TLS-style resumption [S4], WireGuard's preshared-key slot [S2] fed by an earlier exchange as Rosenpass does [S3]) | D-007 | Same as T1 against a recorder of every session (B.2) | Small |
| T3 | **T1 plus an out-of-band pre-shared secret** (route 5, per user or per device; RFC 8784's PPK model [S1]; WireGuard PSK [S2]; Noise's PSK mode, which mixes a 32-byte shared key into the handshake keys [S15]) | D-007 **and** the secret; both must fall | Nothing, unless the attacker also gets the secret | Real: someone must hand the secret over outside the network. Fits enterprise, kiosk, in-person onboarding; not general consumer sign-up |
| T4 | **Data minimisation:** user data the backend does not need to read never rides the channel; it is sealed on the device with symmetric keys from `k_data` and stored in the vault (D-009, [A:126]) or sent end-to-end to other users (E6.5) | D-009 for that data; D-007 for the rest | For vault data: ciphertext only. For what still crosses: as T1 | Developer discipline; SDK guidance and APIs that make the vault the easy path |
| T5 | **A third KEM family** | A change to D-007 | As T1, but three families must break | Needs a binding-decision change (stop condition 3) and a primitive the docs do not list; not recommended without consultants |

The precedents cited in T2 and T3 (WireGuard [S2], Rosenpass feeding WireGuard [S3], IKEv2 [S1], TLS 1.3 resumption [S4], Noise [S15]) run their base handshakes on X25519 or (EC)DH, elliptic-curve or finite-field key exchange that is banned here (HAG-15, HAG-68); only their preshared-key mechanism is borrowed.

### B.4 Ratcheting, specifically

- **What it buys:** if a backend's long-lived key or a session state leaks, the attacker reads only the epoch in which it leaked; the next re-key with fresh randomness heals (post-compromise security). Signal added a post-quantum ratchet for exactly this reason [S5]; PQ3 re-keys periodically with a post-quantum KEM [S6].
- **What it does not buy:** protection against a total break of both families on recorded traffic; every epoch's key exchange is on the wire.
- **Here specifically:** the strict-mode channel is client–server, not messaging. Sessions are short. A full double ratchet is likely more than needed; a fresh ephemeral exchange per session plus a time- or volume-based re-key inside long sessions gives the same healing. The consultants should say which (§D.2 Q4).

### B.5 Recommended default (for the owner to accept or change)

**T1 + T4 by default, T3 as an option, and the limit stated.**

1. Every session starts with a fresh ephemeral D-007 exchange, authenticated by the backend key from Part A, with the sign-in proof bound to the transcript ([ADR-0048]). Long sessions re-key on a timer or byte count.
2. The SDK makes the vault (symmetric, D-009) the default home for user data, and documents that the channel is for what the backend must read. Account keys never cross the channel.
3. An optional out-of-band secret hook (T3) for apps that can hand one over; with it, both must fall.
4. The docs say: "Strict-mode channel traffic that is not vault data is confidential while at least one of ML-KEM-1024 and Classic McEliece holds, unless the app uses an out-of-band secret." This is the card's option 1 wording, now with the research showing nothing in-band does better at first contact.

---

## Part C — Data-flow roadmap

### C.1 Every flow in `architecture.md`, as it stands

"Rests on" lists what must hold for the protection to work. "Recorded" is what a D-004 recorder gets after both KEM families break.

| Flow | What crosses, and to whom | Protected today by | Rests on | Recorded yields | Open items |
|---|---|---|---|---|---|
| **Enroll** [A:90] | Leaf `C` to the identity service, through OHTTP | OHTTP HPKE with the D-007 KEM; gateway key pinned in SDK and in log (D-010, E14.1) | D-007; SHAKE256 for `C`; gateway-key pin | `C` (already stored and in the tree, so little new); request timing | Authorisation of enrollment (OP-2); one account per device goal ([ADR-0050]) |
| **Sign-in, strict** [A:106] | Challenge from backend; proof (`R`, `P`, `N`, `app_id`, challenge) to backend | **The app's own TLS** (F-05). Channel design open ([ADR-0048], [ADR-0074], [ADR-0075]) | Today: TLS, which nothing may rely on (D-010) | Today: the proof's public values, i.e. `P` per session (the app knows `P` anyway); linkability via repeated challenges (F-09) | Part A (backend key), proof bound to channel, challenge rules (F-09, [ADR-0045]) |
| **Session after sign-in** [A:110] | App and user data, both ways | Today: the app's TLS. Proposed: Part B | D-007 (+ optional OOB secret) | Everything in it, unless T3 or T4 | §B.5 |
| **Merkle path fetch** [A:121] | PIR query to the PIR service, through OHTTP | OHTTP (D-007) and PIR (LWE) | D-007 to hide the query in transit; LWE against the operator (F-24) | If LWE also breaks: which leaf, so which user signed in | Separate fetches from sign-ins ([ADR-0041]); staleness rules ([ADR-0049]) |
| **Vault write** [A:125] | Padded ciphertext, address, rate-limit proof, through OHTTP | Records: symmetric keys from `k_data` (D-009). Transport: OHTTP | D-009 for content; D-007 for the request; STARK soundness for the quota proof | Ciphertext only; the per-epoch slot nullifier (unlinkable by design, E2.4) | OP-5 deletion and quotas |
| **Private read** [A:132] | PIR query, through OHTTP | PIR (LWE) and OHTTP (D-007) | LWE (F-24) and D-007 | If LWE breaks too: which record was read | [ADR-0052] cheap read limit |
| **Pairing** [A:140] | New device key via rendezvous mailbox; account keys back | D-007 **and** a 256-bit secret only in the QR code, both must fall ([ADR-0057]) | D-007 and the QR secret | Nothing without the QR secret | [ADR-0064] what the existing device must show |
| **Recovery** [A:150] | Nothing secret: the kit is paper; revocation tags are published | Offline kit; optional Argon2id passphrase | Physical custody of the kit; passphrase strength (F-19, [ADR-0058]) | Revocation tags (public anyway) | OP-1, OP-3 |
| **Log fetch, client** [A:158] | Signed heads, consistency and inclusion proofs | SLH-DSA heads (hash-only); consistency checks; two-endpoint cross-check until witnesses (M4) | SHAKE256, SLH-DSA; honest-majority of endpoints until M4 | Public data; nothing to decrypt | Witnesses (D-019); fetch timing ([ADR-0041]) |
| **Log fetch, backend** | Roots for verifying proofs; (new) its own certificate status | Not stated ([TM:553]); D-010 now covers it ([ADR-0055]) | Undecided: OHTTP or not ([ADR-0067]) | Public data; which backend fetches when (if not via OHTTP) | [ADR-0067] |
| **Backend key issuance** (new, if route 6) | Developer's request with `(app_id, key)`; issued certificate | To be specified | Issuer root key (H2-1), `app_id` ownership check (new, unspecified work for E0.9; related: [ADR-0061]) | Public data | New task under E0.9 / E5 |

### C.2 Proposed order of fixes

Ordered by "what blocks the most and costs the least first"; every step is spec work for E0.9 ★ and consultant review before code.

1. **Write the two answers into the E0.9 requirement list** (threat model §9): how the backend key reaches the client (Part A), and the traffic floor (Part B). Unblocks E8.1's API shape.
2. **Bind the sign-in proof to the channel** ([ADR-0048]): the channel transcript hash (including the backend key and the selected trust policy) goes into the proof's public input. Closes the proof relay (F-05) whatever Part A's answer is.
3. **Challenge rules** (F-09, [ADR-0045]): the backend cannot choose a challenge that links users. Needed before an impersonating backend is merely "detected", because a rogue backend picks challenges.
4. **Backend key route** (Part A default): issuer, certificate format, log entry type, server-SDK monitoring. Depends on H2-1 (where the SLH-DSA key lives) and on an `app_id` ownership check that no doc defines yet (new E0.9 work; related: [ADR-0061]).
5. **Channel protocol** (Part B default): ephemeral D-007 exchange per session, re-key policy, downgrade protection, optional OOB secret hook.
6. **Data-minimisation APIs** (T4): vault-first SDK guidance in E8.x docs and the regression app (D-025).
7. **Backend log checks and fetch privacy** ([ADR-0067]), since the backend now also checks its own certificate status.
8. **Witnesses** (M4, D-019): turn "detected by the developer" into "detected by independent parties" for rogue backend certificates and split views.

---

## D. Decision blocks for the owner

Nothing below is decided. Each card has the questions in plain words first, then the technical version of the same questions with references, for E0.9 and the consultants.

### D.1 HAG-64 / E0.6-35: how the app knows it is talking to the real backend

**Plain version**

Q1. Who vouches for a backend's key?
- **Zaru vouches (recommended in this note).** Zaru signs each backend's key with a quantum-safe signature and records it in its public log. Nothing extra for developers. Zaru never learns which user uses which app. Limit: someone who controls Zaru's signing key could pose as any backend; it would show up in the log, but until outside witnesses exist (milestone M4) Zaru could hide it.
- **Zaru and the developer both vouch, by default.** The app also carries the developer's own key, and both must check out. Nobody at Zaru can pose as a backend alone. Cost: every developer guards a key, and losing it means shipping an app update.
- **Only the developer vouches.** Zaru is out of the path. Same cost as above, with no Zaru safety net.
- **The app looks the key up in Zaru's log privately.** No signing service, but every app downloads or privately queries a growing list.

Q2. May developers pick a weaker option, such as "trust the first key you see"? Recommended: no; strict mode offers only options that resist your attacker.

Q3. Under the first two options Zaru keeps a public list of which apps have backends (not who uses them). Does that fit your earlier answer that Zaru attributes nothing to a developer (HAG-23)?

Q4. Can a special encrypted or zero-knowledge handshake replace all this? The research says no: any handshake needs one key the app already trusts. Do you accept that finding?

**Technical version**

**Q1. Default route.**
- **A (recommended).** Route 6 as default: Zaru-issued SLH-DSA/ML-DSA certificate for the backend key, logged, presented by the backend with an inclusion proof; developer-pinned key as an optional second lock (both must fall). *Pro:* no per-client leak to Zaru; no developer key custody needed; post-quantum only; reuses the log. *Con:* new issuance service and a new, unspecified `app_id` ownership check; depends on H2-1. **Against a malicious Zaru operator or insider** (an adversary in `architecture.md`): whoever holds the issuer key can impersonate any backend that does not add the developer pin, and before M4 (witnesses) even detection depends on Zaru not forking the log the developer's monitor reads (split view, F-28, F-29). *Why still recommended:* it is the only option that asks nothing of developers; the pin stays available to any developer who wants protection against Zaru itself.
- **A2.** Route 6 **and** the developer pin, both required by default (`issuerCertified + developerPinned`). *Pro:* nobody at Zaru can impersonate a backend alone, before or after M4; a stolen developer root alone cannot either. *Con:* every developer holds an SLH-DSA root key; losing it forces an app update; on Web the pin comes from the code server ([ADR-0044]); plus all of A's costs.
- **B.** Route 1 only: the developer pins their own root. *Pro:* Zaru not in the path. *Con:* every developer is a key custodian; losing the root forces an app update; web gets the pin from the code server.
- **C.** Route 2p: private lookup in Zaru's log. *Pro:* no issuer. *Con:* every client downloads or PIR-queries a growing table; split view until M4; PIR adds LWE.
- **D.** The card's original recommendation: a requirement on E0.9 with no full rating until designed. *Pro:* defers to consultants. *Con:* gives E0.9 no direction; the research above is the direction.

**Q2. Modularity: which policies may the SDK offer in strict mode?**
- **A (recommended).** Offer only policies that meet D-004: `issuerCertified`, `issuerCertified + developerPinned`, `developerPinned`, `outOfBand`. No `trustOnFirstUse`. *Pro:* strict mode means one thing. *Con:* less freedom for developers. Note: `issuerCertified` alone meets D-004 against outsiders but not against a malicious Zaru holding the issuer key (§A.5 table).
- **B.** Offer all, including `trustOnFirstUse`, labelled. *Pro:* developer choice. *Con:* "strict mode" no longer guarantees D-004; labels get ignored.

**Q3. Does a list of registered apps fit HAG-23 ("The architecture stands")?** Route 6 (and A2) lets Zaru know which apps have backends, but not which client uses which app or any read, write or sign-in. Because the log is public, everyone, not only Zaru, can read that list. Recommended reading: it fits, because HAG-23 is about attributing reads, writes and sign-ins; but this is the owner's call, not an agent's (D-028).

**Q4. Zero-knowledge handshake.** Recommended: record that a handshake (zero-knowledge or not) cannot replace a trust anchor (§A.6), and that E0.9 uses inclusion proofs and signatures for the backend, keeping STARKs for the user's proof.

### D.2 HAG-65 / E0.6-36: keeping app traffic unreadable

**Plain version**

Q1. What protects data between the app and its backend?
- **Recommended in this note:** a fresh quantum-safe key for every session, renewed during long sessions; users' private data goes to the encrypted vault, not over this channel; an optional secret handed over in person for apps that can do that; and the docs state the limit: traffic that is not vault data stays private only while at least one of the two key-exchange families stays unbroken.
- **Require the in-person secret for every app.** Strongest, but most consumer apps cannot hand one over, so they could not use Zaru.
- **Add a third key-exchange family.** Changes a binding decision and uses an algorithm not on the approved list.
- **Accept the key exchange as enough and say nothing more.**

Q2. May the session-renewal steps use one key-exchange family (faster) instead of both? Using one is weaker than your rule that both must break (D-007).

**Technical version**

**Q1. Default.**
- **A (recommended).** T1 + T4 by default, T3 optional, and the limit stated in the docs (§B.5). *Pro:* the best available without a person in the loop; user data the backend need not read is never exposed to a KEM break. *Con:* channel traffic that is not vault data still rests on D-007 alone for apps without T3.
- **B.** Require T3 (an out-of-band secret) before strict mode is offered. *Pro:* both must fall for all traffic. *Con:* most consumer apps cannot hand a secret over in person; effectively blocks strict mode for them, and strict is now the only mode (HAG-68).
- **C.** Add a third KEM family (T5). *Pro:* three must break. *Con:* changes D-007; not in the approved list; still KEM-only.
- **D.** Accept and close: D-007 is the protection for traffic. *Pro:* simplest. *Con:* no data minimisation, no stated limit.

**Q2. One-family re-keys (owner, stop condition 3).** May intra-session re-keys use ML-KEM alone between full two-family exchanges? *Recommended: no, always both.* Any step protected by one family alone breaks D-007's "both must break" for that step, so allowing it needs a `decisions.md` change. *Pro of allowing:* cheaper re-keys, since McEliece keys are large and its key generation is slow (UNVERIFIED, see §E). *Con:* weaker than D-007 for every such step.

**Q3. The product rating.** With A, `product.md`'s "Full (D-004)" for strict mode would carry the caveat in §B.5 (4). Wording of the caveat goes to the owner with the other `product.md` edits.

**Q4. For the consultants (not the owner).** (i) Whether a per-session ephemeral exchange is enough, or a continuous ratchet is warranted. (ii) The certificate and log-entry format for route 6.


---

## E. Sources

Read first-hand on 2026-12-09 unless marked **UNVERIFIED**. Quotes and dates are in the verification notes below each entry.

- **[S1]** RFC 8784, *Mixing Preshared Keys in IKEv2 for Post-quantum Security*, June 2020. https://www.rfc-editor.org/rfc/rfc8784.txt — "an extension of IKEv2 to allow it to be resistant to a quantum computer by using preshared keys"; the secret is stirred into the key derivation and "provides quantum resistance to the IPsec SAs".
- **[S2]** WireGuard protocol page (undated). https://www.wireguard.com/protocol/ — "an optional pre-shared key that is mixed into the public key cryptography" for "post-quantum resistance".
- **[S3]** Rosenpass, https://rosenpass.eu/ and README https://raw.githubusercontent.com/rosenpass/rosenpass/main/readme.md (read 2026-12-09) — uses "Classic McEliece and Kyber"; supplies WireGuard's key "through the PSK feature"; "refreshes the symmetric key every two minutes".
- **[S4]** RFC 8446, TLS 1.3, August 2018. https://www.rfc-editor.org/rfc/rfc8446.txt — §2.2: PSKs used alone come "at the cost of losing forward secrecy for the application data"; §4.2.9 `psk_ke` vs `psk_dhe_ke`.
- **[S5]** Signal, *SPQR* blog, 2 Oct 2025, https://signal.org/blog/spqr/ — a post-quantum ratchet (ML-KEM) mixed with the Double Ratchet, "the Triple Ratchet", for forward and post-compromise secrecy "in a quantum safe manner". PQXDH spec rev. 3, last updated 2024-01-23, https://signal.org/docs/specifications/pqxdh/ — §4.1 "Authentication in PQXDH is not quantum-secure".
- **[S6]** Apple, *iMessage with PQ3*, 21 Feb 2024. https://security.apple.com/blog/imessage-pq3/ — post-quantum initial key establishment plus "a periodic post-quantum rekeying mechanism that has the ability to self-heal from key compromise"; messages signed with P-256 ECDSA; classical authentication kept because it "can't be attacked retroactively".
- **[S7]** RFC 9162, Certificate Transparency 2.0, December 2021. https://www.rfc-editor.org/rfc/rfc9162.html — "A log is a single, append-only Merkle Tree"; split-view detection by "gossip" is "an active area of research and not defined here" (§11.3).
- **[S8]** IETF KEYTRANS, draft-ietf-keytrans-architecture-13, 3 Dec 2026. https://datatracker.ietf.org/doc/draft-ietf-keytrans-architecture/ — users "detect whether they are being impersonated"; "To detect forks, users require a trusted third party, anonymous communication with the transparency log, or peer-to-peer communication" (§3.4). Draft, not a standard.
- **[S9]** RFC 4251, SSH architecture, January 2006, §4.1. https://www.rfc-editor.org/rfc/rfc4251.html — a local database of host keys; an unchecked first connection "becomes vulnerable to active man-in-the-middle attacks".
- **[S10]** Melara et al., *CONIKS*, USENIX Security 2015. https://files.usenix.org/s3fs-public/cdn/sec15-paper-melara.pdf — private indices via a "discrete-log based VRF" whose pseudorandomness "reduces to the Decisional Diffie-Hellman assumption"; EC-Schnorr signatures. Banned primitives here.
- **[S11]** Meta engineering, *Deploying key transparency at WhatsApp*, 13 Apr 2023. https://engineering.fb.com/2023/04/13/security/whatsapp-key-transparency/ — "an append-only AKD of public keys mapped to user accounts".
- **[S12]** RFC 9881 (ML-DSA in X.509), October 2025, https://www.rfc-editor.org/rfc/rfc9881.html; RFC 9909 (SLH-DSA in X.509), December 2025, https://www.rfc-editor.org/rfc/rfc9909.html; draft-ietf-plants-merkle-tree-certs-09, 2 Dec 2026, https://datatracker.ietf.org/doc/draft-ietf-plants-merkle-tree-certs/ — "a new form of X.509 certificates which integrate public logging" (draft).
- **[S13]** Schwabe, Stebila, Wiggers, *Post-Quantum TLS Without Handshake Signatures* (KEMTLS), ACM CCS 2020, https://eprint.iacr.org/2020/534 — KEMs "instead of signatures for server authentication"; "We unavoidably still rely on signatures by certificate authorities to authenticate long-term KEM keys."
- **[S14]** Beguinet, Chevalier, Pointcheval, Ricosset, Rossi, *GeT a CAKE: Generic Transformations from Key Encapsulation Mechanisms to Password Authenticated Key Exchanges*, ACNS 2023, https://eprint.iacr.org/2023/470 (abstract read; full text not opened, so the internal construction names are **UNVERIFIED**). draft-vos-cfrg-pqpake-04, 17 Nov 2026, https://datatracker.ietf.org/doc/draft-vos-cfrg-pqpake/ — individual draft, "no formal standing".
- **[S15]** Noise Protocol Framework rev. 34, 2018-07-11, §9. https://noiseprotocol.org/noise.html — PSK mode for "a 32-byte shared secret key", mixed "into both the encryption keys and the h value". The spec makes no post-quantum claim for PSKs; it is cited for the mechanism only.
- **[S16]** Apple, *iMessage Contact Key Verification*, 27 Oct 2023. https://security.apple.com/blog/imessage-contact-key-verification/ — a "log-backed map data structure described in CONIKS"; users "compare short codes". Its account key is ECDSA (banned here); cited for the model only.
- **[S17]** Signal, X3DH rev. 1 (2016-11-04), https://signal.org/docs/specifications/x3dh/ — "If authentication is not performed, the parties receive no cryptographic guarantee as to who they are communicating with"; Sesame rev. 2 (2017-04-14), https://signal.org/docs/specifications/sesame/ — "relies on users to authenticate identity public keys".

Not checked first-hand (**UNVERIFIED**): the claim in §B.3 (T1) that Classic McEliece key generation is slow enough to rule it out of frequent re-keys; it is common knowledge in the field but no measurement was read for this note, and E1.1 benchmarks should settle it.

[ADR-0041]: ../adr/0041-strict-mode-wording-stands.md
[ADR-0042]: ../adr/0042-architecture-stands-on-tenants-and-metering.md
[ADR-0043]: ../adr/0043-client-code-delivery-non-goal.md
[ADR-0044]: ../adr/0044-web-lower-assurance-stated.md
[ADR-0045]: ../adr/0045-nullifier-linking-owner-answer.md
[ADR-0046]: ../adr/0046-rsa-and-elliptic-curves-banned-outright.md
[ADR-0048]: ../adr/0048-sdks-provide-the-strict-mode-channel.md
[ADR-0049]: ../adr/0049-root-publication-open-problem-for-e0-9.md
[ADR-0050]: ../adr/0050-one-account-per-device-goal-for-e0-9.md
[ADR-0052]: ../adr/0052-cheap-anonymous-limit-on-private-reads.md
[ADR-0055]: ../adr/0055-d-010-covers-every-security-relevant-link.md
[ADR-0057]: ../adr/0057-pairing-key-exchange-plus-qr-secret.md
[ADR-0058]: ../adr/0058-kit-passphrase-question-for-e0-9.md
[ADR-0059]: ../adr/0059-security-levels-count-against-d-004-attacker.md
[ADR-0061]: ../adr/0061-app-id-binding-requirement-on-e0-9.md
[ADR-0064]: ../adr/0064-deceptive-pairing-qr-in-scope.md
[ADR-0067]: ../adr/0067-backend-split-view-requirement-on-e0-9.md
[ADR-0074]: ../adr/0074-strict-mode-backend-key-research-first.md
[ADR-0075]: ../adr/0075-strict-mode-traffic-research-first.md
[ADR-0076]: ../adr/0076-no-elliptic-curve-signatures-anywhere.md
