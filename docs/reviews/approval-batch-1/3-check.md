# Approval batch 1: check 1 of fix 1

- **Branch:** `approval-batch-1` (PR #3), tip `5643771`, diff `3ee5839..5643771`.
- **Owner words read from:** the hive tasks.json, card HAG-79 `humanQA` (`q`, `a`, `chosen`, option text), by script.

## Verdict: PASS

D-003 is the earlier proposed text plus only the plain sentences the owner's follow-up answer promised. Every finding in `1-review.md` and `1-redteam.md` is fixed as `2-fix-report.md` maps it. Two nits, neither blocking.

## (a) D-003 (`docs/decisions.md:11`)

- **Owner answer.** HAG-79 question 4: `chosen` [0], `a` "Yes: server blind, phone app shows the data", answered 2026-12-10T01:35:47Z. Option detail: "Matches the 27 rules; we add this sentence and the real-name point to D-003 in plain words."
- **Decision cell.** A script checked that the new cell starts with the proposed cell at `3ee5839` (`decisions.md:71` there), byte for byte. The only text added after it: "In plain words: the app's server is blind. It stores and passes only locked data, and knows each user only by a random per-app ID, never a real name unless the user gives one. The app's code on the phone unlocks the data to show it to the user." That is "server blind" (the owner's words), the question's server sentence (the real-name point) and the question's phone sentence. Nothing else is added.
- **Why cell.** It contains the proposed Why cell unchanged, minus "Pending the HAG-79 follow-up.", then "Approved on HAG-79 (\"Approve all 27\", 2026-12-10T01:34:43Z)" and the follow-up's answer, timestamp and option detail. All quoted strings match the card exactly.
- **Section text** (`decisions.md:67`). The follow-up question it quotes matches `q` word for word: the bold heading is left out and the two paragraphs are joined with a space. "Yes: server blind, phone app shows the data" is exact. The HAG-79 answer block (`decisions.md:61`–`63`) still equals `a` byte for byte.
- **Rest of the diff in `decisions.md`.** Only D-003, D-009 and D-034 changed, plus the section heading and text. No other row changed.

## (b) Findings against the fix report

| Finding | Status | Where |
|---|---|---|
| Review S1 and red team 1: the D-003 hold text was stale | Fixed: the section records the answer; the "D-003 waits" text and the pending row are gone | `decisions.md:65`, `:67` |
| Red team 2: D-046 and D-033 cite D-003 (4), which did not bind | Fixed: D-003 (4) now binds | `decisions.md:11`, `:41`, `:54` |
| Review S2 and red team 3: binding D-003 (1) described compatibility mode | Fixed: "*Removed with compatibility mode.*" | `decisions.md:11` |
| Red team, D-003 follow-up: the real-name point | Fixed: the sentence is in D-003. Limit (2) stays as approved. `threat-model.md:187`, `:193` are left for the marker pass, as the red team scoped it ("not this branch") | `decisions.md:11` |
| Red team 4: the threat model cited the old D-016 for "lower assurance" | Fixed: T-8 cites D-032; the M4 row adds D-032; F-07 keeps its history with a note. No other "lower assurance" citation of D-016 is left in `threat-model.md` or `architecture.md` (grep) | `threat-model.md:231`, `:484`, `:549` |
| Both nit 1: lower-case "the" in D-034 | Fixed | `decisions.md:42` |
| Review nit 2: D-034 "as it stands" | Fixed: "as it stood at `3928d38`" | `decisions.md:42` |
| Red team nit 2: D-009 "Replaces the D-009 row." | Fixed: dropped; the owner quote stays | `decisions.md:17` |
| Red team nit 3: the web test requirement rested on `CLAUDE.md` alone | Fixed with the approved words: D-016 (web released only with signed bundles, M4) and D-032 (development and test builds before then) | `CLAUDE.md:3`, `:33` |

Other checks:
- `0-change.md`: every row line number in its table matches `decisions.md` at the tip (script). Its D-003 entry and follow-up text match the change.
- No absolute local path, machine name or secret in the diff (grep).

## Nits

1. `decisions.md:11`, Why cell: the old reason "Standard OIDC and relying-party semantics make these unavoidable. Owner accepted them on 2026-12-08." now reads "made limits (1) to (3) unavoidable; owner accepted them on 2026-12-08." Other changed rows keep their old reason word for word. The meaning is the same, and the change is needed because limit (1) is gone.
2. `decisions.md:67`: the quoted follow-up question joins two paragraphs without saying so. The words are exact.
