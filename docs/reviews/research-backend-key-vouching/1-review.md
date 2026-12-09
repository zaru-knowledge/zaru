# Review 1: `docs/research/backend-key-vouching.md`

2026-12-09 · Independent review of commit `9be49c1` (branch `research-backend-key-vouching`, on `main` at `ee50556`) · For hive card HAG-64, question 1 · The reviewer decides nothing.

**Verdict: FAIL.** Two blockers, both on the owner's "not so controlling" axis: the note says Zaru cannot block an app where its own design lets Zaru do so. Both fixes are a few lines. The sources hold up: every quote sampled was found word for word.

Owner words used, read from `tasks.json` humanQA on HAG-64, HAG-15, HAG-67 and HAG-68 (not from a dispatch):
- HAG-64 Q1 answer (20:37:24Z): "investigate more on which would be the most secure and maintainable while also being private and not so controlling".
- Settled on HAG-64: "Accept" (a trusted starting key is always needed); "No" (no trust on first use); "Unlisted by default, listed on request"; and earlier, "is this something that can be similar to Zcash of a feature of optional transparency and optional privacy? so the developer can choose I suppose?".
- HAG-15: "Banned outright … We must assume that current day popular encryption methods are obsolete". HAG-68: "No elliptic-curve signatures in Zaru at all. We must be quantum secure." HAG-67: "if SLH-DSA is quantum resistant, then let's go with SLH-DSA as one signature"; "Only at or above the floor".

Line numbers below refer to `docs/research/backend-key-vouching.md` at `9be49c1`.

## Check 1: does it answer the owner's question in the owner's words?

Mostly yes. §0 (line 11) quotes the answer word for word. §1 turns the four words (secure, maintainable, private, not so controlling) into scored axes, and §2.2 scores every candidate on each one. The settled answers are listed correctly (line 19). The Zcash-style "developer chooses" answer is honoured: two modes, unlisted by default.

The weak spot is "not so controlling". On that axis the headline claims are wrong in both modes (blockers B1 and B2), and that is the axis the owner added to this question.

## Check 2: claims about published designs and standards

I opened every outside source myself on 2026-12-09 and searched each for the quoted words. Results:

| Claim | Source | Result |
|---|---|---|
| TUF: root keys "should be kept offline"; "less than a threshold … revoke"; "threshold … updated out-of-band"; THRESHOLD definition (lines 51, 149) | TUF spec, latest | **Found word for word.** |
| TUF root update needs a threshold of version N's keys and of N+1's (line 86 and 149, marked UNVERIFIED) | TUF spec §5.3 | **Found word for word:** "Version N+1 of the root metadata file MUST have been signed by: (1) a THRESHOLD of keys specified in the trusted root metadata file (version N), and (2) a THRESHOLD of keys specified in the new root metadata file". The UNVERIFIED mark can go. |
| RFC 9345: signing key "corresponds to the public key of the peer's X.509 end-entity certificate"; 7-day default maximum; "limit the exposure of keys" (lines 50, 84, 150) | RFC 9345 §3 and §1 | **Found**, in the sections cited. |
| Android APK v3: "change their signing key"; "cert in each node sign the next in the list"; "as trusted as the older key(s)" (lines 51, 151) | AOSP page | **Found.** The note's own caveat (that old devices accept the update is inferred) is fair. |
| Tor: identity keys "stored offline … certify medium-term signing keys"; "medium-term (3-12 months)" (lines 50, 83, 152) | dir-spec outline and key-certificate pages | **Found**: first quote on the outline page, second on `creating-key-certificates.html`. |
| C2SP: witnesses check consistency; "quorum of cosignatures"; "Witnesses SHOULD use ML-DSA-44"; ML-DSA-44 and Ed25519 the two algorithms (lines 116, 153) | tlog-witness.md, tlog-cosignature.md | **Found** (tlog-witness line 52 and 177–178; tlog-cosignature lines 13, 157–158). |
| Chrome CT: "at least two SCTs must be issued from distinct CT log operators" (lines 53, 154) | Chrome CT policy | **Found.** |
| SLH-DSA-SHAKE-256s: public key 64 bytes, signature 29,792 bytes (lines 82, 155) | FIPS 205 | Not reopened by me (PDF). The figures match FIPS 205 Table 2 as I know it; the note marks them UNVERIFIED, which is honest. |
| ADR-0043, 0061, 0066, 0067 | `docs/adr/` | **Match** what the note says of each. |

Nothing is presented as read first-hand that was not. Reasoning is labelled as reasoning (line 74). The five claims the recommendation rests on (TUF threshold and root rotation, RFC 9345 delegation and 7 days, Tor key tiers, C2SP witnesses, the Chrome two-operator rule) all hold.

