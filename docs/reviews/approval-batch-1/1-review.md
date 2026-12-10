# Approval batch 1: second review 1

- **Branch:** `approval-batch-1`, tip `3ee5839` on `main` `3928d38`.
- **Scope:** `docs/decisions.md` and `docs/reviews/approval-batch-1/0-change.md` (the only files changed).
- **Owner words checked against:** hive card HAG-79 (all four questions and answers), HAG-58 and HAG-51 as quoted at `3928d38`.

## Verdict: PASS

No blockers. Two should-fix items and two nits, none of which changes what the owner approved.

## What was checked, and how

1. **Exactly the approved rows entered.** A script parsed every table row at `3928d38` and at `3ee5839`. Unchanged: D-001 to D-007, D-010, D-013, D-014, D-018, D-021 to D-024, D-026 to D-028 (D-003 included). Changed or added: D-008, D-009, D-011, D-012, D-015, D-016, D-017, D-019, D-020, D-025, D-029 to D-047. That is the 27 rows of HAG-79 groups A and B minus D-003 (26), plus D-009, D-030 and D-031 approved on HAG-58 and HAG-51. No row outside that set changed.
2. **Text identical to the reviewed proposal.** Word-level diff of each entered Decision cell against its proposed (or approved) cell at `3928d38`. The only differences:
   - D-016: "built and tested on the same schedule and" dropped, as the HAG-79 option detail said ("One unmarked agent phrase in D-016 is dropped").
   - Agent-text labels removed: D-008 ("SLH-DSA only (the parameter set SLH-DSA-SHAKE-256s is *agent text*). *Agent text, following D-044:*" becomes "SLH-DSA-SHAKE-256s only."; meaning unchanged), D-032, D-034, D-042.
   - "The rest of the row stays" rows (D-011, D-025) and the D-017 Why-cell row: merged with the old table text; the kept parts are byte-identical to the old row.
   - D-029: approved HAG-51 text plus the addition, "Adds to the approved D-029: an" becoming "An".
   - D-030, D-031: identical to the approved rows, Why included.
   Why cells: old reason kept word for word, then "Changed:" and the proposal's sources, then "Approved on HAG-79 (...)". D-012's old reason is dropped, as the change record says.
3. **D-003 held.** Table row unchanged; the proposed row below the table is identical to `3928d38` apart from "Pending the HAG-79 follow-up." added.
4. **Owner quotes exact (script).** The HAG-79 blockquote equals the card's answer string byte for byte. The question quote, "purely as a middle manager", "knowing about contents of the data and for who they serve", "Approve all 27" and the timestamp 2026-12-10T01:34:43Z all match the card.
5. **No owner quote lost except by design.** Every quoted string at `3928d38` was searched in the new file. Five are gone, all by design and all named in the change record: "classical security only" and "no backend code" (old D-012), the HAG-58 and HAG-51 option quotes describing the old waiting section, and the D-025 placeholder "...that exercises every public API in strict mode, the only mode (D-034)." (its text is now in the row).
6. **Change record.** Line numbers in `0-change.md` match the table. No absolute local path, machine name or secret in either file. The "No row is proposed for D-005, D-013, D-007" paragraph is unchanged.

## Blockers

None.

## Should-fix

1. **`docs/decisions.md:67` — the D-003 hold reason is out of date.** It says a follow-up "asks" and "Until the owner answers". The owner answered on HAG-79 at 2026-12-10T01:35:47Z, a minute before this commit: "Yes: server blind, phone app shows the data". The chosen option's detail says "we add this sentence and the real-name point to D-003 in plain words", so D-003 needs new text and still cannot enter as proposed. Holding it is right (and the dispatch asks for it), but the follow-up branch should reword this paragraph and write the new D-003 text for approval soon.
2. **`docs/decisions.md:11` — the binding D-003 still states limit (1) "In OIDC compatibility mode ...", while binding D-012 (line 20) removes compatibility mode.** The limit is moot rather than contradictory, and the section at line 67 says D-003 stays binding until the follow-up. It is a reason to land the D-003 follow-up before other work cites D-003.

## Nits

1. **`docs/decisions.md:42` — D-034 now reads "learns nothing. the proof is tied to ...".** Removing "*Agent text:*" left a sentence starting in lower case. Capitalise "The" (no change of meaning).
2. **`docs/decisions.md:42` — D-034 Why says "Strict-mode sentence from D-012 as it stands."** D-012 is now removed; "as it stood at `3928d38`" would be clearer.

## Follow-up already in the change record

`CLAUDE.md` (lines 18, 19, 25 and its paragraph on the proposed batch), `architecture.md`, `product.md`, the threat model and ADR-0030 to 0037 still say "proposed ..., pending owner approval" for rows that now bind. Same content, so not a conflict, but the pass should follow this merge closely.
