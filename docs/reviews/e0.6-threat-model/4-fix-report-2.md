# E0.6 threat model: Fix report 2

_Written by agent `worker-zaru-e06-fix2` for the orchestrator, on branch `e0.6-threat-model`, on top of `5e45d19`. It answers the [re-review](3-re-review-FAIL-narrow.md) (findings R1 to R14) and records every owner answer given on the hive ASK board up to 2026-12-09T14:41:03Z (the last answer read before this report was written). It also holds the edits the owner's answers call for in protected docs, which are not made on this branch. ADRs cite this file for those edits._

_Updated by agent `worker-zaru-e06-fix3` (fix 3) after the red team and the third review at `1c166fb`: the pending-edit list below now carries the owner answers given up to 2026-12-09T15:16:26Z and the corrections the reviews asked for. Every clause that is the agents' wording rather than the owner's or a card's is marked "agent text". What fix 3 changed, finding by finding, is in [7-fix-report-3.md](7-fix-report-3.md)._

## What changed, by finding

- **R1.** Both answers to E0.6-9 are recorded word for word, in order, each under the question as the card asked it: [owner-queue.md](../../owner-queue.md) (E0.6-9) and [ADR-0045](../../adr/0045-nullifier-linking-owner-answer.md). ADR-0045 puts its reading under "How it is applied (agent reading, not owner words)". Part (1) of E0.6-30 is marked settled and its options withdrawn; part (2), whether Zcash is a standing rule, stays open. ADR-0034 and the threat model's answers table no longer say the tasks wait on E0.6-30.
- **R2.** ADR-0042 and ADR-0044, and the queue entries E0.6-3 and E0.6-7, now quote the option as the card showed it. The two "did not mention" statements are gone. The owner then answered E0.6-31 with "The recommended set" ([ADR-0068](../../adr/0068-metering-rule-web-sealing-and-web-claim.md)), which settles the meter rule and the web claim after signed bundles and confirms the two points the cards had already settled; the entry's answer note records R2. The same card-text quote is added to ADR-0039, 0040, 0041 and 0043 and their queue entries, so every record quotes what the owner saw.
- **R3, R4.** The owner answered E0.6-32 at 14:30:28Z: "Keep the split". It is recorded as an answered entry and in [ADR-0054](../../adr/0054-status-of-restating-adrs.md). No status changed: the split was already in place. ADR-0039 and the [log README](../../adr/README.md) now cite that answer instead of an agent reading. README line 10 says which words are the owner's, which are the orchestrator's relay ("or decision") and which are entry text ("Superseded by NNNN").
- **R5.** The three reports are copied here: [1](1-review-FAIL.md), [2](2-fix-report.md), [3](3-re-review-FAIL-narrow.md). Each copy is byte for byte the same as the message body, apart from one absolute local path per file, replaced by `[local path removed]`; the header of each copy says so. The six citations of "the E0.6 fix report" now link to [2-fix-report.md](2-fix-report.md), and to this file where the edits changed.
- **R6.** The three entry clauses are labelled as entry text in ADR-0039, ADR-0040, the log README, ADR-0029 and template.md.
- **R7.** `main` is merged in (`chore: merge main into e0.6-threat-model`). In owner-queue.md both sides are kept: the E0.6 entries, then entries H1-1 to H6-1. No other conflict.
- **R8.** Threat model AS-9: replay protection is cited for `N` only ([A:109], [A:116]); the write-slot nullifier is described as a quota proof ([A:129]).
- **R9.** Threat model S-18, T-5 and the OP-1 row mark re-enrollment of the remaining devices as an inference.
- **R10.** The LWE sentence (owner-queue E0.6-24, threat model F-24) and the "organizational" defence (S-17, the paragraph on the relay and witnesses, F-28) are marked as inferences.
- **R11.** The E0.6-30 question no longer puts "handle it like Zcash" in quote marks as if the owner wrote it. (The phrase still appears once, inside the quoted card question of E0.6-9's second ask, where the card wrote it.)
- **R12.** ADR-0042 is retitled "The architecture stands on tenants and metering". It says why compatibility mode is narrower: D-003(1) and `architecture.md` (Identity service) already let the issuer see the app. Reading this as the scope of the card's "Zaru attributes nothing to a tenant" is labelled an agent reading.
- **R13.** New open entry E0.6-33: which task makes a developer's build run the required check.
- **R14.** Every answered card is now recorded, thirty entries in all. Newly recorded: E0.6-1, -4, -5, -10, -11 (three answers), -12, -13, -14, -15, -16 (two answers), -17, -19, -20, -21, -22, -23, -24, -25, -27, -28, -29, -31 and -32. E0.6-26 has an answer that asks for a review, so it stays open with the owner's words and a note that the review is under way. Still open without an answer: E0.6-30 (part 2) and E0.6-33.

## New ADRs

0046 (E0.6-1), 0047 (E0.6-4), 0048 (E0.6-5), 0049 (E0.6-10), 0050 (E0.6-11), 0051 (E0.6-12), 0052 (E0.6-13), 0053 (E0.6-17), 0054 (E0.6-32), 0055 (E0.6-14), 0056 (E0.6-15), 0057 (E0.6-16), 0058 (E0.6-19), 0059 (E0.6-20), 0060 (E0.6-21), 0061 (E0.6-22), 0062 (E0.6-23), 0063 (E0.6-24), 0064 (E0.6-25), 0065 (E0.6-27), 0066 (E0.6-28), 0067 (E0.6-29), 0068 (E0.6-31). All are Accepted when written, by the rule in ADR-0039. Next number: 0069.

## Edits the answers call for in protected docs (not made)

Each needs the protected-path process. Edits to `decisions.md` also need the owner's approval (stop condition 3, H7). Line numbers are at `55fed50`.

### CLAUDE.md

1. **Read first** (E0.6-18). After item 3 (`docs/architecture.md`), insert a new item 4 and renumber the rest to 5, 6 and 7: `4. docs/threat-model.md: attackers, assets, trust boundaries and findings. Derived from the docs above.`
2. **How to raise a request, "After the answer"** (E0.6-18, E0.6-32). Agent text: the card for E0.6-18 mentions only the reading order in `CLAUDE.md`, so adding this rule to `CLAUDE.md` goes beyond the card and needs the owner's approval (third review N5). Proposed, append: "An ADR recording an owner answer is accepted when written; an ADR of implementation mechanics when its pull request merges; a ★ ADR also needs consultant review. ADRs that restate `decisions.md` are accepted; ADRs that restate `architecture.md` stay proposed until their pull request merges and the consultants have reviewed them."
3. **Non-negotiables, first bullet** (E0.6-1, PLAN-1). Replace "The only allowed classical pieces are TLS (hygiene only) and the labelled compat-mode ES256 token." with "The only allowed classical piece is TLS (hygiene only). No elliptic-curve signature anywhere, including in tokens (ADR-0076). This holds even for an extra layer that nothing depends on: no hardware P-256 key (Secure Enclave, StrongBox), even as a second layer." Agent text; the owner's words are in ADR-0046 and ADR-0076.
4. **Read first or How to raise a request** (red team B1). Agent text: "Where a recorded owner answer (an Accepted ADR) and an older binding doc differ, neither simply wins: stop and ask the owner (stop condition 10) until the older doc is edited." `CLAUDE.md` stop condition 10 already covers a conflict between docs; this line only says that an owner-answer ADR counts as one side of such a conflict.

### decisions.md (for the owner to approve)

1. **D-011** (E0.6-1). Replace the bold first sentence "**Hardware keys (Secure Enclave, StrongBox P-256) are never the only protection.**" with "**Hardware P-256 keys (Secure Enclave, StrongBox) are not used, even as an extra layer.**" The rest of the row stays.
2. **D-029** (E0.6-18, E0.6-32). The proposal in [fix report 1](2-fix-report.md), corrected: drop "or decision", which is the orchestrator's wording; add "ADRs that restate `decisions.md` are accepted; ADRs that restate `architecture.md` stay proposed until their pull request merges and the consultants have reviewed them" (the card's "Keep the split"); keep "Superseded by NNNN" as the format of a replaced ADR. "Superseded by NNNN" is entry text from E0.6-18, not card text (third review S3); it is offered as agent text for the owner to accept or drop.
3. **D-030** (E0.6-3). The proposal in fix report 1, corrected to the card: "**Zaru attributes nothing to a tenant.** Billing meters are redesigned in E0.9." Fix 2 had added "beyond what D-003(1) already allows in compatibility mode"; that clause was agent text (third review S3), and after PLAN-1 compatibility mode as D-012 defines it has no basis, so it is dropped. If the owner keeps a compatibility mode in some form (D-012 below), the clause returns as a question, not as text.
4. **D-031** (E0.6-6): as in fix report 1.
5. **D-032** (E0.6-7): as in fix report 1, plus "E3.1 records what WebAuthn PRF rests on."
6. **D-033** (E0.6-4), new: "**One account per app, on each device.** Each app's account keys never leave that app's sandbox; each app has its own recovery kit and pairing."
7. **D-034** (E0.6-5), new: "**Strict mode protects the session with the app's backend.** The proof is tied to a key exchange with the backend, and the SDKs provide the channel."
8. **D-035** (E0.6-12), new: "**Bans belong to the app only.** Zaru never bans; vault abuse is bounded by quota alone." Part (c) of E0.6-26 (whether `architecture.md` gains the ban that D-003(3) names) is still open.
9. **D-009** (E0.6-16). The chosen option says D-009 is read as "never through a key exchange alone" and that the exact wording is brought to the owner. Proposed (agent text, for the owner to word): replace "never through a KEM" with "never through a key exchange alone; in pairing, a 256-bit secret travels only in the QR code and is mixed in with SHAKE256 (ADR-0057)". The second clause follows the option's words ("travels only in the QR code"); fix 2's "never crosses the network" was agent wording (third review S3). Whether any other flow may use a key exchange plus another secret is not settled (E0.6-36).
10. **D-036** (E0.6-20), new: "**Every stated security level counts against the D-004 attacker, quantum attacks included.** E0.9 sets one minimum and checks each parameter against it."
11. **D-037** (E0.6-15), new: "**Non-goal for the MVP: records withheld, rolled back or lost by a malicious server or relay.** E0.9 checks whether rollback detection is cheap enough to add." Both sentences follow the chosen option. Fix 2's "Content cannot be forged" was agent text and is dropped (third review S3). Whether the non-goal covers the secrecy effects of withholding is open (E0.6-37); the wording waits for that answer.
12. **D-038** (E0.6-27), new: "**The CI pipeline, third-party dependencies and the release-signing key are inside the threat model.**"
13. **D-039** (E0.6-28), new: "**Accepted risk after M4: a split view signed by Zaru together with colluding witnesses.**"
14. **D-010** (E0.6-14). No wording change: the owner chose "Every security-relevant link", which D-010 already says.
15. **D-003** (PLAN-1). Limit (1) exists only for compatibility mode ("In OIDC compatibility mode the token issuer sees..."). With no ES256 token, compatibility mode as D-012 defines it cannot exist (agent reading, ADR-0076). Proposed: the owner decides whether limit (1) is removed or kept for a possible later compatibility path.
16. **D-008** (PLAN-1). "ML-DSA-87 only where size forces it, such as tokens." No wording change is needed for the ban itself; the owner may want "tokens" reviewed once D-012 is settled. Listed so the review is not missed.
17. **D-012** (PLAN-1). "Two integration modes" with "a standard ES256 compact JWT plus a detached ML-DSA-87 signature" cannot stand. The owner's answer named no option, so the owner chooses the new text: one mode (strict) for now, with or without room for a later compatibility path that uses no elliptic curve. Agent text; not a proposal of either.
18. **D-013** (E0.6-26 (a)). "Append-only" must change for deletion levels the developer chooses (ADR-0071). The exact text comes to the owner after E0.9's design, as the card said.
19. **D-005** (E0.6-26 (b)). The 512-bit wording comes to the owner with E0.9's table of lengths (ADR-0072).
20. No entry is proposed for E0.6-2, -8, -10, -11, -13, -17, -19, -21, -22, -23, -24, -25, -29 or -31, which place requirements or questions on single tasks, or for E0.6-9: E0.6-30 (2) was answered "A design reference, not a rule" (ADR-0069), so no entry follows. None for E0.6-33 (a plan edit) or E0.6-34 to E0.6-36 (research first).

