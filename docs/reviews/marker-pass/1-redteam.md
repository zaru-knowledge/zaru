# Marker pass: red team 1

- **Target:** PR #5, branch `marker-pass`, tip `0a48507`, against `main` `21b1845`.
- **Brief:** find a sentence whose meaning changed when its marker went, text that now claims more than the binding row says, agent text that now reads as the owner's words, and markers left for a binding row.
- **Verdict: FAIL.** One blocking finding (B-1). Everything else checked passes; five non-blocking notes follow.

## Blocking

### B-1. `docs/owner-queue.md:130`: the paragraph says the row is approved, then that it is still waiting for approval

The marker pass changed "the proposed batch in `decisions.md`" to "the batch in `decisions.md`, approved on HAG-79". The same sentence still ends "Approving that row would settle (c); until then it stays open." The next line, `docs/owner-queue.md:131`, still says "**Still open:** parts (c) and (d)."

- **Why it blocks:** the brief says no marker may be left for a binding row. "Until then it stays open" is one, and it now contradicts the words added just before it. Before the pass the paragraph was consistent: the row was proposed, so (c) was open. After the pass it is not consistent: the row has been approved, yet (c) is still open, and the line gives no reason. A reader cannot tell whether E0.6-26 (c) is settled. E0.9 and E9.5 depend on (c) (`docs/owner-queue.md:32`).
- **What the binding table says:** D-003 (3), at `docs/decisions.md:11`, reads "banned per pseudonym by the app", and the row was approved on HAG-79. The condition the paragraph itself sets for settling (c) ("Approving that row") is now met.
- **Fix:** pick one and state it:
  1. Close (c): "Approved on HAG-79, so (c) is settled: the table's wording stands and `architecture.md` already names the app ban." Then drop (c) from the "Still open" line at :131.
  2. Keep (c) open: say why approving the row does not settle it, and what is still needed from the owner.

  Option 1 follows from the paragraph's own condition. If the fixer is unsure whether that is a reading the owner has to confirm, choose option 2 and raise the question (stop condition 10). Do not leave the paragraph as it is.

## Non-blocking notes

- **N-1. `docs/research/plan-simplification.md:43`:** the line still says "proposed D-016 is in `decisions.md`, docs sync 1". D-016 binds now. This file is outside the file list in `0-change.md:5`. It is also a light-review path and a dated research note, so the line can stay as history. If the pass means to remove every marker, though, this one is left over.
- **N-2. `docs/owner-queue.md:470` and `:509`:** "approved on HAG-51, not yet in the file" (D-016, D-032) and "approved, not yet in the file" (D-030). All three rows are in the table now. These are dated "Rows touched" records, so they are acceptable as history. Adding a short "(now in the table)" would remove the stale status.
- **N-3. `docs/owner-queue.md:1204`:** "D-009 text, now in the `decisions.md` table (approval batch 1)." This can be read as saying D-009 was approved in batch 1. D-009 was approved on HAG-58, as the answer quoted just above it shows (`docs/decisions.md:17` and `:61` agree). No owner words are misattributed. Suggested wording: "(approved on HAG-58; entered with approval batch 1)".
- **N-4. `docs/reviews/marker-pass/0-change.md:7`:** the change record says a script confirms that each ADR Decision section matches `architecture.md` word for word. One line does not: `docs/adr/0032-components-and-what-each-learns.md:39`, "What each holds and learns:", has no identical line in `architecture.md`. That section's heading there is "## What each component learns". The mismatch already exists at `21b1845`, so this PR did not cause it. The record's claim is slightly too strong.
- **N-5. `CLAUDE.md:18`:** "kept as hygiene (D-012 removal)". The D-012 row (`docs/decisions.md:20`) says nothing about TLS. TLS is covered by D-010. The citation already existed with its marker before this PR, so dropping the marker did not change it. It does now read as a binding citation for a claim the row does not make. Suggested fix: cite D-010 here.

## Checked and passing

- **Every removed marker points to a row in the binding table at `21b1845`.** Every D-number cited in the changed files (D-002 to D-047, excluding D-001, D-027, D-035 and D-038) has a row in the table at `docs/decisions.md:9-55`. `docs/decisions.md` itself is unchanged by the PR. D-012 is the "*Removed.*" row, and "D-012 removal" refers to it correctly.
- **Markers left for a binding row:** a grep of `CLAUDE.md` and `docs/` (reviews excluded) for "proposed D-", "pending owner approval", "proposed batch", "proposed row", "(proposed", "Proposed D", "not yet approved" and "until the owner approves" finds only B-1 and N-1. The other matches are quoted card text (`owner-queue.md:1192`), the batch-1 record in `decisions.md:59`, and research-note uses of "proposed" that do not refer to D-rows.
- **"*Agent text, following proposed D-044:*" labels** (`CLAUDE.md:19`, `architecture.md:46`, ADR-0031:22, `threat-model.md:79`): removing them does not present agent text as the owner's words. The sentence "ML-DSA-87 keeps a registered algorithm id and is not built" is now in the approved D-008 row itself (`docs/decisions.md:16`). `docs/decisions.md:61` records that agent-text labels were removed when the owner approved the text. The sentence is attributed to a row, not quoted as the owner's words.
- **Meaning, line by line:** I read the word diff of all 108 changed lines. Apart from B-1, every change only drops a marker, or replaces a "binds only once approved" sentence with a statement that the batch was approved on HAG-79. None widens a claim beyond its row. The new "approved on HAG-79" statements (ADR-0030:38, ADR-0031:46, `implementation-plan.md:7` and `:88`, the owner-queue "Effect" lines) match `docs/decisions.md:57-61`. ADR-0034:13 ("defined in D-012, now removed") matches the D-012 row.
- **The change record is complete:** the set of changed lines (file and line) in the diff is identical to the set of lines listed in `0-change.md`.
- **ADR-0030 to ADR-0037:** the status line still reads "Proposed" in all eight. Each Decision section, with `../` link prefixes normalised, matches `architecture.md` line for line, except the pre-existing ADR-0032:39 heading (N-4).
- **`CLAUDE.md` rules are not weakened.** The new `CLAUDE.md:14` ("A row binds once it is in the table. If the docs ever cite a row that is not in the table, it does not bind: stop and ask") keeps the old rule's effect now that no row is proposed. A difference between a doc and a table row is still stop condition 10. "Never contradict them" (:7), stop condition 3, and every non-negotiable keep their wording. Only the markers were dropped from them.
- **The owner-queue history is kept.** Every quoted question, option and answer is unchanged. Only the "Effect" lines changed: each drops "Proposed" and adds "approved on HAG-79". No answer text and no dates were edited.
- **Repo hygiene:** none of the changed files contains an absolute local path or a machine account name.
