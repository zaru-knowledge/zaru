# Docs sync 1: second review (correctness and faithfulness to the owner)

- **Branch:** `docs-sync-1` at `cb722e5`, on `main` `a84b817`.
- **Reviewer:** independent temp, second review under ADR-0080's stand-in gates.
- **Source of truth:** `q`, `a`, `chosen` and option text on hive cards HAG-58 to HAG-77 in the hive `tasks.json`, read directly from that file (not from a relay). Also checked: HAG-7, 13, 14, 15, 17, 20, 23, 24, 29, 32, 40, 43, 47, 51, 61, 68, 69, 73, where the branch quotes them.
- **Not blocked on:** DS-1 to DS-6 (HAG-77, unanswered). The provisional wording is judged below.

## Verdict: FAIL

Two blockers. Both are small fixes. Everything else checked holds (see "What was checked and holds").

## Blockers

**B1. The "security chip" custody mode claims more than the research note supports.**
`docs/architecture.md:103` says the keys "Stay in the phone's security chip" and that the app can read data "only while the user unlocks". `docs/decisions.md:79` (D-046) says "keys that stay in the phone's security chip", and `docs/implementation-plan.md:131` (E3.7) says "keys stay in device hardware". The research note the branch cites says otherwise: `docs/research/host-app-trust.md:31` (option B) says "Today hardware runs AES/HMAC, not SHAKE256 KDFs or the STARK prover, so `k_id` (pseudonyms, proofs) and `k_data`'s SHAKE256 derivations cannot run there". Line 103 of the same note, the text the owner was pointed to, says "Not every operation can run in the chip". So `k_id` and the `k_data` derivations leave the chip while in use, and the host app can read them then. Phone chips also hold only P-256 for asymmetric keys, which proposed D-011 bans. `architecture.md` ranks above the plan and the spec work that follows it, so it must not state a security property the design does not have.
*Fix:* in all three places, say which keys stay in hardware (hardware AES/HMAC sealing and wrapping keys, per-use face or fingerprint) and that `k_id` and the `k_data` derivations are unsealed in the app's process while in use, citing `host-app-trust.md` §3 and option B. In `architecture.md:103`, reword the "who can read" cell to match (the app can read keys and data while they are unsealed for use, not only "while the user unlocks" in the sense of never). Note the Apple post-quantum spike (E3.6) as the only route under study to keep more in the chip.

**B2. The owner-queue record for E0.6-35 leaves out the two answers that D-040, D-008 and D-019 rest on.**
`docs/owner-queue.md:1785–1906` records HAG-64 questions [1] to [10] and stops. It leaves out [11] (answer "what happens if we allow both ML-DSA and SLH-DSA over just SLH-DSA?"), [12] (chosen "Three, any two sign") and [13] (chosen "SLH-DSA only", on the question citing C2SP tlog-cosignature and ML-DSA-44). The change map says otherwise: `docs/reviews/docs-sync-1/0-change.md:18–19` points "Three, any two sign" and "SLH-DSA only" at the "E0.6-35 follow-up". CLAUDE.md ("After the answer: record it in the issue or queue entry") needs the queue to hold the answer. Today the only places these words appear are the proposed rows they justify.
*Fix:* add [11], [12] and [13] to the E0.6-35 follow-up in the same format as the others (question as asked, chosen option, answer word for word, timestamps 21:04:08/21:05:44, 21:04:08/21:04:33, 21:06:07/21:12:54). Put a blank line before the `### E0.6-36` heading at `:1907`.

## Should fix

**S1. The owner questions in `0-change.md` §5 do not match what card HAG-77 asks.** The owner answers the card, so the record and the card must ask the same thing, or the answers will not map back to the branch.
- DS-2 (`0-change.md:87`): option A here is "any two of three sign both medium-term keys and root changes", at a cost of "a few times a year". The card's first option is "Every backend key the developer vouches for", costed at "two keys out for each renewal (about weekly)". The card's cost is wrong: `research/backend-key-vouching.md:84–85` says the root signs the medium-term key "a few times a year" and the backend key is renewed automatically by the medium-term key, with no person involved. The orchestrator should correct the card before the owner answers.
- DS-3 (`:88`): option C here is "both after M3"; the card says "Both after M4".
- DS-5 (`:90`): three options here (H10 pack; Zaru-funded now; accept a slip); two different ones on the card (draft pack now; wait until M4 is near).
- DS-6 (`:91`): here it asks the owner to approve D-003 (4), the default that lets an app read its own users' keys and data. The card asks the owner to confirm that "key storage in the security chip or a separate Zaru app is a developer option, both allowed". These are different claims. A "Correct" on the card would not approve the D-003 (4) text.
*Fix:* make §5 and HAG-77 word for word the same (the orchestrator owns the card), or note in §5 that the card's wording rules.

**S2. D-008 reads as if the owner picked an option, but the answer was free text.** `docs/decisions.md:47` writes the answer as given "(on the option "SLH-DSA only; ML-DSA kept as a swappable option, not built")". HAG-67 question [7] has no `chosen`, and `owner-queue.md:444` correctly says "Free text; names no option". The clause "ML-DSA-87 keeps a registered algorithm id and is not built" is therefore not the owner's words. *Fix:* say the answer was free text on that question, and mark the registered-id clause as *agent text* (it follows from D-044).

**S3. `architecture.md` states what "any two sign" covers without pointing at DS-2.** `docs/architecture.md:135` says "any two of them must sign. They vouch, through a medium-term key, for the backend's short-lived D-007 key". That reads as DS-2 option A. D-040 (`decisions.md:73`) cites DS-2; the architecture text does not. *Fix:* add "(scope: owner question DS-2)" as at `:84` and `:200`.

