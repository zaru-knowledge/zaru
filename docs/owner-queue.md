# Owner queue

Use this file for requests to the owner until the GitHub repo exists (H1). After that, use issues in `zaru-knowledge/zaru` labelled `owner-needed`, and move any open entries from here into issues.

Each entry needs:
- a number;
- the date;
- the stop condition (see `CLAUDE.md`);
- the question;
- what it blocks;
- options with pros and cons;
- a recommendation;
- once answered, the answer and its date.

## Open

Entries E0.6-1 to E0.6-18 come from the threat model (task E0.6). Each matches a finding, F-01 to F-18, in [threat-model.md](threat-model.md) section 9. References like `[A:46]` mean line 46 of `architecture.md`, and `[PR:93]` line 93 of `product.md`, at commit `edb7400`.

**Most urgent:** E0.6-4 and E0.6-5 change the SDK's API, which E8.1 freezes at M0. E0.6-1 decides which libraries E1.1 may pin.

### E0.6-1 — Is the ban on RSA and elliptic curves absolute?

- **Date:** 2026-12-08
- **Stop condition:** 10, conflict between docs. Finding F-01.
- **Question:** May RSA or elliptic-curve crypto be used anywhere as an extra layer that nothing depends on, or is it banned outright apart from TLS and the compat ES256 token?
- **Why it is open:** `architecture.md` bans them "as a sole protection" [A:46], and D-011 says hardware P-256 keys are "never the only protection". Both read as allowing an extra layer. `CLAUDE.md` says "no RSA, no finite-field or elliptic-curve DH/DSA" and lists TLS and the compat ES256 token as the only classical pieces allowed. D-007 refuses an X25519 hybrid.
- **Blocks:** E1.1 (which libraries may be pinned), E3.1 (whether a Secure Enclave or StrongBox P-256 key may be used at all, for example as a second wrap or for attestation).
- **Options:**
  - **A. Banned outright,** except TLS and the compat token. *Pros:* one rule, easy to lint; nothing classical can become load-bearing by accident; matches D-007. *Cons:* no hardware P-256 key even as a second layer; the wording at [A:46] would need fixing.
  - **B. Allowed as an extra layer** when a number-theory-free layer already gives the full guarantee alone. *Pros:* platform features stay usable. *Cons:* each use must be shown not to be load-bearing; more red-team surface; the wording in `CLAUDE.md` would need fixing.
- **Recommendation:** A. It is the stricter reading, it matches D-007, and a lint can check it.
- **Answer:** _open_

### E0.6-2 — What may Zaru learn about a strict-mode sign-in?

- **Date:** 2026-12-08
- **Stop condition:** 10, conflict between docs. Finding F-02.
- **Question:** D-012 says that in strict mode Zaru "isn't contacted and learns nothing". Is that the requirement, or may Zaru see an anonymous Merkle-path fetch and the backend's requests for log roots?
- **Why it is open:** [A:13] says Zaru "doesn't learn that a sign-in happened at all". [A:112] says the client makes a PIR fetch of a fresh Merkle path. [A:109] has the backend verify against a log-consistent root, which it must get from Zaru's log. A fetch at sign-in time tells Zaru that some sign-in is happening, and the backend's requests are not hidden by OHTTP.
- **Blocks:** E0.9 (the strict protocol), E5.3, E12.3 (how the server SDK gets roots), E13.4 (what counts as a break), E9.5 (how the guarantee is worded).
- **Options:**
  - **A. Keep the wording and make it true.** The spec separates path and root fetches from sign-ins, for example by fetching on a schedule. *Pros:* D-012 holds as written. *Cons:* the spec needs rules for how stale a root may be, which delays revocation; ties in with E0.6-10.
  - **B. Reword the guarantee** to what the design gives: Zaru learns nothing about who signed in or to which app, but may see that an anonymous client fetched a path. *Pros:* simple and honest. *Cons:* weakens D-012 and [A:13]; changes `decisions.md`.
- **Recommendation:** A. D-012 is binding and is the product promise; the spec should say exactly how it is met.
- **Answer:** _open_

### E0.6-3 — How do metering and tenant namespaces work without telling Zaru more?

