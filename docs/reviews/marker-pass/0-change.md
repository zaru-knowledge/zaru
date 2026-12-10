# Marker pass: change record

- **Branch:** `marker-pass`, from `main` `21b1845` (approval batch 1 merged, PR #3). Pushed for a pull request; not merged.
- **Task:** hive work `zaru-marker-pass`. D-001 to D-047 now bind, so the markers that said a row was proposed or pending owner approval come out. Meaning is unchanged.
- **Files:** `CLAUDE.md`, `docs/architecture.md`, `docs/product.md`, `docs/threat-model.md`, `docs/owner-queue.md`, `docs/implementation-plan.md` (it carried the same markers) and ADR-0030 to ADR-0037.
- **ADR-0030 to ADR-0037 stay Proposed.** Under D-029 they are accepted after consultant review. A script confirms each Decision section still matches `architecture.md` word for word.

## How

1. **Explanatory sentences rewritten.** These said proposed rows did not bind yet:
   - `CLAUDE.md:14`: now says a row binds once it is in the table, and that a doc citing a row not in the table means stop and ask.
   - `architecture.md:5`, `product.md:5`, `threat-model.md:37`: now "Batch 1 of `decisions.md` was approved on hive card HAG-79 (2026-12-10) and is in its table, so every D-entry cited here binds."
   - `implementation-plan.md:7` and `:88`: same meaning.
   - Line 7 of each of ADR-0030 to ADR-0037: the sentence about *(proposed D-0xx)* is removed.
   - ADR-0030's limit-(4) bullet and ADR-0031's signature bullet: now say the rows were approved on HAG-79.
   - ADR-0034: "which the batch removes" now reads "now removed".
2. **Markers removed by script:** "proposed D-0xx" became "D-0xx", "Proposed D-0xx" (table cells) became "D-0xx", and ", pending owner approval" was dropped.
3. **"*Agent text, following proposed D-044:*" labels removed** in `CLAUDE.md`, `architecture.md`, ADR-0031 and the threat model, matching the approved D-008 in `decisions.md`, which carries no label.
4. **`owner-queue.md` keeps its history:** each answer's "Effect" line that named a proposed row now names the row with "(docs sync 1; approved on HAG-79)".
5. **Left as is, because they are not markers:** "Proposed" as an ADR status; stop condition 3's "any proposed change to `docs/decisions.md`"; historical owner-queue text (quoted questions and options, "ADR-0030 to ADR-0037 stay Proposed until…", library and safe-list proposals).

## Every changed line

Word-level differences, old against new; line counts are unchanged.

| Line | Change |
|---|---|
