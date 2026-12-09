# Stand-in review records

This folder holds the review reports for branches merged under the stand-in gates of owner decision HAG-7 (2026-12-09), one subfolder per branch, copied word for word from the reviewing agents. Until CI, the regression app and the red-team harness exist, agents' stand-in checks replace those gates, and every merge listed below must be re-checked once the real gates exist.

## Merges to re-check once the real gates exist

| Branch | Merge commit | Date | Paths touched | Reviews | Verdict |
|---|---|---|---|---|---|
| `owner-pack-week1` | `42b4fc1` | 2026-12-09 | `docs/owner-queue.md`, `docs/owner/` (H1, H2, H4, H5, H6) | [1 review](owner-pack-week1/1-review-FAIL.md) FAIL; [2 re-review](owner-pack-week1/2-re-review-FAIL-narrow.md) FAIL (narrow); [3 check](owner-pack-week1/3-check-PASS.md) PASS | PASS on `6073ef0` |
| `research-pairing-kdata` | `22dcd11` | 2026-12-09 | `docs/research/pairing-k-data.md` | [1 review](research-pairing-kdata/1-review-PASS-with-fixes.md) PASS, 5 should-fix; [2 fix check](research-pairing-kdata/2-fix-check.md) PASS | PASS on `e7f0fd9` |
| `e0.1-monorepo` | not merged yet | 2026-12-09 | `CLAUDE.md` (merge-policy bullet), `.github/`, `core/`, `circuits/`, `services/`, `sdk/`, `apps/regression/`, `redteam/`, `infra/`, `docs/` (licence files, `docs/owner-queue.md`, `docs/reviews/`), `tools/`, root `LICENSE`, `README.md`, `.gitignore` | [1 review A](e0.1-monorepo/1-review-a-FAIL.md) FAIL; [2 review B](e0.1-monorepo/2-review-b-PASS.md) PASS; [3 red team 1](e0.1-monorepo/3-red-team-1-FAIL.md) FAIL; [4 second review](e0.1-monorepo/4-second-review-FAIL.md) FAIL; [5 red team 2](e0.1-monorepo/5-red-team-2-FAIL.md) FAIL; [6 E0.1-13 note](e0.1-monorepo/6-owner-answer-E0.1-13.md) change note; [7 check 3](e0.1-monorepo/7-check-3-FAIL-record-fix.md) FAIL (on the record only), with fix note; [8 check 4](e0.1-monorepo/8-check-4-PASS.md) PASS | PASS on `074c9ec` (check 4 reviewed `1fad2e5..074c9ec`) |
| `research-strict-channel-key` | see `git log --merges` on `main` | 2026-12-09 | `docs/research/strict-channel.md`, `docs/reviews/research-strict-channel-key/` | [1 review](research-strict-channel-key/1-review.md) FAIL, 1 blocker, 7 should-fix; [2 fix report](research-strict-channel-key/2-fix-report.md); [3 fix check](research-strict-channel-key/3-fix-check.md) PASS | PASS on `6e57972` (fix check reviewed `ca3803d..6e57972`) |