- **Date:** 2026-12-08
- **Stop condition:** 10, conflict between docs. Finding F-03.
- **Question:** May the vault and PIR services see which tenant a write or read belongs to, and how are strict-mode sign-ins counted?
- **Why it is open:** `product.md` counts monthly active pseudonyms "from nullifier volume" [PR:93], but in strict mode Zaru never sees a nullifier [A:109]. `product.md` says "ciphertext namespaces are per tenant" [PR:87] and meters storage and private reads per developer [PR:94], [PR:95]. `architecture.md` says the vault learns only write volume per epoch [A:175], the PIR service only query load per shard [A:176], and that reads need no authorization [A:132]. `architecture.md` ranks above `product.md`.
- **Blocks:** E5.6, E6.1, E11.2 (whether shards are per tenant), E9.4, E0.9, and the analysis of OP-4 and OP-7.
- **Options:**
  - **A. The architecture stands.** Zaru attributes no read, write or sign-in to a tenant; the meters in `product.md` are redesigned to fit. *Pros:* the anonymity set stays global. *Cons:* billing has no design yet; `product.md` must change.
  - **B. The tenant is visible** on vault and PIR traffic, and that is added to "What each component learns" as an accepted leak. *Pros:* billing works as written. *Cons:* a user hides only among one tenant's users, which worsens OP-4 and OP-7; needs a new accepted limit beside D-003.
- **Recommendation:** A, with the meter design given to E0.9 under the rule that no meter may tell a component more than its row in the table.
- **Answer:** _open_

### E0.6-4 — Is an account shared between apps, and is the host app trusted with its keys?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-04.
- **Question:** Does each app install have its own account (`k_id`, `k_data`), or does one account serve several apps on a device? In either case, what may the host app's own code see of the keys?
- **Why it is open:** [A:81] derives a pseudonym per app from one `k_id` and says rotating it "changes every app's `sub`", which reads as one account across apps. But the SDK is one package inside each app, so the keys are unsealed inside that app's process, and no doc draws a line between the app's code and the Zaru core. If one account serves many apps, any one app could read `k_id` and compute the user's pseudonym in every other app, against [A:178].
- **Blocks:** E8.1 (the API freeze at M0), E0.9, E3.1, E3.2, E3.3 (what pairs with what), E7.1 (one kit, or one per app).
- **Options:**
  - **A. One account per app install.** Keys never leave that app's sandbox. *Pros:* the boundary is the operating system's app sandbox; no new component; a hostile app exposes only its own users in its own app. *Cons:* a kit and a pairing per app; the `app_id` in the pseudonym adds nothing.
  - **B. One account across apps, keys held by each app.** *Pros:* one kit. *Cons:* every app a user installs is trusted with the whole account; a hostile app breaks [A:178].
  - **C. One account across apps, keys held by a separate Zaru component** (an authenticator app or system service) that gives apps proofs and data only. *Pros:* one kit; apps never hold the keys. *Cons:* a new component and new UX; no longer "add one package"; hard on the web.
- **Recommendation:** A for the MVP. It needs no new mechanism and no trust in app developers. Decide before E8.1 freezes the API.
- **Answer:** _open_

### E0.6-5 — Who protects the strict-mode session against the D-004 attacker?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-05.
- **Question:** In strict mode, is the channel between the app and its own backend inside Zaru's guarantee?
- **Why it is open:** After verifying the proof, "the backend runs its own session from there" [A:110]. That channel is the app's own TLS, which the D-004 attacker can forge (D-010). The proof's public values [A:104] tie it to no channel and no key, so a man-in-the-middle could pass the challenge to the user, take the proof and present it first. [A:27] says the network attacker must not get sessions. `product.md` rates strict mode "Full (D-004)" [PR:21].
- **Blocks:** E8.1 (the shape of `proveFor`), E5.3, E12.3, E0.9, E10.1.
- **Options:**
  - **A. Out of scope.** Zaru proves who the user is; the developer secures the channel. *Pros:* no API change. *Cons:* strict mode is not safe against D-004 end to end unless each developer builds a post-quantum channel; the product claim must be qualified and a non-goal added.
  - **B. In scope.** The spec ties the proof to a key exchange with the backend, and the SDKs provide the channel. *Pros:* the claim holds. *Cons:* a larger API and server SDK; the backend's key must be distributed; more ★ work.
  - **C. Tie only.** The proof commits to a key the client chose; the developer builds the channel on it. *Pros:* smaller than B. *Cons:* still leaves developers to get the channel right.
- **Recommendation:** B. D-010 and [A:27] promise sessions safe from this attacker, and strict mode is sold as the full guarantee. Decide before E8.1 freezes the API.
- **Answer:** _open_

