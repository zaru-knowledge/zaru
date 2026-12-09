# Plan review 1: red-team check

2026-12-09 · Red-team temp (`worker-zaru-plan-redteam`) · Branch `plan-review-1`, commit `1ec0eb4` on `main` `4eafe2a` · Brief: hive card HAG-67 · Decides nothing.

**Verdict: FAIL.** Two blockers. Both have one-line fixes. Most of the branch holds up: compatibility mode, ES256, E10.5, the web gate in the definition of done, and the E0.9, E10.1, E10.2 and E13 coverage of attribute proofs all hold up. No edit adds a classical primitive. Line numbers below are for this branch.

## What was checked

- `git diff 4eafe2a 1ec0eb4 -- docs/implementation-plan.md`, row by row: every deferral, merge and dependency move.
- `docs/research/plan-simplification.md` in full.
- Against: `decisions.md` D-002 to D-028, `CLAUDE.md` non-negotiables, `threat-model.md` (F-08, F-09, F-10, AS-8, AS-15, item 23), ADR-0067, ADR-0076, ADR-0077, ADR-0020, `architecture.md` (every signature use).
- Owner answers in `tasks.json`: HAG-51 (both asks, `a` and `chosen`) and HAG-67 humanQA Q1 to Q6.

## Blockers

### B1. The issuer is shown as decided, and Q4 recommends it without its main security cost

- **Where:** `docs/implementation-plan.md:144` (E5.8: "In the MVP the issuer is the app's own backend … unless the owner answers Q4 … otherwise"), `:28` (out-of-scope list), `:315` (risk row: "issuer is the app's own backend in the MVP"). Also `docs/research/plan-simplification.md:115` and `:213`.
- **Presented as decided:** Q4 is open (HAG-67 humanQA, asked 19:06Z). The plan already writes the recommended answer into a task, the scope list and the risk table. Under D-028, an open owner question cannot be a task default.
- **Security cost missing from Q4:** if the app's own backend is the issuer, the issuer is also the verifier. So the one form only ZK authorization offers, a proof not bound to `P` ("some user with role X", section 4.1), can be undone by the same party it is meant to hide the user from:
  - **Many roots (the F-10 pattern):** the issuer publishes many attribute roots, or very small trees. The root a proof uses then narrows down the user. Shape A reveals the root, just as sign-in does.
  - **Tiny attribute sets:** the issuer gives an attribute value to one or a few users. The proof then names them.
  - **Nullifier and challenge (the F-09 pattern):** the per-verifier nullifier is stable per user by design. The verifier picks the challenge and scope, so it can link all of one user's unbound proofs together.
  - **Session link:** an unbound proof sent in the same backend session where the user is signed in as `P` is linked to `P` by connection or timing. The backend is not behind OHTTP (ADR-0075 research).
