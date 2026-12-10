# Marker pass: check 5 (fix 4 against check 3)

- **Pull request:** #5, branch `marker-pass`, tip `30f87c4`. Diff checked: `3dcc694..30f87c4`, against [3-check.md](3-check.md) as mapped in [4-fix-report.md](4-fix-report.md).
- **Verdict: PASS.** C-1 is fixed, the non-blocking ADR note is taken up, and no live doc still says E0.6-26 part (c) (F-26 (c) in the threat model) is open. Only dated review records under `docs/reviews/` still say so, as history.

## Fix items

| Item | Result | Where |
|---|---|---|
| Check 3 C-1 | PASS | `docs/owner-queue.md:17` now says "part (c) was settled on 2026-12-10 when D-003 was approved on HAG-79, and the entry stays open for (d)". It agrees with `:19`, `:130`, `:131` and `:1063`. |
| Threat model, section 9 intro | PASS | `docs/threat-model.md:532`: "Part (c) of F-26 was settled on 2026-12-10 when D-003 was approved on HAG-79; part (d) stays open." |
| Threat model, F-26 row of "Owner answers" | PASS | `docs/threat-model.md:623`: "(c) settled on 2026-12-10 when D-003 was approved on HAG-79; (d) stays open". The owner quotes in the row are unchanged. |
| Check 3 note: ADR-0051 | PASS | `docs/adr/0051-bans-belong-to-the-app-only.md:33`: accepted text kept, dated note "*Note: (c) settled 2026-12-10 when D-003 was approved on HAG-79.*" appended. |
| ADR-0071 | PASS | `docs/adr/0071-delete-levels-chosen-by-the-developer.md:65`: accepted text kept, the same dated note appended. |
| Diff matches the fix report | PASS | `git diff --stat 3dcc694..30f87c4` touches exactly the five files the report lists, with only the lines it names. |

## Greps rerun at `30f87c4`

1. The fix report's first grep (`\(c\).*(stays? open|still open|...)`) matches, outside `docs/reviews/`, only `owner-queue.md:17`, `threat-model.md:532`, `threat-model.md:623`, ADR-0051:33 and ADR-0071:65. Each now says (c) is settled; "stays open" refers to (d) or sits in accepted ADR text followed by the dated note.
2. The cross-check grep (`F-26|E0\.6-26` with open, pending or unanswer, outside `docs/reviews/`) adds only part (b) lines (`architecture.md:43`, ADR-0031:19 and :45, `decisions.md:69`) and the F-17 row (`threat-model.md:564`). None is about (c).
3. A wider grep of my own (`open for (c)`, `(c) and (d)`, `part(s) (c)`, `(c) is/remains open|pending|unanswered`, `E0.6-26 (c)`, `F-26 (c)`, outside `docs/reviews/`) adds `owner-queue.md:19` and `:1063` (both say settled) and `owner-queue.md:38`, which is the entry's original recommendation ("a1, b1, c1 and d1"), not a status. The entry's question and options (`owner-queue.md:21` to `:36`) are the dated question and say nothing about status.

Matches under `docs/reviews/` (`docs-sync-1/0-change.md:80`, `e0.6-threat-model/4-fix-report-2.md:47`, `e0.6-threat-model/7-fix-report-3.md:64`, and this pass's `1-review.md`, `1-redteam.md`, `2-fix-report.md`, `3-check.md`, `4-fix-report.md`) are dated records and are left as history.

## Hygiene

- No absolute local path or account name on any added line of `3dcc694..30f87c4`.
- No owner quote edited.
- `tools/spdx_headers.py` exits 0.