### E0.6-6 — Are app stores, package registries and operating systems inside the threat model?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-06.
- **Question:** Does Zaru claim anything about the integrity of client code as delivered by app stores, package registries and operating systems?
- **Why it is open:** [A:46] says two classical pieces remain, TLS and ES256, and neither is load-bearing. But apps reach users through app stores and SDKs reach developers through package registries, both resting on classical signatures and TLS, and they decide what code runs. The log carries release hashes (D-019) and E10.5 lets anyone verify SDK binaries, but no doc says who must. It is not among the non-goals [A:19].
- **Blocks:** E10.5, E9.3 (`zaru log verify`), E9.5 (developer threat model), E12.11.
- **Options:**
  - **A. Declare it a non-goal** and say so beside the other three. *Pros:* honest; no work. *Cons:* property 2, "no number-theory dependence", then carries a caveat.
  - **B. A, plus a required check:** the developer's build verifies SDK artifacts against the release log. *Pros:* closes the path from Zaru to the developer. *Cons:* does not cover delivery from the app store to the user; tooling work.
- **Recommendation:** B.
- **Answer:** _open_

### E0.6-7 — What does "lower assurance" mean on the web?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-07.
- **Question:** Which guarantees does Zaru not claim for web clients, before and after signed bundles?
- **Why it is open:** D-016 and [A:200] label the web lower assurance because its code is served by a server, with signed bundles at M4 (E12.11). Until then the code arrives over TLS, which D-010 says never to trust, so the D-004 attacker or a malicious server can serve code that reads the keys. Web is an MVP platform. The docs do not say which guarantees are withdrawn. Separately, [A:84] names WebAuthn PRF as the web sealing key and no doc says how that path meets D-011.
- **Blocks:** E3.1 (web sealing), E9.5, E8.10 (labels and the mode guide), E12.11, the red team's scope for web.
- **Options:**
  - **A. State it.** On the web, until E12.11, D-002 holds only if the code server and TLS are honest; say so in the SDK label and docs. *Pros:* honest; no schedule change. *Cons:* web users of an MVP app get a weaker promise.
  - **B. Bring signed bundles (E12.11) forward to M3.** *Pros:* narrows the gap at the MVP. *Cons:* schedule; it must still be shown that signed bundles remove the reliance on TLS.
  - **C. Take the web out of the MVP.** *Pros:* no weak platform. *Cons:* changes D-016.
- **Recommendation:** A, and ask E3.1 to record in its ADR what WebAuthn PRF rests on.
- **Answer:** _open_

### E0.6-8 — Must the proof tie `k_id` to the enrolled leaf?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-08.
- **Question:** Should the sign-in proof statement require that `k_id` and `s_d` belong to the same account?
- **Why it is open:** The statement at [A:97] to [A:102] has five relations. The leaf uses `s_d` and `r`; the pseudonym uses `k_id`; none ties them. [A:83] says `s_d` is derived from the account keys, "exact derivation per OP-1", but the derivation is not in the statement, and E2.2 lists the same relations. As written, a thief holding a victim's `k_id` and their own valid leaf could sign in as the victim, and one device could show an app unlimited pseudonyms, which defeats a ban per pseudonym.
- **Blocks:** E2.2 ★, E0.9, E13.3.
- **Options:**
  - **A. Make it a stated requirement on E0.9:** the statement must include the tie, and `architecture.md` is corrected when OP-1 is resolved. *Pros:* cannot be missed. *Cons:* a larger circuit, which bears on OP-6.
  - **B. Leave it to E0.9 unstated.** *Pros:* nothing to do now. *Cons:* the gap is in both the architecture and the plan, so it may be copied into the circuit.
- **Recommendation:** A.
- **Answer:** _open_

