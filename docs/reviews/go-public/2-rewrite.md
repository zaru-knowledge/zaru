# Go public 2: history rewrite (HAG-76)

Owner choice on HAG-76: "Rewrite history to remove it, then go public".

## What changed

- Tool: git-filter-repo 2.47.0 (wheel checked against its PyPI SHA-256), run in a fresh mirror clone holding only `main`. Works on this SHA-256 repository.
- Rule: a local absolute path prefix `/Users/<name>/` or `/home/<name>/` becomes `<local>/`. Prefixes that follow a host name or other path text (web addresses) are left alone, so two citation URLs in the research notes stay intact.
- Result: 2 lines changed, in `docs/reviews/e1.1-library-adr/1-review.md` and `4-check-record.md`. 162 commits before and after; `git fsck --full` clean.
- Old `main` tip: `bda11fad824ecfcf0f35c4745eaa37dd496fe2568229e68bb23c8cdae90a9bce`
- New `main` tip (before this file): `463476135aef942368caa580a210b0f0dcaed04bad44617ee0b878fd567e23c6`
- Commit authors and committers: GitHub no-reply address only.

## Re-scan of the rewritten main

- gitleaks 8.30.1 (archive checked against its release checksum), `gitleaks git` over all of `main`: 1 finding, a false positive (rule generic-api-key on the crate name `libcrux-secrets` in the version table of `4-version-audit.md`).
- Regex over every diff and commit message: 0 local paths (the 2 remaining `/home/` matches are the public web addresses above); 0 GitHub, AWS, Slack, Google or private-key token patterns; emails are no-reply, `example.invalid` and two public government export-control addresses.

## Old to new commit ids

The 51 commits from `8a27885` on get new ids; apart from the two lines above, their content is unchanged. Commits before `8a27885` keep their ids.

| Old | New |
|---|---|
| `02eade97a0a6` | `7d615d9f1234` |
| `08519fbcedfa` | `665a2a0f2460` |
| `0e0f22f4c26a` | `9fb08202c142` |
| `0f4ad4c7d88b` | `4838810a610b` |
| `1441a077df3a` | `1fe6990c3ff1` |
| `17c437fc8213` | `67bacab2e328` |
| `1e0e5872b296` | `725d2cec43f5` |
| `259f2f1a5aeb` | `4ecee3f16772` |
| `2601aac5081b` | `5fd5053fd82c` |
| `3191d318fec8` | `adae9dfce19b` |
| `31c964f84722` | `e9f440343d4a` |
| `33e4c70d7b55` | `87352e234994` |
| `385d63876b89` | `bf688cf0eafa` |
| `3c77dc52ff64` | `3f80e4faea68` |
| `41be9cc85b61` | `5d30b9f98f33` |
| `422a70b6bc41` | `355b51a37377` |
| `4d4050c0dfb7` | `48156e1b0b7c` |
| `4f69a31928ee` | `2582b03ee744` |
| `508506d2989e` | `ff077f5efb4f` |
| `5b7345159ac2` | `006293cdcdb0` |
| `72d0dc5c3fad` | `93c83a5437d5` |
| `7775e12f95d6` | `8ab2954f6e45` |
| `7a1349b54ccb` | `ee705dda0fac` |
| `7ffa769c51bc` | `7848a2d346e5` |
| `82c12031885f` | `ebf8d0af0f75` |
| `847ed9bf1961` | `3c04c5edde87` |
| `86fe5d8fe134` | `45554cf1c5ea` |
| `8a278859cd6f` | `eeebffeb9593` |
| `8d90b475d837` | `babfddb3dc66` |
| `95ab28605ade` | `29793f6af4d0` |
| `96ba6fe74da7` | `0d5fc69bf476` |
| `971c494fb862` | `0fc7e7349aaf` |
| `a381b6be5579` | `94bd2c8e1969` |
| `a84b817c72dd` | `1dbba72cc5cd` |
| `ad3ba1264c95` | `36dbeeb92d3c` |
| `b06ed1891581` | `f89504f731ea` |
| `b4ae6df750dd` | `f7ffaf4fead5` |
| `bad021199c54` | `2b43c2d64a60` |
| `bda11fad824e` | `463476135aef` |
| `c4ee01c2d0c1` | `f9a97eda8db5` |
| `c5ab7f374186` | `cddc4fe3bc2c` |
| `c7a2add5e834` | `92408af198df` |
| `c873c7d13daa` | `96343c9ad98e` |
| `cb722e5def00` | `4c5370c42fb4` |
| `cc515e46785e` | `ff174dae28cc` |
| `d3e46a181947` | `cd31eba7fd77` |
| `e02fffa81cf8` | `1c7777fba339` |
| `ec5b64c6ba3c` | `aa509fcdb31f` |
| `ef8ac46f7f52` | `e7e8b7690a9e` |
| `f26fd01abda3` | `de3e83b5c00b` |
| `fd21865fae7f` | `731a90356202` |

