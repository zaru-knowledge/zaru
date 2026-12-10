# D-007 swap to HQC (HAG-18): crypto red team 1

- **Target:** PR #16, branch `d007-hqc-2`, tip `2ffe02d`. File:line references are to that tip.
- **Brief (D-048 red-team part, item 2):** attack the design as recorded: the SHAKE256 combiner over ML-KEM-1024 and HQC-5 (is it a sound KEM combiner, are both ciphertexts and public keys bound, is any secret reachable if one KEM is broken), HQC-5 sizes and parameter claims, the gate that keeps HQC code out until FIPS 207 is final, downgrade to one KEM, algorithm-id handling (D-044), and every place a doc still assumes McEliece sizes or properties.
- **Method:** skill `.claude/skills/crypto-redteam/` (SKILL.md, `references/checklist.md`, `references/findings.md`). Worked from the PR's diff to the docs, `docs/decisions.md`, `docs/architecture.md`, `docs/threat-model.md`, the plan, the ADRs and `docs/research/mceliece-h4-2.md`. The change record `docs/reviews/d007-hqc/0-change.md` and the implementer's notes were not read, before or after the attack list.
- **Owner answer checked** against the hive card HAG-18 (humanQA, read from the hive tasks.json by script). D-007's quote "ML-KEM + HQC", the option detail "different math family; wait for its standard (expected 2027)" and the earlier free-text answer match the card word for word.
- **Tools:** git; curl; a local PDF text extractor run in a scratch folder outside the repo. No code exists to test: the PR changes docs only.

## Sources opened

| Tag | Source | What was read |
|---|---|---|
| [HQC-5.1] | HQC team, *HQC specifications*, version 5.1 (2026-11-09), `pqc-hqc.org/doc/hqc_specifications_v5.1.pdf`, SHA-256 `45be0bc16b6a44836a5f6d9f7bafbaf39e368d0bceac6aa1fea64d1320471b2f` | §3.7 HQC-KEM (Keygen, Encaps, Decaps), §4.1 Table 8, §4.2 Table 9, the version history |
| [HQC-SITE] | `pqc-hqc.org` home page and `resources.html`, read 2026-12-10 | size table; spec link |
| [GHP18] | Giacon, Heuer, Poettering, *KEM Combiners*, PKC 2018, ePrint 2018/024 (abstract page; "a minor revision of an IACR publication in PKC 2018") | abstract only. The PDF returned HTTP 403 |
| [CDM24] | Cremers, Dax, Medinger, ePrint 2023/1933 (abstract page; "2025-11-13: last of 16 revisions") | abstract only. The PDF returned HTTP 403 |
| [SP800-227] | NIST SP 800-227 (final, September 2025) | **Not checked.** The PDF downloaded, but its text could not be extracted with the tools available. The CSRC landing page holds no body text |

What the sources say, quoted:

- [HQC-5.1] §4.2 Table 9: "HQC-5 NIST-5 7 237 32 14 421 32" (columns: |ek|, |dk|, |c|, |K| in bytes). Table 8: HQC-5 "NIST-5", n = 57 637, "DFR < 2^-256". §4.2: "|seed| = 32 B, |salt| = 16 B, |K| = 32 B".
- [HQC-5.1] §3.7 Encaps step 3: "(K, θ) ← G(H(ek_KEM) ‖ m ‖ salt)". Decaps step 12 (rejection key): "K̄ ← J(H(ek_PKE) ‖ σ ‖ c_KEM)". The shared key of a valid ciphertext does not take the ciphertext as input. It binds the ciphertext only through the re-encryption check (Decaps steps 10 and 13).
- [HQC-5.1] version history: version 5.1 (2026-10-12 and 2026-11-09): "We have also updated our parameters increasing ω by 1 for HQC-1, HQC-3 and HQC-5, and ω_r by 1 for HQC-1 and HQC-5", and "We have updated HQC-PKE and HQC-KEM to use the compressed dk_KEM". Version 5.0 (2025-08-22): "We have updated the Fujisaki-Okamoto used to construct HQC-KEM from HQC-PKE by fixing the rejection of the scheme [39] ... and adding (ek_KEM, salt) within K and θ derivation". Version 4.0: "as a countermeasure to the timing attack from [24]".
- [GHP18] abstract: the combiners "yield a new KEM that is (CCA) secure as long as at least one of the ingredient KEMs is."

