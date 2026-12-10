# Docs sync 1: red team

- **Branch reviewed:** `docs-sync-1` at `cb722e5`, against `main` `a84b817` (6 commits, 13 files).
- **Source of truth:** the `q`, `a`, `chosen` and option text of hive cards HAG-58 to HAG-77 in the hive `tasks.json`, read directly from that file, plus HAG-7, HAG-17 and HAG-51 where the branch cites them.
- **Brief:** look for owner words that are misquoted or stretched, proposed decisions written as if binding, a lowered security floor, contradictions between `architecture.md`, `decisions.md` and the plan, sizes that do not add up, and a weakened protected-path policy. DS-1 to DS-6 (card HAG-77) are unanswered, so this report judges their provisional wording and does not block on them.

## Verdict: FAIL

Two blockers. Both are small text fixes. Everything else checked holds.

## What was checked and held

- **Quotes.** A script pulled every quoted string of 12 characters or more from the added lines and searched for it in the card text (`q`, `a`, option labels and details) and in the repo at `a84b817`. All were found. The only differences: four quotes turn a line break into ". " (N1), and one card paraphrase is quoted in owner-queue (S7).
- **Nothing is marked approved.** Every new or changed D-row sits under `decisions.md:38` "Proposed batch 1 ... not binding until the owner approves each row". The table above it (D-001 to D-028) is unchanged. `architecture.md:5` and the plan header (`implementation-plan.md:7`) say the binding row wins until approval. But see S1: some of these rows were in fact approved.
- **ADR-0030 to ADR-0037** are still `Status: Proposed` (line 3 of each file). The branch does not touch them.
- **Protected-path policy.** No change to `CLAUDE.md`, `.github/protected-paths`, CODEOWNERS or CI. ADR-0080 quotes the HAG-7 option word for word. N4 is a nit on it.
- **Sizes**, checked against the research tables:
  - `availability-rollback.md` §6:
    - E4.4 3–5 = D3 1–2 + D4 2–3.
    - E6.6 4–6.5 = D1 + D2 + D5 + D8(a).
    - M3 set 7–11.
    - E4.5 6–10 (D7).
    - E16.2 3–6 (D9).
  - `one-time-keys.md` §7:
    - E0.9 part 1: 1.5–2.
    - Part 2: 1.
    - E3.5: 2–3.
    - E6.7: 1.5–2.5.
    - E13.5 briefs: 1–1.5.
    - Total 7–10.
  - `backend-key-vouching.md` §5: 5–8 unlisted, plus 2–4 for listed.
  - Total for M3: 7+7+5 = 19 and 11+10+12 = 33, which matches "19–33" (`implementation-plan.md:330`).
  - E4.3 at 3–5 is labelled as an agent estimate.
- **Answers applied as chosen:** HAG-58 D-009 text; HAG-64 "Unlisted by default, listed on request", "Record only", "Three, any two sign", "SLH-DSA only", "No"; HAG-65 "Always both" (D-007 unchanged); HAG-67 PLAN-3 to PLAN-8; HAG-70 "Availability only", Q2a, Q2b, "Ceiling 24 hours, default 15 minutes", Q4, Q5, "Yes, M3", E0.6-38, E0.6-39; HAG-75 Q1 to Q4. HAG-62 (free text) is not treated as a choice in `decisions.md:82`.

## Blockers

**B1. The hash row in `architecture.md` settles open conflict E0.6-26 (b) toward the option the owner did not choose, and the change record does not list it.** (`architecture.md:43`)

- **What changed.** The row used to say "512-bit outputs for long-lived values". It now says "512-bit outputs for long-lived commitments and Merkle trees (D-005); other lengths set by E0.9's table (ADR-0072)". That is card HAG-62 option 2, "Commitments and Merkle trees only ... `architecture.md` is corrected to match. Smallest outputs."
- **What the owner said.** "Whichever answer has the best strong security and allows the end-user developer to decide."
- **What the record says.** ADR-0072 (Consequences) says D-005 is not changed and "Until then D-005 and `architecture.md` differ and a task that sets a length stops (stop condition 10)". Fix report 2 item 19 sends the wording to the owner together with E0.9's table.
- **Effect.** The edit lowers the architecture's stated floor: user IDs, nullifiers and revocation tags are no longer 512-bit by architecture. It also removes the stop that ADR-0072 set.
- **Not in the change record.** `0-change.md` does not list the change, and `decisions.md:82` says no D-005 row is proposed.
- **Fix:** restore the old wording and add "(conflict with D-005 open: ADR-0072, owner-queue E0.6-26 (b))".

**B2. D-037 and the definition of done say "never" but leave out residual risks that the research and `architecture.md` state.**

- **Where.** `decisions.md:70` says "It must never make new data readable by someone else" and names only the window-W exception. `implementation-plan.md:19` says the server "cannot make new data readable to a thief" with no exception at all.
- **What else is stated elsewhere.**
  - `architecture.md:239` adds: "Before M4 a server that singles out one device can hide a key-change mark from it until witnesses arrive".
  - `availability-rollback.md` §4 lists three residual risks: the window W; a pre-M4 split view; and, against a thief holding every account key, detection plus re-pairing only.
  - The owner saw the first two as caveats on HAG-70 Q1.
- **Effect.** A pre-M4 split view is not bounded by W, so the owner would approve, as binding text, a guarantee stronger than the design delivers. That text would also contradict `architecture.md`.
- **Fix:** add all three residual risks to D-037 and to the definition-of-done line, worded as in research §4.

## Should-fix

**S1. Rows the owner already approved are filed as needing approval, and two approved rows were reworded without a mark.**