### architecture.md

1. **:46** (E0.6-1, PLAN-1). Replace "RSA, finite-field and elliptic-curve DH/DSA as a sole protection" with "RSA, finite-field and elliptic-curve DH/DSA, even as an extra layer", and "Two classical pieces remain ... and the ES256 signature on compatibility-mode tokens (labelled classical, D-012)" with "One classical piece remains, and it is not load-bearing: TLS (hygiene only, D-010)". Agent text.
2. **:81** (E0.6-4). Replace the Rotation cell "Never. Rotating it changes every app's `sub`" with "Never. Each app on a device has its own account and its own `k_id` (ADR-0047)". The owner did not word this; the exact text needs the owner's approval.
3. **:110** (E0.6-5). Replace "4. The backend runs its own session from there." with "4. The backend runs its session over a channel the SDKs provide, to which the proof is tied (construction per E0.9)."
4. **:19 and :12** (E0.6-6): as in fix report 1. Property 2 (:12) still needs the owner's wording for its caveat.
5. **:200** (E0.6-7, E0.6-31): as in fix report 1, plus "E3.1 records what WebAuthn PRF rests on. The statement stays until E12.11 shows that signed bundles remove the reliance on the code server and TLS."
6. **:97 to :102** (E0.6-8) and **:112** (E0.6-2): no edit now, as in fix report 1.
7. **:19** (E0.6-15). The Non-goals sentence also gains: "and, for the MVP, the integrity, rollback and availability of records against a malicious server or relay".
8. **:27** (E0.6-14). The Network attacker row's Defense cell gains: "D-010 covers every security-relevant link, including calls to the KMS, calls between services and a backend's root fetches".
9. **:145** (E0.6-16). Pairing: "sends `k_id` and `k_data` over the hybrid channel" becomes "sends `k_id` and `k_data` under a key derived from the hybrid channel and a secret carried only in the QR code (ADR-0057)".
10. **Residual risks** (E0.6-28). Add: "**Colluding witnesses.** After M4, a split view signed by Zaru together with its witnesses is an accepted risk; E4.3 says whether the two-endpoint cross-check stays on."
11. **Open protocol problems, OP-1 and OP-3 rows** (E0.6-21, E0.6-23). OP-3's notes gain lockout by a holder of the account keys; OP-1's notes gain joint re-enrollment of the remaining devices.
12. **Compatibility mode** (PLAN-1). Sign-in, compatibility flow (:113 to :119, "issues an ES256 compact JWT"), What each component learns (Identity service row), Guarantees (Accepted limits, limit 1; Non-goals, the compat-token non-goal) and Residual risks (Compatibility mode) all describe the ES256 token. They change once the owner words D-003 and D-012. Agent list.
13. **Keys on the device and Pairing, host app** (E0.6-34). No edit until the research the owner asked for returns. The sandbox phrase must not be added as protection against the host app.
14. **Sign-in, strict flow :110** (E0.6-35, E0.6-36). Item 3 above stands; how the backend's key reaches the client and what protects channel traffic wait on the research.