## Model of the change

- **Parties.** Device, backend, gateway (OHTTP), pairing peer. Each runs the D-007 exchange: an ML-KEM-1024 encapsulation key and an HQC-5 encapsulation key go out, and the two ciphertexts come back.
- **Key.** `K = SHAKE256(ss_M, ss_H, ct_M, ct_H)`. D-007 names only the inputs ("over both shared secrets and ciphertexts"). It gives no order, encoding, label or output length, and does not say whether the hybrid id or the public keys are absorbed.
- **Ids.** One hybrid algorithm id (D-007, D-044). Classic McEliece keeps a registered id and is not built.
- **Gate.** The ML-KEM half and the combiner proceed now (E1.2, `docs/implementation-plan.md:97`). The HQC half waits for a final FIPS 207 and a library choice. "Nothing ships with only one key exchange" (`docs/decisions.md:15`).
- **Consumers.** E14.1 OHTTP, which carries all client traffic (`docs/implementation-plan.md:262`); E14.2 dev and beta gateway (`:263`); E3.3 pairing (`:127`); D-041 channel renewals. All depend on E1.2.

## Attack list (checklist answers)

| Item | Answer |
|---|---|
| 1.1 Banned math | Does not apply. No number theory enters. |
| 1.2 Off-list primitive | Applies. HQC enters the approved list only through D-007's new text, which awaits the owner (RT-1). The skill still lists HQC as off-list (RT-8). |
| 1.3 Parameter set and floor | Applies. HQC-5 is labelled NIST-5 in [HQC-5.1] Table 8. The level against a quantum attacker (D-036) is not checked beyond that label (RT-5). Parameters changed in v5.1 without any size change (RT-3). |
| 1.4 Hand-rolled code | Does not apply. No code. ADR-0079 selects no HQC library (`docs/adr/0079-crypto-library-selection.md:46`). |
| 2.1–2.5 ML-KEM | Do not apply: unchanged by this PR. 2.3 binding is taken up under 4.1. |
| 3.1–3.4 McEliece | Do not apply: not built. Its registered id is covered under 11.4 (RT-2). |
| 4.1 Combiner inputs | Applies: RT-4. Both ciphertexts are inputs. Public keys are not. |
| 4.2 Unambiguous encoding | Applies, unspecified: RT-4. |
| 4.3 Transcript coverage | Applies, unspecified (E0.9): RT-4. |
| 4.4 Both families every time | Applies: RT-2 (paths before FIPS 207 is final), RT-7 (FIPS mode). |
| 11.1 Suite id inside the authenticated data | Applies, unspecified: RT-3, RT-4. |
| 11.2 Policy-list rollback | Does not apply to this change beyond what D-019 and D-037 already say. |
| 11.3 Negotiation to one family | Applies: RT-2. |
| 11.4 Registered but unbuilt ids | Applies: RT-2 (McEliece; any ML-KEM-only id). |
| 17.4 Test-vector provenance | Applies, for later: RT-3 (vectors must come from the final FIPS 207, not from v5.1 or a release candidate). |
| 17.5 Doc claims against source | Applies: RT-5 (sizes), RT-6 (leftover McEliece claims), RT-7. |
| Added: are any docs or the skill still on McEliece? | RT-6, RT-8. |
| Added: does the research note's gate match D-007's? | RT-6 (the note gates on the FIPS 207 draft, D-007 on the final standard). |

Sections 5 to 10 and 12 to 16 lie outside this brief. They are listed under "Not covered".