## Check 3: elliptic-curve or RSA use against HAG-15 and HAG-68

No option uses elliptic-curve or RSA cryptography. Every signature is SLH-DSA-SHAKE-256s and every backend key is the D-007 KEM. The note flags that RFC 9345 certificates (line 150), Tor keys (line 152) and C2SP's Ed25519 (line 116) are classical and are cited for the model only.

One gap (nit N1): APK Signature Scheme v3 signs with RSA, DSA or ECDSA keys, and line 151 does not say so, unlike the other three precedents.

## Check 4: costs and security limits, and whether the default is the strongest reasonable one

The security limits are mostly stated honestly: no revocation for a stolen medium-term key (line 87), a stolen root forcing an app update (line 87), and witnesses being an accepted collusion risk (line 68). The costs are not all honest:

- **Key size is left out** (S1). The backend key is the D-007 hybrid, and D-007 says "McEliece public keys are ~1 MB". The note counts only the ~30 KB signatures (line 85). It never says that each fresh backend key (every few days) puts about 1 MB in the handshake for every client that has not cached it. Nor does it say that in listed mode each key, about 1 MB, goes into Zaru's log (line 95). The owner accepted "space is not an issue", so this does not change the choice, but a cost table should state it.
- **A hardware token for the root** (S2). Line 82 suggests keeping the root on "a hardware token". The note itself points out that no managed key store holds SLH-DSA-SHAKE-256s (H2-1, line 74). I know of no common developer hardware token that signs with it (I did not survey this; the note should check or drop the example). Without one, the developer is in practice left with an offline computer and a printed seed, which costs more effort than "medium-plus" suggests.
- **A backup root makes theft easier as well as loss safer** (S3). With "either root may sign", the attacker has two keys to aim at instead of one. Row C3 (line 65) and Q2 (line 142) present the backup as safety only. The owner asked for the most secure option. The stronger reasonable design sits between C3 and the three-key option: the primary root alone signs medium-term keys, and the backup may sign only a rotation statement. Q2 should at least say that the recommended two-key set is weaker against theft than one key.

Is the default the strongest reasonable one? The owner fixed unlisted as the default. Within unlisted, C3 is reasonable and is offered with one algorithm per job and SDK-labelled options. Q2's recommendation picks the simpler, less theft-resistant variant and says so only partly (S3).

## Check 5: anything presented as decided that only the owner can decide

- Line 116: "Witness co-signatures must also be SLH-DSA-SHAKE-256s … existing public witnesses cannot be used". This is an agent reading of HAG-67, which was about Zaru's own signatures, applied to independent third parties. It closes off every existing public witness (they use ML-DSA-44 or Ed25519; ML-DSA-44 is not banned by HAG-15 or HAG-68, only by the one-scheme answer). It changes H10's cost, so it is the owner's call. Should-fix S4: present it as an owner question, or as "follows from HAG-67 if it covers witnesses; confirm".
- Line 19 lists "signatures SLH-DSA-SHAKE-256s only (HAG-67)" as settled. The owner's answer was conditional ("if SLH-DSA is quantum resistant"). `plan-simplification.md` gates applying it on the decapsulation research, a gate §4 (line 115) says these designs meet. Fine as written in §4; nit N2: say "gated" on line 19 too.
- Line 100: "the app's name is public (the owner's own description of 'listed')". The owner did not describe "listed"; the card's question text did, and the owner picked an option. Should-fix S5: say "as the card described it".
- Lifetimes, the clock rule and the chain format are all left to E0.9; the cost estimates are labelled as estimates. Good.

## Check 6: are the owner questions clear to a non-specialist?

Q1 is clear enough, but it does not say that a Zaru refusal to log blocks the app within days (B2). Q2 is confusing: "should recovery work without an app update?" answered "No, keep two keys" reads as refusing recovery, and it hides the theft trade-off (S3). Rewrites are at the end.

## Blockers

**B1. Unlisted mode: "Zaru … cannot block anything" (line 15, line 90) is contradicted by §3.1 step 7 (line 88).** Step 7 has the client use the newest Zaru log head's signed time as a lower bound on its clock. A compromised Zaru that signs a head with a time far in the future makes every unlisted app's chain look expired on clients that accept that head. Before M4 nobody co-signs heads, so nothing else stops it. That is a blocking power over unlisted apps, the mode chosen to keep Zaru out.
*Smallest fix:* in step 7, state the limit: a Zaru-signed time can only *raise* the floor, so a compromised Zaru could make valid chains look expired (denial of service, not impersonation). Ask E0.9 to bound it, for example by accepting a head time only within a set margin of the device clock, or only from witnessed heads from M4. Then soften lines 15 and 90 to "cannot impersonate or observe; can block only through the clock floor, if E0.9 keeps it".

