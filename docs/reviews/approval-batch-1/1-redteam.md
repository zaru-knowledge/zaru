# Approval batch 1: red team 1

- **Branch:** `approval-batch-1`, tip `3ee5839`, base `main` `3928d38`.
- **Scope:** `docs/decisions.md` and `docs/reviews/approval-batch-1/0-change.md`.
- **Owner words read from:** the hive tasks.json, cards HAG-79, HAG-51 and HAG-58 (`q`, `a`, `chosen`, option text), by script.

## Verdict: PASS, with should-fix

No row slipped in, no row altered beyond what the owner approved, and every owner quote is exact. Four should-fix items and three nits below; none blocks the merge.

## What was checked, and how

1. **Row set.** HAG-79's 27 rows are group A (D-012, D-015, D-019, D-033, D-035, D-036, D-038, D-039, D-040, D-043, D-045, D-047) and group B (D-003, D-008, D-011, D-016, D-017, D-020, D-025, D-029 addition, D-032 changed, D-034, D-037, D-041, D-042, D-044, D-046). The owner chose "Approve all 27" (`chosen` [0], 2026-12-10T01:34:43Z). HAG-58 approved D-009; HAG-51 approved D-029 to D-032. The table at the tip changes exactly these rows: the 26 rows of HAG-79 without D-003, plus D-009, D-030 and D-031. Every other row (D-001, D-002, D-003, D-004 to D-007, D-010, D-013, D-014, D-018, D-021 to D-028) is unchanged from `main`.
2. **Text.** A script compared each Decision cell in the table at the tip with the proposed text at `3928d38`. D-009, D-012, D-015, D-017, D-019, D-020, D-030, D-031, D-033, D-035 to D-041 and D-043 to D-047 match byte for byte. The rest differ only as the change record says:
   - D-008: "SLH-DSA only (the parameter set SLH-DSA-SHAKE-256s is *agent text*)" becomes "SLH-DSA-SHAKE-256s only", and the label "*Agent text, following D-044:*" goes. The meaning is the same.
   - D-011 and D-025: "The rest of the row stays" / "..." are expanded with the old row's remaining text, unchanged.
   - D-016: "Web is built and tested on the same schedule and released only" becomes "Web is released only". This is the drop proposed on HAG-79 (option detail: "One unmarked agent phrase in D-016 is dropped.").
   - D-029: the approved HAG-51 text, then the addition with its "Adds to the approved D-029:" lead-in removed. The addition text matches exactly.
   - D-032, D-034: the label "*Agent text:*" removed. D-042: "(*agent text*, from research C2)" removed, "after recovery" kept.
3. **Owner quotes.** Every quoted string in the file at the tip either appears in the file at `main` or is new from HAG-79. The HAG-79 answer block (decisions.md:61–63) equals `a` exactly, blank line included; the question (decisions.md:59) equals the bold part of `q`. "purely as a middle manager" and "knowing about contents of the data and for who they serve" (decisions.md:67) are exact substrings of `a`.
4. **Quotes lost.** Five quoted strings from `main` are gone: "classical security only" and "no backend code" (the old D-012 compatibility text, removed by the approved D-012); "The row is edited with exactly this text, under second review and red team" and "All four are recorded as approved." (the waiting-section preamble, which is gone because those rows have now entered); and "...that exercises every public API in strict mode, the only mode (D-034)." (the old D-025 edit instruction, not an owner quote, now merged into the row). All five are gone by design.
5. **No more binding than approved.** The table now binds parts that agents wrote: D-008's parameter set and "registered id, not built"; D-020's H2-1 fallback; D-029's addition; D-032's dev/test sentence; D-034's channel sentence; D-037's residual risks; D-041's limit; D-042's "after recovery"; D-046's chip-mode detail. Each was listed as an agent part in the HAG-79 card description, and the owner approved all 27 after that list. The Why cells still name those parts as agent text, which keeps the record honest.

## Should-fix