### product.md

1. **:87, :93, :94, :95** (E0.6-3): as in fix report 1, with "Meter to be redesigned" changed to "Meter to be redesigned in E0.9" in the three Notes cells, as the card's option says. Fix report 1's text "Zaru attributes no read, write or sign-in to a tenant" is replaced by the card's "Zaru attributes nothing to a tenant", matching D-030 above (third review S4). After PLAN-1 no compatibility-mode narrowing is needed.
2. **Integration modes and the strict-mode rating** (PLAN-1, E0.6-35). Compatibility mode leaves the product description once D-012 is reworded. The "Full (D-004)" rating for strict mode stays as written (ADR-0048), but rests on the backend-key question still under research (ADR-0074). Agent list.

### implementation-plan.md

1. **E0.9 row, Deliverable.** Add the twenty-three requirements listed in section 9 of [threat-model.md](../../threat-model.md) under "Requirements these answers place on E0.9".
2. **E3.1 row.** Add "no hardware P-256 key, even as a second layer (ADR-0046); the ADR records what WebAuthn PRF rests on (ADR-0044)".
3. **E8.1 row.** Add "one account per app, on each device (ADR-0047); `proveFor` ties the proof to the backend channel (ADR-0048)".
4. **E12.3 row.** Add "provides the strict-mode channel to which the proof is tied (ADR-0048)".
5. **E8.10 and E9.5 rows.** Add the web statement (ADR-0044).
6. **E10.5 row** (E0.6-33). Add: "owns the check that a developer's build verifies SDK artifacts against the release log, and how each SDK build runs it (ADR-0043, ADR-0070)".
7. **E0.2 and E10.5 rows** (E0.6-27). Add: state who reproduces a build before its hash is logged, how dependencies are controlled and which key signs releases.
8. **E15.2 row** (E0.6-14). Add: the ADR shows each KMS call is authenticated without relying on TLS, or that KMS cannot hold the key.
9. **E4.3 row** (E0.6-28). Add: says whether the two-endpoint cross-check stays on after M4, and what the witness agreements (H10) must require.
10. **E11.1 row** (E0.6-24). Add: whether a second, unrelated assumption can be added to private reads, and at what cost.
11. **E3.3 row** (E0.6-16, E0.6-25). Add: the QR-carried pairing secret, and what the existing device must show or require before it sends the keys.
12. **E5.4, E5.5 and milestone M2** (PLAN-1). E5.4 ("ES256 compact JWT plus a detached ML-DSA-87 signature") cannot be built as written; E5.5 holds no ES256 key; M2's "OIDC compatibility" goes. The new text waits for the owner's D-012 wording.
13. **M3, M6 and E0.9** (PLAN-2). Zero-knowledge authorization moves from M6 ("ZK attribute policies") into M3, with the tasks it needs: a circuit, issuer keys and audit scope; E0.9 designs it (agent reading, ADR-0077). ★-scale; the merge policy's red-team and consultant steps apply.