## Findings

### RT-1: D-007's new row binds text the owner has not approved

- Severity: unspecified (blocks the merge)
- Where: `docs/decisions.md:15`, and restated in `CLAUDE.md:19`, `docs/architecture.md:45`, `docs/adr/0031-crypto-baseline-and-agility.md:21`, `docs/threat-model.md:77`
- Guarantee at stake: D-007, D-041, D-044; stop condition 3; `CLAUDE.md:14` ("A row of `docs/decisions.md` binds once it is in the table")
- Attacker: none. This is a decision-authority gap. Once merged, agents must build to text the owner never approved.
- Attack: the row itself says "*Agent text: this row's wording awaits owner approval (HAG-18).*" On HAG-18 the owner chose only "ML-KEM + HQC". The row adds four choices beyond that: (i) the parameter set **HQC-5**; (ii) "as in FIPS 207", with a gate on the *final* standard; (iii) "under one hybrid algorithm id"; (iv) "Classic McEliece keeps a registered algorithm id". Choice (iv) was put to the owner once, as the option "Swap to HQC; keep McEliece registered but unbuilt". The answer was "I need more context about what the purpose is for and what the pros and cons are." That is not approval. A later wording question on the same card (from oscar-mxgmxfqp) has no answer.
- Result: a binding row whose security-relevant text has not been approved. A prior red team blocked the same pattern (`docs/reviews/consultants-replaced/1-redteam.md`, B1, "Row text not approved").
- Evidence: hive card HAG-18 humanQA; `docs/decisions.md:15`
- Closed by: the owner's written answer to the pending D-007 wording question, quoted in the row.
- Fix options: hold the merge until the owner answers, or keep the new text outside the table (as a proposed row) until then. Both keep every guarantee.

### RT-2: Nothing enforces "nothing ships with only one key exchange" before FIPS 207 is final

- Severity: unspecified (blocks the merge)
- Where: `docs/decisions.md:15`; `docs/implementation-plan.md:97` (E1.2: "The ML-KEM half and the combiner proceed now"), `:262` (E14.1 depends on E1.2), `:263` (E14.2: "for dev and beta ... Every client call goes through OHTTP, emulator included"), `:127` (E3.3)
- Guarantee at stake: D-007 ("both must break"), D-041 and HAG-65 Q2 ("Always both"), D-044, the CLAUDE.md non-negotiable "Stubs never reach production", D-045
- Attacker: a network attacker (threat-model §5) who records traffic now to decrypt later (N-3), or who strips a suite during negotiation. Or an operator or misconfiguration that enables an interim suite.
- Attack:
  1. Under the plan, E1.2, E14.1, E14.2 and E3.3 are built and run in dev and beta during 2026–2027. The HQC half cannot exist until FIPS 207 is final, expected in 2027.
  2. To run anything end to end, the team needs either an ML-KEM-only suite id or a combiner fed a placeholder HQC secret.
  3. No doc defines that interim configuration: whether an id is registered for it, whether production gateways and the signed policy list must refuse it, or whether a build flag keeps it out (as for stubs).
  4. If the interim id reaches a policy list, or a client accepts it, then negotiation (checklist 11.3) or a misconfigured release puts traffic behind ML-KEM alone. Recorded traffic then has no code-based backup.
- Result: D-007's two-family promise rests on an unstated process. The doc's "nothing ships" also leaves open whether dev and beta (E14.2) count as shipping.
- Evidence: argument only (dependency chain in the plan)
- Closed by: E0.9 and E1.5 (registry), with the owner deciding whether any interim id may exist. The text must state: no ML-KEM-only suite id is registered; a placeholder HQC component is a stub under the stub rule; production gateways, clients and the policy list refuse it; the McEliece id has no accepting code path (like ML-DSA-87).
- Fix options: write those rules into D-044 / E1.5 and E1.2's deliverable. No guarantee is weakened.

