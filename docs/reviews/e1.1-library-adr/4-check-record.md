# Check of fix 1 of the ADR-0079 approval record (E1.1)

- **Branch checked:** `e1.1-record-approvals`, tip `b4ae6df`. Fix diff `ad3ba12..b4ae6df` without the review-file merges (`385d638`, `0e0f22f` via `847ed9b`): content commit `c7a2add`, map commit `b4ae6df` ([3-fix-record.md](3-fix-record.md)).
- **Findings checked against:** [2-review-record.md](2-review-record.md) (S1 to S3, N1, N2) and [2-redteam-record.md](2-redteam-record.md) (B1, S1 to S4, N1 to N5).
- **Date:** 2026-12-09. **Checker:** an independent check temp. Review only; nothing was changed apart from this file.

## Verdict: PASS

Every finding is resolved where the map says. The red team blocker B1 is fixed: the binding text now matches the owner's second answer on HAG-74. The owner quotes match the hive cards character for character (script below). No blocker. Two nits, neither blocking.

## Red team B1, checked point by point

| Requirement | Where (ADR-0079 at `b4ae6df`) | Result |
|---|---|---|
| A release may skip the 14-day wait only for an advisory in RustSec or GitHub's reviewed database | Line 267 (Release age): "A release may skip the wait only to fix a flaw confirmed by an independently reviewed advisory: RustSec, or GitHub's reviewed advisory database." Repeated at 387 and 393; OQ E1.1-9 Applied (1773) and E1.1-11 Applied (1819) | Met |
| A maintainer-only (repository) advisory does not count; such a case goes to the owner | Line 267: "A flaw posted only by the library's own maintainer (a GitHub repository advisory not in the reviewed database) does not count … such a case goes to the owner." | Met |
| Repository advisories can only block | Line 262 (CI scan): "A hit in this scan blocks or flags a version; it never allows one to skip the 14-day wait"; line 393: "it can block a version, never let one skip the wait" | Met |
| `block-buffer 0.12.2` named as the owner's one-off | Line 54 ("named one-off owner exception to E1.1-9 (card HAG-74 …), because GHSA-5pq6-3fh2-3h7f is a maintainer-only advisory"); line 267 ("a named one-off, not a precedent"); line 392; OQ E1.1-1 Applied, E1.1-11 | Met |
| The age check uses GitHub's clock | Line 267: "less than 14 days before GitHub's own clock (the CI run time, or the merge time), never the commit date"; Consequences line 405; OQ 1773, 1819 | Met |
| "Stricter, never looser" overclaim corrected | `5-record-report.md` line 84: italic correction, original sentence kept | Met |

No remaining text in ADR-0079 or `owner-queue.md` lets a GitHub repository advisory justify skipping the wait (grep for "security exception", "GitHub advisor", "commit date", "stricter").

## Owner quotes, checked by script

A Python script loaded `<local>/HarnessAgents/hive/tasks.json`, took `q`, `a`, `chosen`, `options`, `askedAt` and `answeredAt` from cards HAG-74 (both questions) and HAG-70 (question 3, E0.6-39), rebuilt each as a Markdown quote block (`> ` per line, `>` for blank lines; indented by two spaces for owner-queue entries) and counted exact matches in the files at `b4ae6df`.

| Text | ADR-0079 | `owner-queue.md` |
|---|---|---|
| HAG-74 Q2 question (four points, with the card's backticks in "GitHub`s" and "library`s" kept as stored) | 1 exact | 1 exact (E1.1-11) |
| HAG-74 Q2 answer "Yes; allow block-buffer 0.12.2 as a one-off" | 1 exact | 1 exact (E1.1-11) |
| HAG-74 Q1 question | 1 exact | 1 exact (E1.1-1) |
| HAG-74 Q1 answer ("Approve all 10" + note) | 1 exact | 10 exact (one per entry) |
| HAG-70 E0.6-39 question | not quoted (status line paraphrases, labelled) | 1 exact (E0.6-39 Answered) |
| HAG-70 E0.6-39 answer "No" | not quoted | 1 exact |

- Chosen options match: HAG-74 Q2 `chosen` [0] = "Yes; allow block-buffer 0.12.2 as a one-off" (the recommended option); HAG-70 E0.6-39 `chosen` [0] = "No".
- Every option label and detail of both questions appears in quotes, exactly, where the record lists the options (ADR "Owner answer" and OQ E1.1-11 for HAG-74 Q2; OQ E0.6-39 for HAG-70).
- Times match: asked 2026-12-09T21:42:48.776Z, answered 21:50:54.868Z (HAG-74 Q2); answered 21:06:30.264Z (E0.6-39).

## Every other finding

| Finding | Result |
|---|---|
| Red team S1 / review S1: E0.6-39 called open | Fixed. ADR status line records "No" (HAG-70, 21:06:30Z) with the card's reason; OQ intro updated; entry moved unchanged to Answered except "Why it was open" and the Answer block; `5-record-report.md` line 19 correction |
| Red team S2 / review S2: "latest" an agent reading | Fixed. Owner-confirmed by HAG-74 Q2 point 1; ADR 267 and 392 say so |
| Red team S3: commit-date timing | Fixed (see B1 table) |
| Review S3: new CI scope as rules | Fixed. Line 262 and 405: only cargo-deny and cargo-audit are approved (HAG-73); any other tool for the scan or age check is chosen with the owner in E0.2. The age check itself is owner-confirmed (point 4) |
| Red team S4 / review N1: "every other version 14 days old" | Fixed. Line 54 names the six libcrux crates released 2026-12-09, and calls the lock targets a snapshot for the 2026-12-23 re-check |
| Red team N1: partial quote | Fixed. "Verify all 10 are valid and necessary." in full (ADR 395, OQ E1.1-5) |
| Red team N2: "condition" | Fixed. "the owner's note" in ADR 37, 245, 391 and OQ E1.1-1 |
| Red team N3: no patched version in the GHSA | Fixed. ADR 235 Fixed column |
| Red team N4: lock-only downgrades | Fixed. Line 54 names `pin-project-lite` and `serde`/`serde_core`/`serde_derive` |
| Red team N5: stale E1.1-10 wording | Fixed. CT harness bullet states the answer |
| Review N2: question corrections handled two ways | Fixed. E1.1-1 and E1.1-7 both keep the asked text with an inline correction marker |

The status line is unchanged and still matches the `docs/adr/README.md` log row (line 118). The fix touches only the six files listed in `3-fix-record.md`; no `decisions.md`, `CLAUDE.md`, `.github/protected-paths` or non-doc path.

## Nits (not blocking)

- **N1.** `5-record-report.md` change-map rows at lines 38 ("`block-buffer 0.12.2` (security exception)") and 55 ("a RustSec or GitHub advisory counts as a security fix") still describe the pre-fix wording. They are a historical map of commit `ad3ba12`, and item 3 of the same file carries the correction, so nothing binding is wrong. A pointer to the correction on those rows would help a later reader.
- **N2.** ADR line 262 says a scan hit "blocks or flags" a version. "Flags" could be read as a warning only. It never loosens the rule, and the owner's point 2 does not ask the scan to block, so it is within the answer; E0.2 should say which hits block.

## Threat note

The attack this branch had to close: a hijacked maintainer account publishes a bad release plus its own repository advisory, so the release skips the 14-day wait. The binding text now refuses that path (independently reviewed advisories only), the CI scan of repository advisories can only hold a version back, and the age check runs on GitHub's clock, which a committer cannot backdate. The single exception, `block-buffer 0.12.2`, is the owner's named one-off and is written as not a precedent.