### E0.6-9 — How must a challenge be formed so nullifiers cannot link sign-ins?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-09.
- **Question:** What rule on challenges, or change to the nullifier, stops a verifier from making two sign-ins by one device produce the same nullifier?
- **Why it is open:** `N = SHAKE256("nf" ‖ s_d ‖ challenge)` [A:102]. The backend chooses the challenge in strict mode [A:107] and Zaru in compat mode [A:115]. The same device and challenge give the same `N`. An issuer that repeats a challenge, or two backends that agree on one, can link sessions, and can link one user's pseudonyms across apps, since `N` does not include `app_id`. That exceeds D-003(1) and breaks [A:178]. No doc states a rule.
- **Blocks:** E0.9, E2.2, E5.2, E5.3, E8.5.
- **Options:**
  - **A. Fix a construction now,** for example adding `app_id` and a value from the client to the nullifier. *Pros:* early certainty for E2.2. *Cons:* a protocol decision taken without the consultants; replay protection must still hold.
  - **B. Rely on honest verifiers.** *Pros:* no change. *Cons:* contradicts the threat model, which assumes a malicious operator.
  - **C. Name it as an open problem for E0.9,** so the consultants choose the construction. *Pros:* proper review. *Cons:* E0.9 grows.
- **Recommendation:** C.
- **Answer:** _open_

### E0.6-10 — Should the number of published roots be limited?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-10.
- **Question:** Should the spec limit how often membership roots are published and say which root a client must use?
- **Why it is open:** A proof reveals its root `R` [A:104]. Clients refuse a root that is not in the log [A:163], but a server can log many roots and give different ones to different anonymous path fetches [A:121]. Every one passes the consistency check. The `R` in a proof then narrows the member to those given that root and links the sign-in to a fetch. Even an honest server that publishes a root per enrollment lets two backends compare `R` values.
- **Blocks:** E0.9, E4.1, E4.2, E5.1, E5.3, E13.4.
- **Options:**
  - **A. Fix a rule now,** for example roots on a fixed public schedule, with clients and witnesses rejecting any other. *Pros:* early certainty. *Cons:* delays new enrollments and revocations to the next slot; a protocol decision taken without the consultants.
  - **B. Rely on outside monitors of the log.** *Pros:* no protocol change. *Cons:* no monitor is defined, and there are no witnesses before M4.
  - **C. Name it as an open problem for E0.9.** *Pros:* proper review. *Cons:* E0.9 grows.
- **Recommendation:** C.
- **Answer:** _open_

### E0.6-11 — What limits the creation of new accounts?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-11.
- **Question:** What stops one attacker from enrolling an unlimited number of first devices?
- **Why it is open:** Any device can insert a leaf through OHTTP [A:92]. OP-2 covers enrollment for an existing account only [A:187]. Rate-limit nullifiers bound what one member does, not how many members exist, so many leaves mean many quotas. [A:30] says the spammer must not get unbounded writes or sign-ins. E15.6 offers edge DoS protection only.
- **Blocks:** E0.9, E5.1 ★, E15.6, E5.6.
- **Options:**
  - **A. Name it as an open problem for E0.9.** *Pros:* the consultants weigh the privacy cost of each design. *Cons:* E0.9 grows.
  - **B. Let the app vouch:** a new account needs a token from an app's backend. *Pros:* the cost falls on the party that already knows the user (D-003(2)). *Cons:* Zaru may learn which app a leaf came from unless the token hides it; needs a design.
  - **C. Accept it** as a residual risk, with edge limits only. *Pros:* no work. *Cons:* contradicts [A:30].
- **Recommendation:** A.
- **Answer:** _open_

### E0.6-12 — Who enforces a ban per pseudonym, and on what?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-12.
- **Question:** D-003(3) allows a ban per pseudonym. Who applies it, and does it reach vault abuse?
- **Why it is open:** `architecture.md` describes no ban. A strict backend knows `P` and can refuse it; the compat issuer sees `P`. A vault write carries a proof that names no pseudonym [A:129], so there is nothing there to ban.
- **Blocks:** E0.9, E5.2, E6.1, E15.6, E9.4.
- **Options:**
  - **A. Bans belong to the app only.** Zaru never bans; vault abuse is bounded by quota alone. *Pros:* Zaru stays blind; nothing new to build. *Cons:* no remedy for vault abuse beyond the quota.
  - **B. Zaru may also refuse compat tokens for a pseudonym.** *Pros:* helps apps with no backend logic. *Cons:* Zaru keeps a list of pseudonyms, which is more than D-003(1) says it sees.
  - **C. Design an anonymous ban for vault abuse** in E0.9. *Pros:* a real remedy. *Cons:* a hard design problem; E0.9 grows.
- **Recommendation:** A.
- **Answer:** _open_

