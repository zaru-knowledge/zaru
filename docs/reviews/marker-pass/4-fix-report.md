# Marker pass: fix report 4

- **Pull request:** #5, branch `marker-pass`. Fixes [check 3](3-check.md) C-1, on `3dcc694`.
- **Task:** fix `owner-queue.md:17`, and find every other statement in the repo that E0.6-26 part (c) (F-26 (c) in the threat model) is open.

## Grep used (rerun it from the repo root)

```sh
git grep -n -i -E '\(c\).*(stays? open|still open|remains? open|stay open|is still)|(stays? open|still open).*\(c\)' -- .
```

As a cross-check, every line that names `E0.6-26` or `F-26` together with "open", "pending" or "unanswer" was also read:

```sh
git grep -n -i -E 'F-26|E0\.6-26' -- . ':!docs/reviews' | grep -i -E 'open|pending|unanswer'
```

The cross-check adds only lines about part (b) (hash lengths: `architecture.md:43`, ADR-0031:19 and :45, `decisions.md:69`) and the F-26 finding row (`threat-model.md:585`), which describes the conflict, not its status. None says (c) is open.

## Every hit and its fix

| Hit | What it said | Fix |
|---|---|---|
| `docs/owner-queue.md:17` | "E0.6-26 has answers for parts (a) and (b) and stays open for (c) and (d)." | Now: "part (c) was settled on 2026-12-10 when D-003 was approved on HAG-79, and the entry stays open for (d)." |
| `docs/threat-model.md:532` | "Parts (c) and (d) of F-26 stay open." | Now: "Part (c) of F-26 was settled on 2026-12-10 when D-003 was approved on HAG-79; part (d) stays open." |
| `docs/threat-model.md:623` (F-26 row of "Owner answers") | "(c) and (d) stay open" | Now: "(c) settled on 2026-12-10 when D-003 was approved on HAG-79; (d) stays open" |
| `docs/adr/0051-bans-belong-to-the-app-only.md:33` (accepted ADR) | "Entry E0.6-26 (c) … stays open" | Accepted text kept; dated note appended: "*Note: (c) settled 2026-12-10 when D-003 was approved on HAG-79.*" |
| `docs/adr/0071-delete-levels-chosen-by-the-developer.md:65` (accepted ADR) | "Parts (c) and (d) of E0.6-26 stay open." | Accepted text kept; the same dated note appended |
| `docs/owner-queue.md:19`, `:130`, `:131`, `:1063` | Already fixed in fix 2 | No hit now except through the words kept for (d) |
| `docs/reviews/docs-sync-1/0-change.md:80`, `docs/reviews/e0.6-threat-model/4-fix-report-2.md:47`, `docs/reviews/e0.6-threat-model/7-fix-report-3.md:64` | Dated review records, true when written | Left as history, not edited |
| `docs/reviews/marker-pass/1-review.md`, `1-redteam.md`, `2-fix-report.md`, `3-check.md` | Findings about this very issue | Left as history |

## What the grep still prints, and why

After the fix the first grep still matches the five lines above. Each now says (c) is settled: the owner-queue and threat-model lines match only because "stays open" now refers to (d), and the two ADR lines keep their accepted text with the dated note after it. Every other match is under `docs/reviews/`.

## Checks

- `tools/spdx_headers.py` passes.
- No absolute local path in the diff. No owner quote edited.