## Docs that cite old commit ids

These files cite ids that the rewrite changed. They are left as written; resolve an old id with the table above.

- `docs/research/availability-rollback.md`: `a381b6be5579`
- `docs/research/one-time-keys.md`: `a381b6be5579`
- `docs/reviews/docs-sync-1/0-change.md`: `a84b817`, `cb722e5`
- `docs/reviews/docs-sync-1/1-redteam.md`: `a84b817`, `cb722e5`
- `docs/reviews/docs-sync-1/1-review.md`: `a84b817`, `cb722e5`
- `docs/reviews/docs-sync-1/2-fix-report.md`: `02eade9`, `7a1349b`
- `docs/reviews/docs-sync-1/3-check.md`: `7775e12`, `a84b817`, `c5ab7f3`, `cb722e5`
- `docs/reviews/e0.2-ci/10-check.md`: `1441a07`, `259f2f1`, `31c964f`, `3c77dc5`, `ec5b64c`
- `docs/reviews/e0.2-ci/3-fix-report.md`: `17c437f`
- `docs/reviews/e0.2-ci/4-check.md`: `d3e46a1`
- `docs/reviews/e0.2-ci/5-fix-report.md`: `cc515e4`, `ec5b64c`
- `docs/reviews/e0.2-ci/6-check.md`: `bad0211`, `c873c7d`, `cc515e4`, `fd21865`
- `docs/reviews/e0.2-ci/7-fix-report.md`: `96ba6fe`, `e02fffa`, `ec5b64c`
- `docs/reviews/e0.2-ci/8-check.md`: `33e4c70`, `508506d`, `96ba6fe`, `e02fffa`, `ef8ac46`
- `docs/reviews/e0.2-ci/9-fix-report.md`: `1441a07`, `3c77dc5`, `ec5b64c`
- `docs/reviews/e1.1-library-adr/2-fix-report.md`: `8a27885`
- `docs/reviews/e1.1-library-adr/2-redteam-record.md`: `4f69a31`, `86fe5d8`, `ad3ba12`
- `docs/reviews/e1.1-library-adr/2-review-record.md`: `4f69a31`, `86fe5d8`, `ad3ba12`
- `docs/reviews/e1.1-library-adr/3-check.md`: `3191d31`, `422a70b`
- `docs/reviews/e1.1-library-adr/3-fix-record.md`: `0e0f22f`, `385d638`, `ad3ba12`, `c7a2add`
- `docs/reviews/e1.1-library-adr/4-check-record.md`: `0e0f22f`, `385d638`, `847ed9b`, `ad3ba12`, `b4ae6df`, `c7a2add`
- `docs/reviews/e1.1-library-adr/4-version-audit.md`: `3191d31`
- `docs/reviews/e1.1-library-adr/5-record-report.md`: `17c437f`, `4f69a31`, `95ab286`
- `docs/reviews/research-availability-rollback/1-review.md`: `4d4050c`, `a381b6be5579`
- `docs/reviews/research-one-time-keys/1-review.md`: `08519fb`, `a381b6b`

## Status

Pushed to a recreated repo. On HAG-76 the owner chose to delete and recreate the GitHub repo `zaru-knowledge/zaru` with the clean history. The old repo, with merged pull request #1 and its read-only ref `refs/pull/1/head` at the old commit `259f2f1`, was deleted. A new SHA-256 repo of the same name was created with the recorded settings, and only the rewritten `main` (tip `86d9df7`, plus this status commit) was pushed to it. Branch `e0.2-ci` and pull request #1 were not carried over.
