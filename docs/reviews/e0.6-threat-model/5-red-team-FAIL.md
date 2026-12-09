# E0.6 threat model: Red team

_Copied from the `body` of the report message that agent `worker-zaru-e06-redteam` sent to the orchestrator at 2026-12-09T14:51:30.703Z, about branch `e0.6-threat-model` at `1c166fb`. Below the line the text is byte for byte the same, plus a final newline._

---

E0.6 RED TEAM, branch e0.6-threat-model @ 1c166fb (detached, read only). VERDICT: FAIL. There are two blockers, and both mislead a later task. Most fixes are wording; four points need the owner.

WHAT HELD
- I checked all 36 owner answers in tasks.json (HAG-13 to HAG-54) by script. Each answer, and each chosen option's label and detail, appears word for word in the ADRs and in owner-queue.md. HAG-49 (free text) correctly has no ADR, and E0.6-26 stays open. HAG-60 and HAG-61 (no answer) are correctly open as E0.6-30 (2) and E0.6-33.
- Statuses: 58 Accepted (0001-0028 and 0039-0068) and 10 Proposed (0029-0038). This matches HAG-20 and HAG-54.
- The branch changes none of CLAUDE.md, decisions.md, architecture.md, product.md or implementation-plan.md.
- Agent readings are labelled in ADR-0042, 0045, 0046, 0050, 0053, 0057 and 0063. Entry text is told apart from card text. The "or decision" wording that crept in through god's relay is called out.
- No ADR contradicts a CLAUDE.md non-negotiable or a D-row on its face. The 18 E0.9 requirements (threat-model.md:591-610) each trace to a chosen option.

BLOCKERS
B1. Precedence says the outdated text wins over the owner's answers. Wording fix: route the conflict to stop condition 10. Changing the order of authority itself needs the owner.
  - threat-model.md:557 says the protected docs "have not been changed yet ... until then those docs read as before".
  - threat-model.md:11 says that if this document differs, decisions.md and architecture.md "are right".
  - adr/README.md:7 says the ADR log "is last in the order of authority".
  - Line 7 of every restating ADR (0030-0038) says "If the two differ, architecture.md is right".
  - Together these let an agent follow text the owner has overruled, and cite the docs for it:
    - architecture.md:46 bans RSA and elliptic curves only "as a sole protection", and D-011 says hardware keys are "never the only protection". Against ADR-0046 (banned outright).
    - architecture.md:81 has one account across apps. Against ADR-0047.
    - architecture.md:145 sends the account keys over the hybrid key exchange (KEM) alone. Against ADR-0057.
  - The restating ADRs also still describe the overruled design and do not link the answers:
    - 0031:25 and :37 (F-01 still open; no link to ADR-0046)
    - 0033:17 and :30 ("the docs do not say" whether keys serve several apps)
    - 0036:15-17 and :27 (no QR secret; no link to ADR-0057 or 0064)
    - 0034:38, 0037:28 and 0038:29 ("the docs do not answer")
  - Under README:56, these restating ADRs become Accepted once their pull request merges and the consultants review them. They would then be Accepted while still describing what the owner overruled.
  - Fix:
    - (a) Every restating ADR whose section an owner answer changed carries "Changed by ADR-00xx; until architecture.md is edited, a task touching this section stops (stop condition 10)".
    - (b) threat-model.md:557 and README:7 say the same.
    - (c) Fix report 2's edit list gains these ADR updates.
B2. The malicious app developer is marked as answered, but the answer does not address it. Needs the owner.
  - The ask: the per-app answer (ADR-0047) makes the host app's own code the holder of that account's k_id, k_data and plaintext. Is that an accepted limit beside D-003? D-003(2) covers only "knows that user", not "reads that user's vault".
  - threat-model.md:176 (B-7) and :231 (C-13) say "None stated → F-04", and F-04 is marked answered at threat-model.md:564 with "Keys never leave the app sandbox". The sandbox is the app's own, so the SDK cannot stop the host app sending the keys to its own backend, or pushing an update through a store, which ADR-0043 makes a non-goal.
  - The misuse: E8.1, E3.1 or E9.5 cite "keys never leave that app sandbox" as protection against the host app.
  - Fix: reopen B-7 and C-13 as a stated trust assumption, and add an owner-queue entry with the ask above.