### RT-3: The hybrid id must pin the exact HQC version; sizes alone cannot tell versions apart

- Severity: unspecified
- Where: `docs/decisions.md:15` ("HQC as in FIPS 207", "one hybrid algorithm id"); `docs/adr/0079-crypto-library-selection.md:46` (lists `hqc-kem` 0.1.0-rc.2, a release candidate described in the research note as "HQC-KEM as described in FIPS 207", although no FIPS 207 text, draft or final, is published)
- Guarantee at stake: D-044, D-036 floor, checklist 11.1 and 17.4
- Attacker: a malicious or outdated peer or library, or an interop path that accepts an older HQC revision.
- Attack: [HQC-5.1] raised ω and ω_r for HQC-5 in version 5.1 "to increase the scheme's security", and changed the dk format. Table 9's sizes are unchanged: ek 7,237 B, c 14,421 B, K 32 B. Version 5.0 changed the KEM transform and how K is derived. So keys and ciphertexts from different HQC revisions have the same length and cannot be told apart on the wire. An ek made under an older, lower-weight parameter set looks the same to an encapsulator. The secret weights cannot be checked from ek. A library that implements a pre-final revision (any of today's) interoperates silently or fails only by implicit rejection.
- Result: unless the id names the final FIPS 207 parameter set, a weaker or different HQC can sit behind "the" hybrid id.
- Evidence: [HQC-5.1] version history, Tables 8 and 9
- Closed by: E1.5 registry / E0.9. The hybrid id is defined only against final FIPS 207 (named by edition), its known-answer vectors come from that standard (checklist 17.4), and no id is ever assigned to a pre-final revision.
- Fix options: as above. No guarantee is weakened.

### RT-4: The combiner is underspecified. Its ciphertext inputs are load-bearing for HQC, and public keys and the id are not named

- Severity: unspecified (E0.9). The point was already open before this PR, but the swap changes what is load-bearing.
- Where: `docs/decisions.md:15`; `docs/implementation-plan.md:97`
- Guarantee at stake: D-007 (confidentiality while either KEM holds), D-041's stated limit (`docs/decisions.md:49`), checklist 4.1–4.3
- Attacker: a network attacker who has broken one component (D-004 grants this), using a decapsulation oracle in the protocol (a server that answers, or a pairing peer).
- Analysis:
  1. **One KEM broken, secret still out of reach (argument only).** With `K = SHAKE256(ss_M, ss_H, ct_M, ct_H)` modelled as a random oracle, an attacker who recovers `ss_M` still lacks `ss_H`, which is 32 bytes of HQC key ([HQC-5.1] Table 9) and pseudorandom if HQC-KEM is IND-CCA. [GHP18] (abstract) states that such combiners are CCA secure "as long as at least one of the ingredient KEMs is". Its theorem, construction and model were **not checked** (PDF unreachable).
  2. **Why the ciphertexts must stay in.** HQC's shared key is `G(H(ek) ‖ m ‖ salt)` and does not take `c` ([HQC-5.1] §3.7 Encaps step 3). The combiner's `ct_H` input therefore carries the ciphertext binding that, inside HQC, rests only on re-encryption. Dropping a ciphertext "X-Wing style" (checklist 4.1) is out: X-Wing's conditions are specific to ML-KEM and X25519. Zaru keeps both ciphertexts, which is right, and the spec must say why so nobody "optimises" one away.
  3. **Public keys.** Neither key goes into the combiner. Both components hash `H(ek)` into their own key derivation (FIPS 203 per checklist 2.3, not re-read here; [HQC-5.1] §3.7). That covers honestly made keys. Binding against a maliciously made key ([CDM24], [SCHMIEG24]) is not covered unless the transcript binds both keys (checklist 2.3, 4.3). This matters for pairing (E3.3), where the key arrives through a mailbox.
  4. **Encoding and label.** The inputs have fixed lengths per id (1,568 / 14,421 B ciphertexts and 32 B secrets, from [HQC-5.1] for HQC; ML-KEM lengths not re-read). Plain concatenation is unambiguous only if the order is fixed and the hybrid id (RT-3) and a domain-separation label are absorbed. D-007 says neither.