### E0.6-13 — Are private reads rate-limited?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-13.
- **Question:** May anyone send unlimited PIR reads?
- **Why it is open:** Reads need no authorization [A:132]. PIR is compute-heavy [PR:95]. The spammer row names only writes and sign-ins [A:30]. E15.6 names anonymous rate limits at the gateway and edge DoS protection without saying whether reads are covered.
- **Blocks:** E11.2, E15.6, E6.3, E8.6, E0.9.
- **Options:**
  - **A. Reads stay open,** with edge DoS protection only. *Pros:* matches [A:132]; simplest. *Cons:* a cost and availability attack stays possible.
  - **B. Reads carry the same anonymous rate-limit proof as writes.** *Pros:* bounded per member. *Cons:* a STARK proof on every read (OP-6, D-026); contradicts [A:132]; only as good as the answer to E0.6-11.
  - **C. Ask E0.9 for a cheaper anonymous limit on reads,** as part of OP-5. *Pros:* proper review. *Cons:* E0.9 grows.
- **Recommendation:** C.
- **Answer:** _open_

### E0.6-14 — Does D-010 cover links inside and around the cloud?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-14.
- **Question:** Does "never trust TLS" apply to a service's calls to the KMS, calls between services and to storage, and an app backend's fetch of log roots?
- **Why it is open:** D-010 says every request is encrypted and authenticated at the app layer. `architecture.md` describes that for client traffic only [A:27]. D-020 puts signing keys in each cloud's KMS. If a signing request to the KMS rests on TLS, the D-004 attacker on that path could obtain a signature on a forged log head.
- **Blocks:** E0.3, E0.4, E15.2 (the KMS ADR), E4.1, E5.3, E12.3, E0.9.
- **Options:**
  - **A. D-010 covers every link that carries something security-relevant.** The E15.2 ADR must show each KMS call is authenticated without relying on TLS, or that KMS cannot hold the key. *Pros:* consistent with D-004. *Cons:* may rule out a provider's KMS; more infrastructure work.
  - **B. D-010 covers client traffic only.** Links inside the cloud fall under the malicious-operator model, and the KMS path is a residual risk. *Pros:* simpler. *Cons:* a network attacker, not only the operator, could then get a forged head signed.
- **Recommendation:** A for the KMS path, because those signatures are the root of trust. Log data checks itself by signature, so a backend's fetch needs verification only.
- **Answer:** _open_

### E0.6-15 — Does Zaru promise anything about integrity, rollback or availability?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-15.
- **Question:** Against a malicious server or relay, is a user promised that records are not withheld, rolled back or lost?
- **Why it is open:** D-002 and the five properties cover secrecy and anonymity. A server can withhold the newest write, serve an older one, refuse an enrollment or drop requests; a relay can drop or delay them. The ordering clock is inside the ciphertext [A:136], so a client cannot tell a withheld write from one never made. This is neither a guarantee nor a non-goal [A:19]. E10.1 lists authentication, secrecy and unlinkability only.
- **Blocks:** E0.9, E6.4 (sync), E10.1 (which properties to prove), E9.5.
- **Options:**
  - **A. Declare it a non-goal.** Content cannot be forged, but it can be withheld. *Pros:* honest; no work. *Cons:* silent rollback stays possible in sync.
  - **B. Detect rollback:** E0.9 adds a client-side check so devices notice a missing write. *Pros:* users learn of tampering. *Cons:* design work and client state.
- **Recommendation:** A for the MVP wording, and ask E0.9 whether B is cheap enough to add.
- **Answer:** _open_

### E0.6-16 — Is it acceptable that pairing sends the account keys through the KEM?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification (a security trade-off). Finding F-16.
- **Question:** D-009 says a user's own data is encrypted "with symmetric keys only, never through a KEM". Does that allow `k_data` itself to cross the hybrid KEM channel during pairing?
- **Why it is open:** In pairing the existing device "sends `k_id` and `k_data` over the hybrid channel" [A:145]. The D-004 attacker records all traffic [A:25]. For any account that has paired a device, whoever recorded that exchange and later breaks both KEM families gets `k_data` and every record under it. Lattice and code cryptanalysis is a listed residual risk [A:196].
- **Blocks:** E3.3 ★, E0.9, E1.6.
- **Options:**
  - **A. Accept it.** Record that pairing rests on the hybrid KEM and that D-009 covers records, not the transfer of their root key. *Pros:* no change. *Cons:* weaker than D-009 reads.
  - **B. Add a secret that never crosses the network,** for example one carried in the QR code, to the pairing channel key. *Pros:* a recorder of network traffic gains nothing from a KEM break alone. *Cons:* the QR code becomes secret; design and review work.
