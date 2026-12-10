# Docs sync 1: check 1 of fix 1

- **Branch:** `docs-sync-1` at `7775e12`, on `main` `a84b817` (main is an ancestor; it has not moved).
- **Checked:** the fix diff `cb722e5..7775e12`, leaving out the review merge `c5ab7f3` (it adds only `1-review.md` and `1-redteam.md`), against every finding in [1-review.md](1-review.md) and [1-redteam.md](1-redteam.md), using the map in [2-fix-report.md](2-fix-report.md).
- **Source of truth:** `q`, `a`, `chosen` and option text of cards HAG-51 to HAG-77 in the hive `tasks.json`, read by script from that file.

## Verdict: PASS

No blocker. Every finding is fixed as the fix report says, or (red team N6) left with a reason the review accepted. One note for the next sync below.

## Findings, one by one

### Second review

| Finding | Result |
|---|---|
| B1 security-chip mode | Fixed. `architecture.md` custody row, D-046 and E3.7 now say only the sealing and wrapping keys stay in hardware, that `k_id` and the `k_data` derivations are unsealed in the app's process in use, and cite `host-app-trust.md` §3, option B. The "who can read" cell says the app can read and copy keys while unsealed. E3.6 named as the only route under study. |
| B2 E0.6-35 lacks [11] to [13] | Fixed. Script: the question text, the answer and both timestamps of HAG-64 [11], [12], [13] appear word for word in `owner-queue.md`; [12] and [13] record the chosen labels "Three, any two sign" and "SLH-DSA only"; [11] is recorded as free text. Blank line before `### E0.6-36` present. |
| S1 §5 vs HAG-77 | Fixed. `0-change.md` §5 now says the card's wording rules; every quoted string in it matches the card (script). |
| S2 D-008 free text | Fixed. Source now says "free text … the answer named no option"; the registered-id clause is marked *agent text, following D-044*. |
| S3 architecture "any two sign" | Fixed: "(what they sign: owner question DS-2, pending)". |
| N1 ". Note:" | Fixed in D-019, D-041, D-046 and E11.1 as `"answer" / note: "…"`. |
| N2 HAG-76 | Fixed. Card HAG-76: question [1] chosen "Go public now, after a history scan for secrets" (23:38:04Z), question [2] unanswered. The H1-2 effect line and ADR-0080 now say exactly that. |
| N3, N4 | Fixed in §5. |

### Red team

| Finding | Result |
|---|---|
| B1 hash row | Fixed. The row reads "SHAKE256, 512-bit outputs for long-lived values" as on `main` `a84b817`, plus "(conflict with D-005 open: ADR-0072, owner-queue E0.6-26 (b))". The D-005 note in `decisions.md` points at it. |
| B2 "never" without residual risks | Fixed. D-037, the definition of done and a new list in `architecture.md` (Withholding section; the non-goal points to it) state all three risks: uploads within W; the pre-M4 split view; a thief holding every account key (detection plus re-pairing). |
| S1 approved rows filed as proposals | Fixed. See "Approved rows" below. |
| S2, S3 card DS-6 and DS-2 | Fixed on the card by the orchestrator; §5 quotes the corrected card. |
| S4 "any two sign" without DS-2 | Fixed at D-040, `architecture.md`, the plan's definition of done, E0.9 part 3 and E5.9. |
| S5 | As review B1. |
| S6 E6.6 and E4.5 unstarred | Fixed: both ★. This adds review and lowers nothing. |
| S7 paraphrase | Fixed: note under the HAG-70 M3 question gives the HAG-69 words "zero knowledge is important to be to get correct earlier". |
| N2, N3 unmarked agent text | Fixed: SLH-DSA-SHAKE-256s for witnesses, D-032's development-build sentence, D-034's last sentence and D-042's "after recovery" are marked *agent text*. |
| N4 ADR-0080 and ★ | Fixed: a consequence says the ★ requirements are unchanged. |
| N5 sizes | Fixed: "5–8 agent-weeks unlisted, 2–4 more for listed" in both places. |
| N6 ADR-0030 to ADR-0037 | Left, with reason: they stay Proposed (owner, E0.6-38); re-syncing is part of accepting them. Accepted: nothing claims them accepted. |

## Owner quotes (script)

- Every quoted string of 12 characters or more on an added line in `docs/` (`a84b817..7775e12`, review files left out) was searched, after normalising whitespace, quote marks and markup, in the card text (`q`, `a`, option labels and details) and in the repo at `a84b817`. 215 quotes; the 17 not found are fragments between two quotes or quotes of repo text (for example the proposed D-017 and D-025 wording, research notes, ADR-0079), none presented as owner words.
- Every quote equal to an option label was checked against `chosen`. The only labels quoted that were not chosen are: the HAG-77 options listed in §5 as options (not as answers), and the HAG-67 [7] option in D-008, which the row now says the owner did not choose.

## Approved rows (D-009, D-029 to D-032)

- **D-009** in the new "Approved by the owner" section matches, character for character, the "Proposed" text in the HAG-58 question; HAG-58 chose "Approve as proposed". The binding D-009 row in the table is unchanged until the row enters it.
- **D-029, D-030, D-031, D-032** each match, character for character, the text listed in the HAG-51 [0] question; all four were chosen.
- **D-032:** HAG-51 [1] chose "No web release until signed bundles exist" and "Ask the consultants what more can be done for app delivery". The approved row is marked changed, and the new text sits under the proposed heading as `D-032 (changed)`, its sentences marked *agent text*.
- **Non-binding rows:** the binding table D-001 to D-028 is byte-identical to `a84b817`. Every other new or changed row, including `D-029 (addition)` and `D-032 (changed)`, sits under "Proposed: not binding until the owner approves each row". Nothing is filed as approved that the owner did not approve.

## Other checks

- No absolute local paths in any added line.
- No primitive added.

## Note for the next sync (not blocking)

The owner answered HAG-77 DS-3 to DS-6 at 00:08 to 00:09Z on 2026-12-10, after the fix commit. This branch does not act on them and does not contradict them: D-003 (4) stays proposed (DS-6 "Correct"), E3.7 carries no milestone (DS-3 "Chip mode in M3; Zaru app after M4, …"), E4.5 follows the combined design (DS-4 "One combined number; developer chooses whether apps check it"), E4.3 commits no spend (DS-5 "Wait until M4 is near"). DS-1 and DS-2 are unanswered. A later sync records and applies these answers.

While this check ran, `docs-sync-1` moved on to `4e6f4d1` ("apply owner answers DS-3 to DS-6 from HAG-77"). That commit is not covered by this check and needs its own review before it merges. This report is committed on top of the checked tip `7775e12`, and only that tip is merged into `main`.

## Threat note

An attacker could use this branch only by passing off a proposed row as binding or an agent sentence as owner words. Every proposed row is under a non-binding heading, every approved row matches its card character for character, and every owner quote was matched by script.