- Result: the security argument for D-007 and D-041's limit is not yet written, and SP 800-227's combiner guidance is **not checked** here.
- Closed by: E0.9 (combiner spec: label, order, encoding, id, whether public keys or a transcript hash go in) and E1.2 (proof or machine-checked model under D-048 item 3), then a red-team re-check.
- Fix options: specify the combiner in E0.9 using SHAKE256 with an encoding such as SP 800-185's (checklist 4.2). Approved primitives only.

### RT-5: HQC sizes and level are stated as D-007 facts but come from a pre-standard spec

- Severity: note (the sizes are checked and correct for v5.1; the level is unspecified until E0.9 sets the floor)
- Where: `docs/architecture.md:59`, `docs/adr/0031-crypto-baseline-and-agility.md:35`, `docs/adr/0036-pairing-a-second-device.md:13,17`, `docs/architecture.md:182`
- Check: 7,237 B and 14,421 B match [HQC-5.1] Table 9 and [HQC-SITE]. Both are cited as "(D-007 ...)", but D-007 pins "HQC as in FIPS 207", which is unpublished, and v5.1 changed parameters only weeks ago (RT-3). HQC-5's level 5 against a quantum attacker (D-036) is not checked beyond Table 8's "NIST-5" label; §6.3 was not read in full.
- Closed by: the docs citing [HQC-5.1] Table 9 and marking the sizes provisional until FIPS 207 is final; E0.9 for the level against the floor.
- Not checked: the QR capacity of 2,953 bytes (the research note marks it UNVERIFIED; ISO/IEC 18004 was not opened). ADR-0036's design does not depend on it, because the QR carries a commitment, not the key.

### RT-6: Docs still assume McEliece, and the research note gates differently from D-007

- Severity: note (should-fix before merge)
- Where:
  - `docs/threat-model.md:179` (R-3): "~1 MB keys" as a size signal before E14.3.
  - `docs/adr/0026-sign-in-latency.md:27`: accepts "~1 MB McEliece public keys" as the large size.
  - `docs/adr/0079-crypto-library-selection.md:3`: status still "KEM pins wait on H4-2". `:266`: wiping covers "every ML-KEM (and McEliece) shared secret", with no HQC.
  - `docs/implementation-plan.md:96` (E1.1): still lists "Classic McEliece (6960119 or 6688128 ...)" in the selection deliverable.
  - `docs/owner/H5-external-audits.md:43`: the draft scope for the outside audit names "ML-KEM-1024 + Classic McEliece". An audit run on this scope would cover the wrong KEM. `docs/owner/H6-counsel-brief.md:41` likewise.
  - `docs/adr/README.md:25` and the ADR-0007 title: still "ML-KEM-1024 + Classic McEliece" (ADR-0007 carries a dated note; the index does not).
  - `docs/research/mceliece-h4-2.md:15,17,153`: the recommendation gates the HQC half on the FIPS 207 **draft** and freezes parameters "at the FIPS 207 draft". D-007 gates on the **final** standard. D-007 outranks the note, but an implementer reading the note would start early.
- Closed by: a red-team re-check at the fix commit.

### RT-7: product.md's FIPS-mode sentence implies a one-family suite

- Severity: note (should-fix)
- Where: `docs/product.md:112`: "HQC is not FIPS-approved until FIPS 207 is final ... so a FIPS mode would need an approved-only suite as a separate policy-list entry."
- Problem: before FIPS 207 is final, the only approved-only suite is ML-KEM alone. That contradicts D-007's "nothing ships with only one key exchange", D-041 / HAG-65 Q2 "Always both", and D-045. Once FIPS 207 is final, both halves are approved and no separate suite is needed. Whether SP 800-227 lets an approved hybrid be built this way is **not checked**.
- Closed by: a re-check at the fix commit. The sentence should say that any FIPS-mode suite keeps both families.