1. **The D-003 hold text is out of date at commit time** (decisions.md:67; 0-change.md:6). The follow-up question on HAG-79 was answered at 2026-12-10T01:35:47Z, one minute before the commit (01:36:54Z): "Yes: server blind, phone app shows the data". The option detail was "Matches the 27 rules; we add this sentence and the real-name point to D-003 in plain words." The file still says "Until the owner answers" and "Pending the HAG-79 follow-up" (decisions.md:71). Keeping D-003 out of the table is still right, because the promised sentence and the real-name point are not written yet. But the text should say the answer came in and D-003 now waits only for that added wording. Fix it in this branch or in the D-003 follow-up.
2. **Binding rows point at a limit that does not bind yet.** D-046 (decisions.md:54, Decision cell) and D-033 (decisions.md:41, Why cell) cite "D-003 (4)", but D-003 in the table still has only limits (1) to (3). D-046 states the substance itself ("the app can read its own users' keys and data in that app"), so limit 4 effectively binds through D-046 while D-003 is held. That is consistent with the owner's "Yes" on the follow-up, so no harm results. Still, the dangling reference stays until D-003 enters, so enter D-003 soon. Until then, any doc that relies on D-003 (4) should read D-046.
3. **D-003 (1) in the binding table describes a mode that the binding D-012 removes** (decisions.md:11 against decisions.md:20). "In OIDC compatibility mode the token issuer sees..." now refers to nothing. This is harmless, but it is a contradiction inside the binding table. It goes away when the proposed D-003 enters (limit 1 removed). This is one more reason not to let the D-003 follow-up wait.
4. **Other docs cite the old D-016 "Web is labelled lower assurance".** The approved D-016 no longer says it; the statement now lives in D-032. Places that cite D-016 for it: threat-model.md:231 (T-8, "web is labelled lower assurance | ... D-016") and threat-model.md:484 (M4 row, "Web is labelled lower assurance | ... D-016"). threat-model.md:549 (F-07) says "Web is an MVP platform", which the binding D-016 now contradicts. architecture.md:241 is already right. Add these to the follow-up pass that the change record lists (0-change.md:35), and repoint them to D-032.

## For the D-003 follow-up (not this branch)

- The owner's note says the app should not know "for who they serve". The follow-up option they chose says the app's server knows each user "only by a random per-app ID, never a real name unless the user gives one". Proposed D-003 limit (2), "The app a user signs into knows that user", is broader than that. The "real-name point" promised in the option detail should narrow or explain (2), with owner-approved wording. Also check threat-model.md:187 and :193 ("D-003(2) accepts that the app knows its own user"; B-3 "Learn the person behind `P`... Accepted by D-003(2)"), which lean on the broad reading.

## Nits

1. decisions.md:42 (D-034): removing "*Agent text:*" left a lower-case sentence start: "learns nothing. the proof is tied...". Capitalise "The", as was done in D-032.
2. decisions.md:17 (D-009, Why): "Replaces the D-009 row." was an instruction for the waiting section and reads oddly in the row itself. Consider dropping it. The owner quote before it stays.
3. CLAUDE.md:3 and CLAUDE.md:33 still list Web as a first-SDK platform and require the regression app to "stay green on iOS, Android and Web". This does not conflict, because D-032 allows web builds for development and testing. But with D-016's "built and tested on the same schedule" dropped, the web test requirement now rests on CLAUDE.md alone. Note it in the follow-up pass, so nobody reads D-016 as "no web testing before M4".

## Conflicts checked with no finding

- CLAUDE.md non-negotiables: SLH-DSA only (D-008), no P-256 (D-011), strict mode only (D-034), developer floor (D-045). All agree with the new rows; CLAUDE.md's "(proposed ..., pending owner approval)" markers are stale, as the change record says.
- architecture.md:19, :46, :80, :102, :219, :241–242: agree in substance; they carry "proposed" markers (follow-up).
- The owner's HAG-79 note ("options for developers for their degree of optional transparency"): matches D-040 (unlisted/listed), D-045 and D-046.
- The 0-change.md line-number table (lines 16–55) matches the file at the tip.