## Nits

- **N1.** The answers are no longer word for word where the owner's line break was turned into ". ": `decisions.md:54` ("Yes, plan it for M4. Note: …"), `:74` ("… optional in-person secret. Note: …"), `:79` ("… A separate Zaru app. Note: …"), `implementation-plan.md:224` ("… too. Note: …"). The card has a blank line with no full stop. Use " / " or a line break, or say "(note:)" outside the quote marks.
- **N2.** `0-change.md:45` calls HAG-76 "**unanswered**", and `owner-queue.md:676` calls it "open". On HAG-76 the owner chose "Go public now, after a history scan for secrets" (23:38:04Z), before this branch's commits (23:34 to 23:42Z). Only question [2] is still open. ADR-0080's "card HAG-76 open" can stay, but should add that going public is chosen and pending.
- **N3.** DS-3 (`0-change.md:88`) says "no milestone or size was asked". That is true of the card, but the research note behind it (`research/host-app-trust.md:101`) asked "Which should the MVP (M3) offer". Tell the owner, so the DS-3 answer can be read against it.
- **N4.** `0-change.md:87` quotes the card as "three, any two sign". The card has "Three, any two sign".

## Provisional wording on DS-1 to DS-6 (not blocking)

- DS-1: D-012 "*Removed*" plus D-034 (`decisions.md:50`, `:67`) matches the option detail "D-012 is removed" and is marked *agent text*. Acceptable as provisional.
- DS-2: D-040 is written as option A and cites DS-2. Acceptable once S3 is fixed.
- DS-3: E3.7 and E3.8 carry no milestone and are not in the M3 or M4 lists (`implementation-plan.md:44–45`). Correct.
- DS-4: E4.5 (`implementation-plan.md:142`) follows research D7 and names DS-4. Acceptable. Proposed D-019 and D-037 say only "vault fingerprint … developer option", which fits both DS-4 options.
- DS-5: E4.3 and the risk row (`implementation-plan.md:140`, `:331`) commit no spend and route funding to the owner. Correct under stop condition 6.
- DS-6: D-003 (4) (`decisions.md:46`) follows the option the HAG-63 [1] question recommended. The answer named no option, so it rightly stays proposed. See S1 for the card mismatch.

## What was checked and holds

- **No approval claimed.** Every new or changed D-entry is under `## Proposed batch 1 (docs-sync-1): not binding until the owner approves each row` (`decisions.md:38`). The binding table D-001 to D-028 is byte-identical to `a84b817`. D-009 (HAG-58 "Approve as proposed") matches the card's proposed text exactly and is still listed as proposed only so the table edit gets reviewed. That is conservative and correct.
- **Quotes.** I matched every quoted string added in `decisions.md`, `architecture.md`, `implementation-plan.md` and `owner-queue.md` against the card text in a script, after normalising whitespace and apostrophes. All quotes of owner words or option text match, apart from N1 and N4. Text that did not match is either moved repo text, quotes of research notes or outside sources already on `main`, or labelled *agent text*. `owner-queue.md` moves and fills entries: of 2,168 old lines, only the intro line, the "Most urgent" line and eight `_open_` answer lines are missing verbatim at the tip.
- **Card-by-card.** HAG-58, 63, 64 ([2], [5], [6], [7], [12], [13]), 65 ([1], [3]), 67 ([0], [2], [3], [5], [6], [7]), 70 ([1], [2], [3], [4], [7], [8], [9], [10], [11]), 75 ([0]–[3]), 17 ([2]) and 7: each row in `decisions.md` and each passage in `architecture.md` and the plan says what the card's chosen option or words say. The availability window (default 15 minutes, ceiling 24 hours), "record only", "unlisted by default", "always both", "no rotation", "not in the MVP" (export) and "plan it for after M4" are all written correctly.
- **Plan sizes.** `research/availability-rollback.md` §6: D3 + D4 = 3–5 (E4.4), D1 + D2 + D5 + D8(a) = 4–6.5 (E6.6), M3 set 7–11. D7 6–10 (E4.5). D9 3–6 plus contracts (E16.2). All match. `research/one-time-keys.md` §7: E3.5 2–3, E6.7 1.5–2.5, E13.5 briefs 1–1.5, total 7–10. All match. Backend key chain 5–8 plus 2–4 listed (`backend-key-vouching.md` §5) gives the header's 5–12. The M3 growth of 19–33 is the sum of 7–11, 7–10 and 5–12. E4.3's 3–5 is labelled an agent estimate. The header says that the red team and consultants come on top unless a row says otherwise, which matches both notes.
- **ADRs.** ADR-0030 to ADR-0037 all still read "Status: Proposed" at `cb722e5`, untouched by the branch. ADR-0080 quotes HAG-7's question and chosen option word for word. It is marked Accepted as a record of an owner answer, per ADR-0039.
- **Primitives.** The branch adds no primitive. The only primitives it names are SHAKE256, AES-256-GCM-SIV, SLH-DSA-SHAKE-256s, the D-007 pair and Argon2id. ML-DSA-87 appears only as "registered, not built".
- **Repo hygiene.** No absolute local paths in the changed files.

## Threat note

If merged as is, a developer or a later agent could read `architecture.md:103` as a promise that "security chip" custody keeps `k_id` out of the host app's reach, and build or sell a mode on it that a hostile host app defeats (B1). An auditor checking why D-040 says "any two" and why witnesses are SLH-DSA-only would find no owner record in the queue (B2). With the fixes, both claims trace to the research note and the card.