### RT-8: The crypto red-team skill still treats HQC as off-list and McEliece as approved

- Severity: note (should-fix in a separate PR; SKILL.md hard rule 9 forbids editing it here)
- Where: `.claude/skills/crypto-redteam/SKILL.md:47-50` (approved list names McEliece; "for example HQC" is an off-list finding), `:115`; `references/checklist.md:19-21` (1.2: "HQC ... off the list"), `:25` (1.3 pins McEliece sets), `:66-83` (§3 McEliece, "~1 MB key"), `:363` (16.1); `references/formal-models.md:29`; `references/sources.md:36-38` (no HQC or FIPS 207 entry).
- Effect: once D-007 changes, every reviewer who follows the skill flags the approved design as off-list, and no checklist item covers HQC-specific risks. Those risks include constant-time decoding of the Reed-Muller and Reed-Solomon code, constant-weight sampling (the timing countermeasure in [HQC-5.1] v4.0), the seed-form dk (v5.1), and the rejection fix (v5.0).
- Closed by: a skill PR under the ★ gates (CLAUDE.md:48), merged before or with this one.

### RT-9: CLAUDE.md's primitive list reads as if later items are "not built"

- Severity: note
- Where: `CLAUDE.md:19`: "...ML-KEM-1024 + HQC-5 (...); Classic McEliece keeps a registered id and is not built, SLH-DSA-SHAKE-256s, AES-256-GCM-SIV, Argon2id."
- Problem: after the semicolon, the list continues inside the McEliece clause. Move the McEliece clause after the list, or put it in its own sentence.
- Closed by: a re-check at the fix commit.

### RT-10: The stored form of the HQC decapsulation key must be fixed across platforms

- Severity: note (for E1.2)
- Where: none yet. [HQC-5.1] v5.1 makes dk a 32-byte seed ("compressed dk_KEM").
- Point: the same question as checklist 2.3 and 2.4 for ML-KEM. Store the seed form on every platform, and wipe the expanded form after use (checklist 10.1).
- Closed by: E1.2's design, re-checked by its red team.

## Verdict: BLOCKED

No break and no weakness. Open unspecified points block the merge:

- **Blockers:** RT-1 (D-007 text not approved by the owner), RT-2 (nothing enforces one-KEM refusal before FIPS 207), RT-3 (the hybrid id must pin final FIPS 207), RT-4 (combiner spec and argument; GHP18's theorem and SP 800-227 not checked).
- **Should-fix:** RT-5, RT-6, RT-7, RT-8, RT-9. **Note:** RT-10.

RT-3 and RT-4 can be closed by recording them as owned by E0.9 / E1.5 in the plan or as owner-queue items, if the owner accepts that route. RT-1 and RT-2 need the owner.

| ID | State | Closer |
|---|---|---|
| RT-1 | open | owner's answer to the D-007 wording question |
| RT-2 | open | E0.9 + E1.5 text, owner on interim ids |
| RT-3 | open | E1.5 / E0.9 |
| RT-4 | open | E0.9 spec + E1.2 proof or model, then a red-team re-check |
| RT-5 | open | doc fix re-check; E0.9 for the level |
| RT-6 | open | doc fix re-check |
| RT-7 | open | doc fix re-check |
| RT-8 | open | ★ skill PR |
| RT-9 | open | doc fix re-check |
| RT-10 | open | E1.2 red team |

## Not covered (outside this brief)

Checklist §5 (domain separation, except the combiner label under RT-4), §6 AEAD, §7 signatures, §8 randomness, §9 side channels, §10 zeroization, §12 zero knowledge, §13 linkability, §14 replay and split view, §15 key custody, §16 traffic (the use of HKDF in HPKE under OHTTP is not examined here). No formal model was built (D-048 item 3).