### threat-model.md (from plan review 1, red team should-fix 2)

Added on branch `plan-review-1` by agent `worker-zaru-plan-fix1`; agent text. Zero-knowledge authorization joins the MVP (agent reading of ADR-0077, pending the owner's confirmation on hive card HAG-70), and `threat-model.md` does not yet cover it.

1. **Issuer asset.** Add an asset for the attribute issuer's tree, roots and issuing key (AS-8 and AS-15 cover only the compat issuer), and an attacker who is both issuer and verifier: the app's own backend, if the owner's answer to Q4 (owner-queue PLAN-6, open) makes it the issuer. What it could try: many roots or tiny trees, an attribute value given to one or a few users, a chosen challenge against a stable per-verifier nullifier, and linking an unbound proof to the signed-in session.
2. **F-08, F-09 and F-10 carried over to attribute trees.** F-08: bind the attribute leaf to the enrolled account, so a leaf cannot be proved under another account. F-09: how the challenge and nullifier scope of an attribute proof are formed. F-10: how often issuer roots are published and which root a client uses. The plan already puts these on E0.9 part 4; the threat model gains them as findings or as notes on F-08 to F-10, as the docs-sync pass decides.

### ADR log, when `architecture.md` is edited (red team B1 (c))

1. ADR-0030 to ADR-0037 carry "Changed by" lines. When `architecture.md` is edited for an answer, the record that restates that section is updated to match and its "Changed by" line for that answer is removed. Whether a record may become Accepted before that is asked in E0.6-38.
2. ADR-0046 carries "Changed in part by ADR-0076"; it needs no further edit.
