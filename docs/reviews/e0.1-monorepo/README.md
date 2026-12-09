# Reviews of `e0.1-monorepo`

The `body` of each reviewing agent's report, word for word, except that absolute local paths were replaced: the reviewer's worktree path by `<reviewer worktree>`, the local clone path by `<local zaru clone>`, and scratch folders by `<scratch dir>`. Nothing else was changed.

| File | Reviewer | Branch tip reviewed | Verdict |
|---|---|---|---|
| [1-review-a-FAIL.md](1-review-a-FAIL.md) | review A | not stated (it counts 4 branch commits) | FAIL |
| [2-review-b-PASS.md](2-review-b-PASS.md) | review B (build, licences, hygiene) | `7842b55` | PASS |
| [3-red-team-1-FAIL.md](3-red-team-1-FAIL.md) | red team 1 | `7842b55` | FAIL |
| [4-second-review-FAIL.md](4-second-review-FAIL.md) | second review | `ddd40ac` | FAIL |
| [5-red-team-2-FAIL.md](5-red-team-2-FAIL.md) | red team 2 | `ddd40ac` | FAIL |
| [6-owner-answer-E0.1-13.md](6-owner-answer-E0.1-13.md) | none: change note from the agent that applied E0.1-13 | after `2962ecb` | not a review |
| [7-check-3-FAIL-record-fix.md](7-check-3-FAIL-record-fix.md) | check 3, then the fix note | `ddd40ac..1fad2e5` | FAIL (on the record only) |
| [8-check-4-PASS.md](8-check-4-PASS.md) | check 4 | `074c9ec` (`1fad2e5..074c9ec`) | PASS |

Note 6 and the fix part of note 7 are agents' notes, not reviews. Check 3 reviewed the fixes for reports 4 and 5 and the E0.1-13 change (`ddd40ac..1fad2e5`) and failed them on the record only: E0.1-12 was recorded as unanswered. The fix for that is `074c9ec`; check 4 reviewed it (`1fad2e5..074c9ec`) and passed it.
