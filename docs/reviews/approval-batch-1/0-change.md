# Approval batch 1: change record

- **Branch:** `approval-batch-1`, from `main` `3928d38`. Pushed for a pull request; not merged.
- **Task:** hive work `zaru-approval-batch-1`: write the rows the owner approved on hive card HAG-79 into the binding table of `docs/decisions.md`.
- **Owner answer:** HAG-79, `chosen` [0], 2026-12-10T01:34:43Z, quoted word for word in `decisions.md` (section "Batch 1: approved, and one row still waiting"). Answer: "Approve all 27", with a note on the "middle manager" principle.
- **D-003, after a follow-up:** the note could be read against limit (4), so HAG-79 asked whether "middle manager" meant the app's server only. The owner chose "Yes: server blind, phone app shows the data" (2026-12-10T01:35:47Z). The option said "we add this sentence and the real-name point to D-003 in plain words", so D-003 enters with two plain sentences added: the server is blind and knows only a random per-app ID, never a real name unless the user gives one; the phone app unlocks the data to show it.
- **Review class:** `decisions.md` is a protected path: second review and red team.

## Rows entered (table line numbers)

| Row | What changed | Line |
|---|---|---|
| D-003 | Limit (1) removed; "by the app" in (3); limit (4) added; plus the plain-words sentences from the HAG-79 follow-up | 11 |
| D-008 | SLH-DSA-SHAKE-256s the only signature, witnesses too; ML-DSA-87 registered id only | 16 |
| D-009 | Approved text from HAG-58 | 17 |
| D-011 | No hardware P-256 keys, even as an extra layer; the rest of the row kept | 19 |
| D-012 | Removed; strict mode defined in D-034 | 20 |
| D-015 | No data export; new kit after each data-key renewal | 23 |
| D-016 | iOS and Android in the MVP; web only with signed bundles at M4. Dropped the unlabelled phrase "Web is built and tested on the same schedule", as HAG-79 proposed | 24 |
| D-017 | The Why column now points to D-034 | 25 |
| D-019 | Key-change marks, listed backend keys (record only), SLH-DSA witnesses, vault fingerprint at M4 | 27 |
| D-020 | KMS that supports SLH-DSA; H2-1 until then | 28 |
| D-025 | The regression app covers strict mode, the only mode | 33 |
| D-029 | Approved HAG-51 text plus the HAG-79-approved addition, in one row | 37 |
| D-030, D-031 | Approved HAG-51 text | 38, 39 |
| D-032 | The changed text (no web release before signed bundles) replaces the HAG-51 text | 40 |
| D-033 to D-047 | New rows | 41–55 |

## Mechanics (no change of meaning)

- Rows were moved by script from the proposed tables at `3928d38`. Each row's Why column keeps its old reason (changed rows) and its full sources, and ends with "Approved on HAG-79".
- The "*agent text*" labels inside Decision cells are removed, because the owner has now approved those parts. The Why column still names them. D-008's "(the parameter set SLH-DSA-SHAKE-256s is *agent text*)" becomes "Log witnesses also sign with SLH-DSA-SHAKE-256s only." D-042's "(*agent text*, from research C2)" is removed and its "after recovery" kept.
- The "Approved by the owner, waiting to enter the table" and "Proposed" sections are replaced by one section, "Batch 1: approved". It quotes HAG-79 and its follow-up.
- Check: no owner quote from the old file was lost, apart from the D-012 compatibility text removed by the approved D-012, and the HAG-58 and HAG-51 option quotes that described the old waiting section.

## Follow-ups, not in this branch

- `CLAUDE.md`, `architecture.md`, `product.md`, the threat model and ADR-0030 to 0037 still say "(proposed D-0xx)" or "(proposed D-0xx, pending owner approval)". Once this merges, a pass should drop those markers. Under D-029, ADR-0030 to ADR-0037 can then be accepted after consultant review.
