# Stand-in review records

This folder holds the review reports for branches merged under the stand-in gates of owner decision HAG-7 (2026-12-09), one subfolder per branch, copied word for word from the reviewing agents. Until CI, the regression app and the red-team harness exist, agents' stand-in checks replace those gates, and every merge listed below must be re-checked once the real gates exist.

## Merges to re-check once the real gates exist

| Branch | Merge commit | Date | Paths touched | Reviews | Verdict |
|---|---|---|---|---|---|
| `owner-pack-week1` | `42b4fc1` | 2026-12-09 | `docs/owner-queue.md`, `docs/owner/` (H1, H2, H4, H5, H6) | [1 review](owner-pack-week1/1-review-FAIL.md) FAIL; [2 re-review](owner-pack-week1/2-re-review-FAIL-narrow.md) FAIL (narrow); [3 check](owner-pack-week1/3-check-PASS.md) PASS | PASS on `6073ef0` |
| `research-pairing-kdata` | `22dcd11` | 2026-12-09 | `docs/research/pairing-k-data.md` | [1 review](research-pairing-kdata/1-review-PASS-with-fixes.md) PASS, 5 should-fix; [2 fix check](research-pairing-kdata/2-fix-check.md) PASS | PASS on `e7f0fd9` |
| `e0.6-threat-model` | not merged yet | 2026-12-09 | `docs/threat-model.md`, `docs/adr/` (0001 to 0077), `docs/owner-queue.md`, `docs/reviews/e0.6-threat-model/` | [1 review](e0.6-threat-model/1-review-FAIL.md) FAIL; [2 fix report](e0.6-threat-model/2-fix-report.md); [3 re-review](e0.6-threat-model/3-re-review-FAIL-narrow.md) FAIL (narrow); [4 fix report 2](e0.6-threat-model/4-fix-report-2.md); [5 red team](e0.6-threat-model/5-red-team-FAIL.md) FAIL; [6 third review](e0.6-threat-model/6-third-review-PASS.md) PASS, 5 should-fix; [7 fix report 3](e0.6-threat-model/7-fix-report-3.md) | Pending a check of fix 3 |