- **D-009** (`decisions.md:48`). HAG-58 chose "Approve as proposed", whose detail reads "The row is edited with exactly this text, under second review and red team." The batch heading (`:40`) says a row is not binding "until the owner approves each row", which asks for approval a second time. `architecture.md:180` meanwhile says "D-009 as approved on HAG-58". The two files disagree.
- **D-029 to D-032** (`decisions.md:62–65`). HAG-51 ask 2 says "All four are recorded as approved." D-029 says why it is not marked approved (the text grew). D-030 and D-031 do not say so, yet their wording differs from what was approved:
  - D-030 was approved as "Zaru attributes no read, write or sign-in to a tenant; the meters in `product.md` are redesigned to fit". The branch has "Zaru attributes nothing to a tenant. Billing meters are redesigned in E0.9."
- **Fix:**
  - Label D-009, and D-031/D-032 where their wording still matches, "approved on card X; enters the table when this review passes".
  - Use the approved D-030 text word for word, or mark the new wording as *agent text* that needs fresh approval.

**S2. Card DS-6 asks a different question from the branch's DS-6.**

- **The branch.** DS-6 (`0-change.md:91`) asks the owner to approve D-003 (4): by default the host app can read its own users' keys and data.
- **The card.** HAG-77 DS-6 asks to confirm only that "key storage in the security chip or a separate Zaru app is a developer option, both allowed". It never shows the default limit.
- **Effect.** A "Correct" on the card would not approve D-003 (4), which `decisions.md:46`, `:79` and `architecture.md:21` all rest on.
- **Fix:** ask again with the D-003 (4) text word for word.

**S3. Card DS-2 overstates the cost of option A.**

- **The card.** HAG-77 DS-2 says option A needs "two keys out for each renewal (about weekly)".
- **The research.** `backend-key-vouching.md` §3.1 step 2 has master keys sign the medium-term key "a few times a year". The weekly backend-key renewal is automatic and signed by the medium-term key. `0-change.md:87` also says "a few times a year".
- **Effect.** The card's cost steers the owner toward the weaker option B.
- **Fix:** correct the card before the owner answers.

**S4. "Any two sign" appears as settled where DS-2 is not cited.**

- **Where.** `architecture.md:135`, `implementation-plan.md:21` (definition of done), `:88` (E0.9 part 3) and `:156` (E5.9). Only `decisions.md:73` points to DS-2.
- **Fix:** add "(scope: owner question DS-2)" at each.

**S5. The security-chip custody mode claims more than the research supports.**

- **The claim.** `architecture.md:103` says that in this mode the app can read data "only while the user unlocks".
- **The research.** `host-app-trust.md:31` and `:39`: phone hardware runs AES and HMAC, not the SHAKE256 derivations or the prover. So `k_id` and `k_data` leave the chip in use, and the app can copy them during any unlock.
- **Fix:** say that a sealing key stays in the chip, and that the app sees the account keys while unlocked and could copy them then.

**S6. New security-critical tasks are not starred (★).**

- **E6.6** (`implementation-plan.md:167`) holds the D-037 secrecy check: accept a data key only if it matches the logged mark, and alarm otherwise.
- **E4.5** (`:142`) holds vault receipts.
- **The research** places those designs in ★ tasks (D5 in E3.2 ★, D7 in E6.1 ★).
- **Effect.** Without the star they get normal review, not 3 red teams and consultant sign-off.
- **Fix:** star both, or ask the owner.

**S7. Owner-queue quotes a paraphrase as if it were the owner's words.** (`owner-queue.md:2122`)

- **Where it comes from.** The HAG-70 question, copied faithfully, contains "zero-knowledge is important to me as an earlier step to get correct".
- **The owner's words** on HAG-69 were "zero knowledge is important to be to get correct earlier". `decisions.md:76` quotes these correctly.
- **Fix:** add a note that the card paraphrased.

## Nits

- **N1.** A line break in an answer becomes ". Note:", which adds a full stop the owner did not type: `decisions.md:54` (D-019), `:74` (D-041), `:79` (D-046), `implementation-plan.md:224` (E11.1). Keep the break or write " (note: ...)".
- **N2.** `decisions.md:47`: "Log witnesses also sign with SLH-DSA-SHAKE-256s only". The owner chose "SLH-DSA only". The parameter set is agent text and is not marked.
- **N3.** Agent text not marked: `decisions.md:65` (D-032 "E3.1 records what web key sealing rests on"), `:67` (D-034 last sentence), and `:75` (D-042 "after recovery": HAG-75 Q1 asked only about a phone "lost or removed"; recovery comes from research C2).
- **N4.** `adr/0080-stand-in-merge-gates.md`: add that the ★ requirements (3 red-team agents, consultant sign-off) are unchanged under the stand-in gates, so the quoted option cannot be read as replacing them.
- **N5.** `implementation-plan.md:7` gives the backend key chain as 5–12 agent-weeks, while `0-change.md:53` says "5–8 unlisted, +2–4 listed". The arithmetic agrees; one form is clearer.
- **N6.** ADR-0030 to ADR-0037 still say "Records `architecture.md` as written by the owner on 2026-12-08". Before they are accepted "together" (HAG-70 E0.6-38), they need re-syncing to this edit.

## Threat note

An attacker who wanted a weaker system through docs alone would:

1. Edit the binding architecture text inside a large sync without listing the edit (B1).
2. Get the owner to approve a "never" whose exceptions sit in a different file (B2).
3. Steer the owner's pending answers with a card that differs from the record (S2, S3).

Each is caught by checking the changed line against the card, the ADR and the research note it cites. Once fixed, these checks belong in every later docs-sync red team.
