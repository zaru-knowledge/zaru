# Docs sync 1: fix report 1

- **Branch:** `docs-sync-1`. It merges [1-review.md](1-review.md) (`agent/worker-zaru-ds1-review`, `02eade9`) and [1-redteam.md](1-redteam.md) (`agent/worker-zaru-ds1-redteam`, `7a1349b`), then fixes every finding. Not pushed, not merged.
- **Card HAG-77 (DS-1 to DS-6):** no answers when fix 1 started, so none are applied. Section 5 of [0-change.md](0-change.md) now copies the card word for word.
- Line numbers are at the fix commit.

## Second review

| Finding | Fix | Where |
|---|---|---|
| B1 security-chip mode claims too much | All three places now say that the sealing and wrapping keys stay in hardware, with face or fingerprint per use, and that `k_id` and the `k_data` derivations are unsealed in the app's process while in use, because the chip runs only AES and HMAC (`host-app-trust.md` §3, option B). The "who can read" cell now says the app can read and copy keys while they are unsealed. E3.6 is named as the only route under study to keep more of the work in the chip | `architecture.md:103`, `:106`; `decisions.md:90` (D-046); `implementation-plan.md:131` (E3.7) |
| B2 E0.6-35 lacks HAG-64 [11], [12], [13] | All three are added in the same format, generated from the card fields. The effect line names D-040, D-008, D-019 and DS-2. A blank line now comes before each following heading | `owner-queue.md:1908`, `:1922`, `:1936`, `:1950`, `:1952` |
| S1 §5 differs from HAG-77 | §5 now quotes the card word for word, says that the card's wording rules, and notes that no answers have arrived | `0-change.md` §5 |
| S2 D-008 reads as if an option was chosen | The source now says the answer was free text and named no option. The registered-id clause is marked *agent text, following D-044* | `decisions.md:61` |
| S3 `architecture.md` "any two sign" lacks DS-2 | "(what they sign: owner question DS-2, pending)" added | `architecture.md:135` |
| N1 ". Note:" | Changed to `"answer" / note: "..."`, keeping the owner's words exact | `decisions.md:67`, `:85`, `:90`; `implementation-plan.md:224` |
| N2 HAG-76 called unanswered | The H1-2 effect line, ADR-0080 and the 0-change map now say the owner chose "Go public now, after a history scan for secrets" and that going public is pending; HAG-76's third question is open | `owner-queue.md:676`; `adr/0080-stand-in-merge-gates.md:27`; `0-change.md` §1 |
| N3 DS-3 vs research question 2 | Note added to DS-3 | `0-change.md` §5 |
| N4 "three, any two sign" casing | §5 rewritten from the card | `0-change.md` §5 |

## Red team

| Finding | Fix | Where |
|---|---|---|
| B1 hash row settles E0.6-26 (b) | The old wording is restored, with "(conflict with D-005 open: ADR-0072, owner-queue E0.6-26 (b))". The D-005 note in `decisions.md` points at it | `architecture.md:43`; `decisions.md:93` |
| B2 "never" without the residual risks | D-037 now states all three residual risks as research §4 words them: uploads within W; the split view before M4; a thief holding every account key (detection plus re-pairing). The same three are in the definition of done and in a new list in `architecture.md`. The non-goal and the Withholding section point to that list | `decisions.md:81`; `implementation-plan.md:19`; `architecture.md:23`, `:163`, `:171` |
| S1 approved rows filed as proposals | New section "Approved by the owner, waiting to enter the table". It holds D-009 (HAG-58) and D-029 to D-032 (HAG-51), each with the exact approved text. A script checked each against the card text. D-032 is marked as changed by HAG-51 ask 2, and its new text stays proposed (`D-032 (changed)`). The earlier additions to D-029 stay proposed as `D-029 (addition)`, marked as agent text. The reworded D-030 and D-031 proposals are removed | `decisions.md:40`–`50`, `:75`, `:76` |
| S2 DS-6 card vs branch | The card has since been reworded to ask for D-003 (4). §5 quotes it | `0-change.md` §5 |
| S3 DS-2 card cost | The card has since been corrected ("a few times a year"). §5 quotes it | `0-change.md` §5 |
| S4 "any two sign" settled where DS-2 is not cited | Marked "DS-2, pending" in D-040, `architecture.md`, and the plan's definition of done, E0.9 part 3 and E5.9 | `decisions.md:84`; `architecture.md:135`; `implementation-plan.md:21`, `:88`, `:156` |
| S5 security chip | As review B1 | as above |
| S6 E6.6 and E4.5 unstarred | Both starred. The plan's ★ rule applies: the research puts these designs in ★ tasks (D5 in E3.2 ★, D7 in E6.1 ★). This adds review and lowers nothing | `implementation-plan.md:142`, `:167` |
| S7 paraphrase quoted as the owner's words | A note under the HAG-70 M3 question gives the owner's HAG-69 words | `owner-queue.md:2170` |
| N1 ". Note:" | As review N1 | as above |
| N2 SLH-DSA-SHAKE-256s for witnesses | The parameter set is marked *agent text* | `decisions.md:61` |
| N3 unmarked agent text | D-032's development-build sentence, D-034's last sentence and D-042's "after recovery" are now marked *agent text* | `decisions.md:76`, `:78`, `:86` |
| N4 ADR-0080 and ★ rules | A consequence now says the ★ requirements are unchanged | `adr/0080-stand-in-merge-gates.md:28` |
| N5 5–12 vs 5–8 plus 2–4 | One form everywhere: "5–8 agent-weeks unlisted, 2–4 more for listed" | `implementation-plan.md:7`; `0-change.md` §2 |
| N6 ADR-0030 to ADR-0037 re-sync | Not done here. They stay Proposed, as the owner ruled (E0.6-38). Re-syncing them to this `architecture.md` is part of accepting them after this branch merges | — |

## Left as is

- Two older review files on `main` (`reviews/e1.1-library-adr/1-review.md`, `4-check-record.md`) hold an absolute local path. HAG-76's third question, which is unanswered, asks the owner how to handle that. This branch does not touch them, and it adds no absolute paths.

## Threat note

The fixes remove three ways the docs could weaken Zaru without anyone noticing:

1. An unlisted edit to the architecture's hash floor.
2. A "never" whose exceptions sat in another file.
3. A custody mode that claimed the host app could not read keys.

Each claim now traces to the card, the ADR or the research section it rests on. No row is marked approved except those the owner approved word for word on HAG-58 and HAG-51.