**B2. Listed mode: "Zaru can delay … cannot revoke" (row C7, line 70; line 100; Q1, line 138) understates Zaru's power.** Clients require an inclusion proof for each backend key, and backend keys live days (line 84). So a Zaru that refuses to log the next key blocks the app as soon as the last logged key expires, within about 7 days. In effect that is revocation. The note says clients "keep accepting the last logged key until it expires" (line 100) but scores it as "0 … delay".
*Smallest fix:* change the C7 control cell to "− Zaru can block the app within one backend-key lifetime by refusing to log; it cannot forge" and Q1's "can only refuse to log, which the developer sees" to "can block the app within days by refusing to log; the developer sees it and can switch to unlisted with an app update". The multi-log remedy on line 100 can stay as later work.

## Should-fix

| # | Where | Problem | Smallest fix |
|---|---|---|---|
| S1 | line 85, line 95, §5 table (lines 123–131) | Leaves out the ~1 MB McEliece public key in each new backend key (D-007): in the handshake every few days, and as a log entry in listed mode | Add one line: the chain carries a ~1 MB KEM key per renewal (cacheable by the client); the log can store a SHAKE256 hash of the key instead of the key |
| S2 | line 82 | "a hardware token" implies routine SLH-DSA hardware support, which the note itself doubts elsewhere (H2-1) | Drop the example, or add "if one supports SLH-DSA-SHAKE-256s; otherwise an offline machine and a printed seed" |
| S3 | row C3 line 65; §3.1 step 6 line 87; Q2 lines 141–143 | The backup root doubles the keys a thief can aim at; this is presented as safety only | Say so in C3 and Q2. Offer the middle design: only the primary signs medium-term keys, and the backup signs only rotation statements |
| S4 | line 116 | SLH-DSA-only witnesses presented as required; it extends HAG-67 to third parties and closes off every existing witness, which changes H10's cost | Present it as an owner question, or as "if HAG-67 covers witnesses; confirm" |
| S5 | line 100 | "the owner's own description of 'listed'" puts card text in the owner's mouth | Write "as the card described it" |
| S6 | row C7 line 70, "Thief of one developer key" | "+ prevented for backend keys" is wrong: a stolen backend key is already logged and valid, so the thief impersonates until it expires, as in C2 and C3 | Change it to "0 stolen backend key: expires in days, as C2; a stolen root's new keys must be logged, so they are detected" |

## Nits

- N1, line 151: say that APK v3 signing keys are RSA, DSA or ECDSA, cited for the lineage model only, as lines 150 and 152 do for their sources.
- N2, line 19: write "SLH-DSA-SHAKE-256s only (HAG-67, gated on decapsulation per `plan-simplification.md` §5)".
- N3, lines 86 and 149: drop the TUF UNVERIFIED marks; §5.3 says it word for word (quoted in check 2).

## Owner questions as I would put them on the card

**1. Listed apps: should Zaru only record the backend's key in its public log, or also sign it?**
- *Record only (recommended).* The developer's own key vouches. Zaru's log makes every key public, so a stolen developer key gets noticed. Zaru cannot pose as the app. It can still stop a listed app working within about a week by refusing to record its next key. The developer would see that, and could switch to unlisted with an app update.
- *Record and sign.* Zaru also approves each key. This is no real second lock: to decide whom to approve, Zaru would have to trust the developer's same key. It also gives Zaru the power to refuse or cancel any listed app at once.

**2. How many offline master keys should a developer keep?** These keys are built into the app and are used only a few times a year.
- *One.* Hardest to steal. If it is lost or stolen, users need an app update.
- *Two: a main key and a backup (recommended in the research).* If one is lost, the backup fixes it with no app update. But a thief who steals either one can pose as the backend until users update.
- *Three, any two needed to change keys.* Survives one loss or one theft with no app update. The cost is a third key to keep safe in a separate place.

**3. New, from this review: may the independent checkers of Zaru's log ("witnesses", due at launch) use a different quantum-safe signature (ML-DSA) from Zaru's?** You chose one signature type (SLH-DSA) for Zaru. Every witness operating today uses ML-DSA or an elliptic-curve signature. Requiring SLH-DSA means finding or funding witnesses willing to run it.
- *SLH-DSA only*: consistent with your one-signature answer; harder to find witnesses.
- *SLH-DSA or ML-DSA for witnesses*: existing witnesses can join; it adds a second quantum-safe type, used only by outside parties.