- **Why it matters:** the owner may pick the recommended option believing it gives the unbound property. In the MVP, that property is only as strong as rules E0.9 has not yet been asked to set.
- **Smallest fix:**
  1. In E5.8, the out-of-scope line and the risk row, replace the issuer statements with "issuer per the owner's answer to Q4 (open)".
  2. Add a con to Q4 option 1 in research section 8 (and to the card's Q4 when it is next shown): "issuer and verifier are the same party, so the unbound form protects only if E0.9 enforces log-published, rate-limited issuer roots, a minimum anonymity set per attribute value, nullifier and challenge rules, and a transport that does not link the proof to the signed-in session."

### B2. E15.2 drops "keys never leave KMS" from the M2 gate

- **Where:** `docs/implementation-plan.md:141` (E5.5 marked merged) and `:258` (E15.2 deliverable).
- **What changed:** the old E5.5 deliverable was "Keys never leave KMS". The new E15.2 deliverable is "keys held as the H2-1 answer says". That is no longer an acceptance criterion; it is an open answer.
- **Why it matters:**
  - D-020 still says "Signing keys live in each cloud's KMS".
  - H2-1 is open.
  - E15.2 is now an M2 gate, so the gate can pass with keys in any custody, exported or not.
  - Research table row P2 (`plan-simplification.md:186`) does not mention losing this criterion.
- **Smallest fix:** keep the criterion whatever custody is chosen. In the E15.2 deliverable, add: "private signing keys never leave the custody boundary (KMS per D-020, or what the owner's H2-1 answer sets); no plaintext export". Optionally restore "otherwise an ADR" from the old E5.5.

## Should-fix

1. **Web release rule has two gaps.**
   - `:181` (E8.10) says web support "is published only after E12.11". But E8.2a (`:172`) builds one federated plugin for iOS, Android and Web. A pub.dev 1.0.0-beta that contains the web implementation is a web release in practice.
   - `:223` and `:224`: E12.4 and E12.5 (npm, browser) do not depend on E12.11, though `:188` says E12.11 "gates every web release".
   - **Fix:** in E8.10 add "the published package declares no web platform, or its web implementation refuses to start, until E12.11". Add E12.11 to the Depends on column of E12.4.
2. **ZK authorization requirements on E0.9 part 4 are missing, and the threat model has no issuer entry.**
   - E0.9 part 4 (`:83`), E2.7 (`:114`) and E13.4 (`:241`) do not carry over the sign-in findings to attribute trees:
     - F-08: bind the attribute leaf to the enrolled account, so a leaf cannot be proved under another account.
     - F-09: how the challenge and nullifier scope are formed.
     - F-10: how often roots are published, and which root a client uses.
   - `threat-model.md` has no issuer asset (AS-8 and AS-15 cover only the compat issuer) and no attacker who is both issuer and verifier.
   - **Fix:** add these four items to the E0.9 part 4 text: root publication rule, challenge and nullifier rule, leaf binding, minimum set size. Add the threat-model issuer entry to the docs-sync list in research section 7.
3. **The HAG-51 answer is not recorded.**
   - `:5` and research `:23` say it is "to be recorded as an ADR". The owner did choose "No web release until signed bundles exist" (`chosen` [1, 2]), so the plan edit itself is owner-backed.
   - But `CLAUDE.md` requires the ADR, and D-016 still lists Web as an MVP platform.
   - The owner's other chosen option ("Ask the consultants what more can be done for app delivery") appears nowhere in the plan or the research doc.
   - **Fix:** add ADR-0078 on this branch before merge, and a consultant-list item for app delivery.
4. **The owner questions are not recorded where `CLAUDE.md` requires.**
   - `owner-queue.md` holds only PLAN-1 and PLAN-2; Q1 to Q6 are only on the hive card.
   - Card Q1 says only "D-012 is reworded". The research doc lists D-003(1), D-008 and D-025 as touched too (`:185`), and E9.1 already contradicts D-025's "both modes".
   - **Fix:** add PLAN-3 to PLAN-8 to `owner-queue.md`, each naming every row it touches.
5. **Placing ZK authorization in M3 is an agent reading.**
   - The reading is stated in ADR-0077. It adds 15 to 22 agent-weeks and audit scope, and scope is an "always ask" item.
   - `:5` and `:16` state it as plain fact.
   - **Fix:** label it "agent reading, ADR-0077" at `:5`, or have Q4 confirm the M3 placement explicitly.

## The signature question (Q2): no authentication path is left without a quantum-safe signature

- **All uses checked:** every signature use in `architecture.md`, `decisions.md` and the plan: log heads, policy list, releases, witness co-signatures, the OIDC key (gone), and issuer roots (proposed).
- **Result:** with ES256 and the compat token gone, ML-DSA-87 has no remaining use. Every remaining path would use SLH-DSA.
- **The plan does not apply Q2:** E1.3 (`:93`) is unchanged, which is correct.
- **One precondition:** the backend on the strict channel must authenticate by decapsulating with its certified KEM key. That is still a research candidate (ADR-0074 is open). If Q2 is answered "SLH-DSA only" before the channel design settles, the channel could be left with no specified authentication.
- **Suggestion (note):** make research condition (a) at `:160` a gate on applying Q2, not an assumption. Name the properties E10.1 must prove for KEM-based authentication: implicit authentication, key-compromise impersonation, forward secrecy.

## E15.2 as an M2 gate: what was lost from E5.5

- **Lost:** only "keys never leave KMS" (B2) and the "SLH-DSA where supported, otherwise an ADR" path.
- **Kept:** the rotation runbook and the per-provider ADR.
- **No longer needed:** the dependency on E5.4.
- **Gate status:** E5.5 was already an M2 gate, so moving the gate to E15.2 loses nothing.
- **Note:** M2 now says "production signing keys in custody". That needs the key ceremony (H13) and the H2-1 answer before M2, as before.

## Notes (no change needed)

- **Compatibility mode:** deferring E5.2 and E5.4 rather than deleting them matches ADR-0076 ("does not say whether compatibility mode is deferred or dropped"). Removing it narrows D-003(1), which raises privacy rather than lowering it.
- **Replay protection:** the only Zaru-side nullifier store left with E5.2. In strict mode the backend always held this job, so nothing is lowered. But E12.3 (`:222`) is now the only verifier. Its deliverable could name single-use challenge enforcement and the E0.9 challenge format (F-09).
- **Critical path (nit):** `:44` lists E5.1 → E5.3, but E5.3 does not depend on E5.1.
- **★ marking (nit):** E8.12 and E12.3 carry `verifyAttribute`, which is security-critical, but are not ★. E2.7 and E5.8 are ★, so the red-team coverage holds anyway.
- **Definition of done (nit):** the formal-model line `:23` omits the strict-mode channel that E10.1 (`:200`) now covers.
- **Regression app on web:** the M1 gate and the definition of done still run it on iOS, Android and Web, so web testing is not lost.
- **`product.md`:** "Zaru Policy (post-MVP)" is flagged by the research doc for a separate edit. That is correct.
