# Reviews of `e0.1-monorepo`

The `body` of each reviewing agent's report, word for word, except that absolute local paths were replaced: the reviewer's worktree path by `<reviewer worktree>`, the local clone path by `<local zaru clone>`, and scratch folders by `<scratch dir>`. Nothing else was changed.

| File | Reviewer | Branch tip reviewed | Verdict |
|---|---|---|---|
| [1-review-a-FAIL.md](1-review-a-FAIL.md) | review A | not stated (it counts 4 branch commits) | FAIL |
| [2-review-b-PASS.md](2-review-b-PASS.md) | review B (build, licences, hygiene) | `7842b55` | PASS |
| [3-red-team-1-FAIL.md](3-red-team-1-FAIL.md) | red team 1 | `7842b55` | FAIL |
| [4-second-review-FAIL.md](4-second-review-FAIL.md) | second review | `ddd40ac` | FAIL |
| [5-red-team-2-FAIL.md](5-red-team-2-FAIL.md) | red team 2 | `ddd40ac` | FAIL |

The fixes for reports 4 and 5 are the commits after `ddd40ac`. They have not been reviewed yet.
