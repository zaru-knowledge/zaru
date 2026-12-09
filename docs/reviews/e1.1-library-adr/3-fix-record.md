# Fix 1 of the ADR-0079 approval record (E1.1)

- **Branch:** `e1.1-record-approvals`. Base `ad3ba12`; merged `385d638` (second review) and `0e0f22f` (red team); fixes in `c7a2add`.
- **Date:** 2026-12-09. Docs only.
- **Findings fixed:** [2-review-record.md](2-review-record.md) (S1 to S3, N1, N2) and [2-redteam-record.md](2-redteam-record.md) (B1, S1 to S4, N1 to N5).
- **Owner answers applied** (read from the hive `tasks.json` and compared by script, character for character, with every quote block):
  - Card HAG-74, second question (asked 2026-12-09T21:42:48.776Z, answered 21:50:54.868Z): "Yes; allow block-buffer 0.12.2 as a one-off". It confirms the four points the card listed: "latest" is the newest release at least 14 days old; only an independently reviewed advisory (RustSec or GitHub's reviewed database) lets a release skip the wait, and a maintainer-only advisory does not; `block-buffer 0.12.2` is a named one-off exception; a build check blocks releases that are too young, timed by GitHub's own clock.
  - Card HAG-70, E0.6-39: "No" (2026-12-09T21:06:30.264Z).

Line numbers are in the files at `c7a2add`. "ADR" = `docs/adr/0079-crypto-library-selection.md`; "OQ" = `docs/owner-queue.md`.

## Map

| Finding | Fixed where | What changed |
|---|---|---|
| Red team **B1**: the security exception trusted a maintainer's own advisory | ADR 267 (Release age), 262 (CI scan), 392-393 ("How it is applied"); OQ 1773 (E1.1-9 Applied), 1795 (new E1.1-11); `5-record-report.md` 84 (italic correction) | Only RustSec or GitHub's reviewed database lets a release skip the wait. A maintainer-only advisory goes to the owner. Repository advisories stay in the CI scan, where they can only block a version. The "stricter, never looser" claim is corrected, with the original sentence kept. |
| Red team **S1** / review **S1**: E0.6-39 called open | ADR 3 (status line); OQ 17 (intro), 1451 (entry moved to Answered, after E0.6-36); `5-record-report.md` 19 (italic correction) | The status line records the "No" answer on HAG-70. The entry has the card's question, options and answer word for word. |
| Red team **S2** / review **S2**: "latest" was an agent reading | ADR 267, 374-387 ("Owner answer", second question word for word), 392; OQ 1795 | The owner confirmed "latest" = newest release at least 14 days old. The record now says it is owner-confirmed. |
| Red team **S3**: age check timed by the commit date | ADR 267, 405 (Consequences); OQ 1773, 1795 | The check uses GitHub's clock (CI run or merge time), never the commit date. |
| Review **S3**: new CI scope written as rules | ADR 262, 405 | The age check is owner-confirmed (HAG-74, point 4). Only cargo-deny and cargo-audit are approved tools (HAG-73), so any other tool for the advisory scan or the age check is chosen with the owner in E0.2. |
| Red team **S4** / review **N1**: "every other version … at least 14 days old" was false for the libcrux set | ADR 54 | Names the six libcrux crates released 2026-12-09 and pinned only from 2026-12-23. Says the lock targets are a 2026-12-09 snapshot that the 2026-12-23 re-check updates (for example `rand 0.10.5`). |
| Red team **N1**: "verify ... necessary" quote | ADR 395; OQ 1696 | Now the whole sentence: "Verify all 10 are valid and necessary." |
| Red team **N2**: "condition" is not the owner's word | ADR 37, 245, 391; OQ 1618 | Changed to "the owner's note". |
| Red team **N3**: no patched version in GHSA-5pq6-3fh2-3h7f | ADR 235 | Fixed column: the range ends at 0.12.1 and names no patched version; 0.12.2 marks `get_pos` `unsafe` (CHANGELOG #1631); a maintainer's repository advisory, not in the reviewed database. |
| Red team **N4**: lock-only downgrades not named | ADR 54 | Names `pin-project-lite` 0.2.19 → 0.2.6 and `serde`/`serde_core`/`serde_derive` 1.0.230 → 1.0.228, citing the audit's lock-only table. |
| Red team **N5**: stale E1.1-10 wording | ADR 269 | States the answer: 64-bit ARM release builds only, x86_64 in debug builds; 32-bit ARM is out of scope. |
| Review **N2**: question corrections treated two ways | ADR 291, 293, 326 | E1.1-7 is back to the text as asked ("text-table library"). Both corrections are inline markers now, the same as in the owner queue. |
| `block-buffer 0.12.2` status (follows from B1) | ADR 54, 267; OQ 1618, 1795 | Now "named one-off owner exception (HAG-74)", not the security exception. |
| Date line | ADR 4 | Notes this revision. |
| Threat note | ADR 412 | Names the hijacked-maintainer advisory path and says that E1.1-9 refuses it. |

## Not changed

- The status stays "Accepted (owner 2026-12-09); KEM pins wait on H4-2". The `docs/adr/README.md` log row still matches it.
- E0.6-37 and E0.6-38 stay listed as Open in `owner-queue.md`. Their HAG-70 answers are recorded by other branches.
- The owner-queue intro calls the HAG-74 second answer entry E1.1-11. No other doc, decision or non-doc path is touched.

## Threat note

The risk in this branch was an agent reading made binding by Accepted status: under it, a hijacked maintainer account could skip the release wait by posting its own advisory. The binding text now says only what the owner confirmed. The exception needs an independent reviewer, and the age check runs on a clock the committer cannot set. The one exception, `block-buffer 0.12.2`, is named by the owner and is not a precedent.