- **Recommendation:** B, for the consultants to confirm in E0.9.
- **Answer:** _open_

### E0.6-17 — Should E0.9 take these twelve smaller threats as named items?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-17.
- **Question:** Each item below is a threat the docs do not answer and that no open problem's notes name. Should all twelve be added to E0.9's scope, each to end as an ADR or a named residual risk?
- **The items:**
  1. **Path-table shards (OP-4).** The Merkle-path tables are served by the sharded PIR service (E11.2), so a shard may narrow the set for a sign-in as it does for a vault read.
  2. **Shard sequences (OP-4).** Sync walks the same address sequence each time [A:136]; the sequence of shards read may mark a user across sessions.
  3. **Revocation witness (OP-1).** How a client gets proof that it is not revoked without revealing its own tag.
  4. **Linking at recovery (OP-1).** Recovery publishes several revocation tags and then enrolls [A:153], [A:154]; done together, they may link the devices to each other and to the new leaf.
  5. **Publishing a revocation tag (OP-1).** Who may publish one, and what stops junk tags.
  6. **Revoking from a surviving device.** Only the kit path is described [A:29], [A:152].
  7. **Unstated parameters.** The output lengths of `P`, `N`, revocation tags and addresses (D-005 gives 512 bits for long-lived commitments and Merkle trees only); which of the two McEliece parameter sets in D-007 is used, and who chooses.
  8. **A deceptive pairing QR code.** The commitment and the authentication string stop a man-in-the-middle [A:143], [A:145], not a QR code that a user is tricked into scanning.
  9. **Gateway key lifetime.** Recorded OHTTP traffic plus a later theft of the gateway key [A:173] exposes past requests.
  10. **Replacing the log key.** How clients learn a new pinned SLH-DSA log key after a rotation or a compromise (D-010, H13).
  11. **The two endpoints.** Who runs the "two separate endpoints" clients cross-check before M4 [A:165].
  12. **PIR rests on lattices alone** [A:43]. The hybrid named as the mitigation at [A:196] does not cover it, and recorded queries could be opened later.
- **Blocks:** E0.9, and through it E2.3, E3.3, E4.2, E5.1, E7.2, E11.1, E14.1.
- **Options:**
  - **A. Add all twelve to E0.9 as a checklist.** *Pros:* none is lost; the consultants see them together. *Cons:* E0.9 grows.
  - **B. The owner answers each now.** *Pros:* early certainty. *Cons:* most need a specialist's judgement.
  - **C. Leave them for E0.9 and the red team to find again.** *Pros:* nothing to do. *Cons:* some will be found late or not at all.
- **Recommendation:** A.
- **Answer:** _open_

### E0.6-18 — Who accepts an ADR, and where does the threat model rank?

- **Date:** 2026-12-08
- **Stop condition:** 1, clarification. Finding F-18.
- **Question:** (1) Who moves an ADR from proposed to accepted, and how is a replaced ADR marked? (2) Where does `docs/threat-model.md` sit in the reading order in `CLAUDE.md`?
- **Why it is open:** `CLAUDE.md` counts "accepted ADRs" among the docs that settle a question, but no doc says who accepts one. Its reading order has six entries and no threat model.
- **Blocks:** every task that produces an ADR (E0.9, E1.1, E2.1, E11.1, E15.2); ADR-0029, which stays Proposed until this is answered.
- **Options for (1):**
  - **A. By kind.** An ADR recording an owner answer is accepted when written. An ADR of implementation mechanics is accepted when its PR merges under the merge policy. A ★ ADR also needs consultant review. A replaced ADR is marked "Superseded by NNNN". *Pros:* matches the merge policy already in `CLAUDE.md`; no extra owner work. *Cons:* three paths to remember.
  - **B. The owner accepts every ADR.** *Pros:* one rule. *Cons:* the owner reviews mechanics too.
- **Options for (2):**
  - **A. Add it after `architecture.md`,** as a derived document that never outranks it. *Pros:* agents read it before working a task. *Cons:* a change to `CLAUDE.md`, a protected path.
  - **B. Leave it out;** it is reference only. *Pros:* no change. *Cons:* agents may not read it.
- **Recommendation:** 1A and 2A.
- **Answer:** _open_

## Answered

_None._