SHOULD-FIX
S1. ADR-0046:41: "E1.1 may pin no library for these algorithms". This conflicts with the two exceptions the same option keeps: TLS needs an RSA or elliptic-curve stack, and the compat ES256 token needs a signer (E5.5). An agent could leave the ES256 signer out, or write a lint that flags TLS. Wording fix: "apart from TLS and the compat ES256 signer".
S2. ADR-0057:55: "D-009 is then read as 'never through a key exchange alone'", with no condition attached. Its own line 49 says D-009 reads as before until the owner approves the wording. Line 55 lets any later flow (the strict-mode channel, E6.5 sharing mailboxes) put user data under a key exchange plus any extra secret and cite D-009. Wording fix: limit it to pairing with a 256-bit secret that never crosses the network, pending the owner's wording.
S3. The body of the threat model was not updated after the answers. Wording fix.
  - :70 still lists F-01, F-05, F-06, F-07, F-14, F-16, F-19, F-20, F-24 and F-27 as "do not yet answer".
  - :110 (TB-8) still says "the channel is the app's own".
  - :112 (TB-10), AS-20, :362 and N-8 have no QR secret, and the QR code is not listed as a secret asset.
  - :191 (N-5) says "None stated".
  - :235-236 (section 5.7) says "Capability/Must not get: not stated", although HAG-43 put this attacker in scope.
  - :466-478 (non-goals) lacks the MVP rollback non-goal from ADR-0056. S-13 at :140 still says "None stated".
S4. The strict-mode channel (ADR-0048) adds threats the model does not list.
  - Wording fix: add the backend's channel key as an asset, with what its theft yields.
  - Needs the owner: the claim "Full (D-004)" may rest on a non-goal. Today an active D-004 attacker could impersonate the backend to the client (pick challenges and link users via F-09, or feed a fake session). That depends on how the backend's key reaches the client, which ADR-0048:33 sends to E0.9; the E0.9 list at :597 omits it. Each way of getting the key there has a cost:
    - pinned in the app binary: rests on store delivery, a non-goal under ADR-0043;
    - fetched from the Zaru log: tells Zaru which app, against ADR-0041 and ADR-0042, and opens a split view of backend keys, which F-29 does not cover.
S5. The strict-mode channel carries app and user data under the hybrid key exchange alone. This is the same D-009 tension as F-16: record now, decrypt after a break of both families. Nothing raises it. Needs the owner.
S6. Per-app accounts plus the goal of one account per device (ADR-0050:61-65) pull against ADR-0042. Any token that enforces uniqueness per device and app must either carry app_id (Zaru then attributes an enrollment to a tenant) or be the same across apps (Zaru then links one device's accounts across apps). ADR-0050 does not state this constraint. Wording fix: add it to the E0.9 goal; it returns to the owner anyway if no clean design exists.
S7. threat-model.md:226 (C-8) gives as its defence "P is stable because k_id never rotates". With bans in the app only (ADR-0051), accounts per app, and no limit on creating accounts until E0.9, a banned user can reinstall the app and get a new k_id. Wording fix: say the ban can be evaded until the ADR-0050 goal is met.
S8. The rollback non-goal (ADR-0056) also hides secrecy effects. A server that withholds the record announcing a k_data rotation (E3.2), or revocation state, keeps honest devices writing under keys a thief holds. ADR-0056 could be cited to wave this away as "availability". Wording fix: the non-goal covers availability only, and secrecy effects go to OP-3 and E0.9.
S9. Build chain (ADR-0065): until M4 there are no witnesses, and the operator holds both the release key (D-020, its own KMS) and the log. The required check of ADR-0043 then verifies against a log that only the operator controls. Section 7 (:452-460) leaves this out. Wording fix.

NOTES
N1. ADR-0045:37 reads "the verifier supplies nothing" without the safeguards: app_id and a value from the client. Taken literally, N = H(s_d) would link a device across apps. Line 41 limits this. Suggest adding "N must not link sign-ins or apps beyond P".
N2. ADR-0050:66-67: "attestation ... not adopted" could be cited as a permanent no. The chosen option sends the question back to the owner if no design exists.
N3. HAG-20's rule makes an owner-answer ADR Accepted as soon as it is written, so a recording error would carry Accepted status. Reviewers should keep running this tasks.json cross-check.
N4. The options in E0.6-30 (2) (owner-queue.md:57-60) differ from those the HAG-60 card offers, which include "A design reference, not a rule". When the owner answers, it may be mapped to the wrong option. Copy the card's options into the entry.
N5. Restating ADR status lines still say "(ADR-0039, cautious reading)". ADR-0054 now settles the status.

NOT CHECKED
- docs/research/pairing-k-data.md and the doc-conflicts review.
- docs/implementation-plan.md task rows beyond those cited.
- product.md beyond lines 15-40.
- ADRs 0001-0029 and 0032, 0034, 0035, 0037, 0038 checked word for word against their source rows (only their links and statuses were checked).
- Review files 1-4 beyond 4-fix-report-2.
- Whether the line numbers [A:nn] and [PR:nn] at edb7400 still match.
- Whether the threat-model numbering (F, S, TB) is internally consistent.
