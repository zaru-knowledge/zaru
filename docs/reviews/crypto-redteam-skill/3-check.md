# Check 3: crypto red-team skill, fix 2 (PR #11, card HAG-82)

- **Pull request:** #11, branch `crypto-redteam-skill`, tip `37f3160`.
- **Scope:** a narrow re-check of the fix commit `37f3160` (skill diff `6e09e4e..37f3160`; whole-branch diff `2e46c4c..37f3160` also read, its other files are the two review reports, the fix report and merged `main` content). Read against `1-review.md` (second review, PASS, notes N1 to N5), `1-redteam.md` (red-team check 1, FAIL, blockers W1 to W4, notes N1 to N7) and `2-fix-report.md`.
- **Brief from god:** confirm every blocker and note is fixed at the named lines; confirm the fix adds no new weakness (prompt-injection path, PASS with open items, weakened non-negotiable); judge the choice "unspecified = BLOCKED" with no owner-queue exception; open every newly cited source first-hand.
- **Checked by:** worker-zaru-skill-check1 (temp), 2026-12-10. Not the implementer and not an earlier reviewer.

## Verdict: PASS

All four blockers and all twelve notes are fixed where the fix report says. The fix adds no path to a PASS with open items, no new prompt-injection path, and no weakened non-negotiable. The strict "unspecified = BLOCKED" rule is accepted. Two non-blocking notes follow (C1, C2); neither needs a change before merge.

## Sources opened first-hand for this check

Downloaded from rfc-editor.org into a scratch folder outside the repo. No request carried the project name, its domain or the owner's details.

| Source | Claim in the fix | Result |
|---|---|---|
| RFC 7696 §2.4 "Algorithm Transition Mechanisms" | "Cryptographic algorithm selection or negotiation SHOULD be integrity protected. If selection is not integrity protected, then the protocol will be subject to a downgrade attack." (`checklist.md:235`) | Word for word |
| RFC 7696 §2.3 "Transitioning from Weak Algorithms"; §3 "Cryptographic Algorithm Specifications" | §2.3 cited for moving off weak algorithms; §3 no longer cited for downgrade (`checklist.md:232-238`, `sources.md:50-53`) | Headings match |
| RFC 9180 §5 "Hybrid Public Key Encryption" (body before §5.1) | "Note that some KEMs may not support AuthEncap() or AuthDecap(). For such KEMs, only mode_base or mode_psk are supported." (`checklist.md:358-364`) | Word for word, in §5 |
| RFC 9180 §4 "Cryptographic Dependencies" | `AuthEncap(pkR, skS)` and `AuthDecap(enc, skR, pkS)` marked "(optional)" (fix report) | Matches |

Zaru sources newly cited by §17 and the notes, read at the tip:

- `docs/decisions.md` D-038 (CI, dependencies and release key in the threat model): matches 17.1.
- `docs/threat-model.md` §5.7 "The build and release chain", row X-2 ("Ship hostile code through a third-party dependency"): matches 17.1.
- ADR-0079: "Full dependency graph", the six resolved targets including `armv7-linux-androideabi` and `wasm32-unknown-unknown` (`:21`), constant-time evidence "covers 64-bit ARM (aarch64) and x86_64 only" (`:13`), duplicates E1.1-8 (`:74`), licence allow-list E1.1-7 (`:14`, `:76`), 14-day rule E1.1-9 (`:37`, `:54`), "Build-time code" with the `RUSTFLAGS` cfgs that change security behaviour (`:250-257`): all match 2.5 and 17.1.
- FIPS 203 §3.3 (seed `(d, z)` may be stored), cited by the new 2.3 text: already confirmed first-hand by both earlier reports (`1-review.md` §1, `1-redteam.md` Method); not re-fetched.

## Blockers (red-team check 1)

| Finding | Fixed at | Check |
|---|---|---|
| **W1** PASS with items at "cannot tell" or numbers "not checked" | `findings.md:98-114` "Verdict rules"; `SKILL.md:88-92` (step 3), `:104-107` (step 7); `checklist.md:3-5` | Fixed. An in-brief item at *cannot tell* or unanswered, or a load-bearing "not checked" number, is at least a weakness (or unspecified), and PASS lists each condition explicitly. Step 7's "not covered" is limited to sections outside the brief. No remaining text lets a reviewer reach PASS with an in-brief item open: `formal-models.md:99` ("Neither is a pass. Report them as open") agrees. |
| **W2** nobody named to close a weakness; "unspecified" left to the reviewer | `findings.md:23-25` ("Closed by"), `:36-43`, `:64-79` "Closing a finding"; `SKILL.md:62-65` (rule 7) | Fixed. Closure only by (a) a re-check at the fix commit by a red-team agent who is not the implementer, or (b) the owner's written acceptance quoted with its source; the implementer's reply and the reviewer's own say-so close nothing; silence is not acceptance. Unspecified now makes the verdict BLOCKED without the reviewer's discretion. |
| **W3** fetched material can steer the reviewer; the skill invited edits to itself | `SKILL.md:66-72` (rule 8), `:73-78` (rule 9); `sources.md:3-10`; `findings.md:86-87` | Fixed. Fetched papers, pages, code, vectors and tool output are data; instructions in them are reported, not followed; downloads and fetched code stay in a scratch folder without credentials. The "fix this file in the same pull request" text is gone: `git grep` over the skill finds no other invitation to edit it. |
| **W4** checklist gaps from the E1.4 test | `checklist.md:370-407` (§17.1 to 17.5), `:33-35` (1.4), `:216-217` (10.2); `SKILL.md:115-119` (primitive brief) | Fixed. Each missed E1.4 item now has a home: unrecorded crate (17.1), unsealed traits and `pub const` ids (17.2), Argon2id ceiling and empty input (17.3), vector provenance and test strength (17.4), doc claims (17.5), moves (10.2). 17.1's references to ADR-0079 are accurate (see above). |

## Notes

| Note | Fixed at | Check |
|---|---|---|
| Red team N1 (RFC 7696 §3) | `checklist.md:232-238`, `sources.md:50-53` | Fixed; quote verified above; rollback correctly attributed to D-019 and D-037. |
| Red team N2 (stored ML-KEM format) | `checklist.md:47-53` | Fixed, kept as a question as asked. |
| Red team N3 (Auth modes) | `checklist.md:358-364` | Fixed; quote verified above. The added claim that neither ML-KEM nor Classic McEliece defines `AuthEncap`/`AuthDecap` is correct: both are plain KEMs (Encaps/Decaps only). |
| Red team N4 and review N5 (triggers) | `SKILL.md:3` | Fixed: "crypto red team", "crypto attack brief", and the nine added terms. |
| Red team N5 and review N2 (stale text after PR #10) | `SKILL.md:25-32` | Fixed. Holds before and after PR #10; it never lets a review with this skill call itself consultant sign-off, and after D-048 confines it to item 2. |
| Red team N6 and review N1 (implementer's notes) | `SKILL.md:10-13` | Fixed: neither before nor after, never cited; quotes `CLAUDE.md` exactly ("written without the implementer's notes"). |
| Red team N7 (unsourced hiding claim) | `checklist.md:269-272` | Fixed: now a question for the pinned library. |
| Review N3 (ADR-0079 targets) | `checklist.md:60-64` | Fixed; matches ADR-0079 `:13` and `:21`. |
| Review N4 (ADR-0045 wording) | `checklist.md:280-286` | Fixed: owner words and the ADR's agent reading are now separated. |

## New weaknesses: none found

- **Prompt injection.** Rule 8 covers every fetched input the workflow names (`SKILL.md` workflow step 4 and the attack briefs), says what to do with an instruction found (report it, with where), and keeps fetched code away from credentials. Rule 9 closes the self-edit path. No new text asks the reviewer to fetch and act on anything.
- **PASS with open items.** The verdict rules are a conjunction; FAIL outranks BLOCKED and BLOCKED outranks PASS. I found no reading under which an open break, weakness, unspecified point, *cannot tell* item or unnamed closer still yields PASS.
- **Non-negotiables.** No primitive, decision, ADR or policy file changed. §17 adds checks only; 17.1 sends new crates to the owner ("Always ask"). The merge-policy paragraph defers to `CLAUDE.md` and D-023 as they stand and claims nothing for itself.

## The flagged choice: "unspecified = BLOCKED", with no owner-queue exception

**Accepted.** Red-team W2 suggested letting an unspecified point pass when an owner-queue entry exists and the change cannot reach production before it is settled. The fix drops that exception. Strict is safe and is the better reading:

- The exception rests on a claim ("cannot reach production first") that a reviewer cannot check from the diff; the stricter rule needs no such judgement, which is the very discretion W2 set out to remove.
- It lowers no guarantee: the only cost is delay, and D-026 says speed never overrides security choices. D-028 already forbids proceeding on an assumed answer, which is what a PASS over a load-bearing open point would be.
- It cannot deadlock: an unspecified point still closes when the named task settles it in the docs, or by the owner's written acceptance (`findings.md:71-79`), so the owner keeps a direct way through.
- It is a gate rule inside an instruction file, changes no decision row and is reversible through a normal protected-path PR.

## Non-blocking notes

- **C1. Notes and the "Closed by" field.** `findings.md:23-25` puts "Closed by" in the format of every finding and says a finding with no closer counts as BLOCKED; "Closing a finding" (`:64-79`) defines closure only for breaks, weaknesses and unspecified points. Read literally, a **note** with no closer turns the verdict BLOCKED. This errs on the strict side and weakens nothing, but a later edit could say a note needs no closer (or "closed by: none needed, note").
- **C2. Coverage across briefs.** Step 7 now (rightly) lists only sections outside the reviewer's brief. Nothing in the skill requires that the union of the ★ attack briefs covers every applicable checklist section, so whole-checklist coverage rests on whoever writes the briefs. This is not introduced by the fix (the brief-writer set scope before it too) and `CLAUDE.md` already asks for three red-team agents with different briefs; a later edit could ask the brief-writer to map every applicable section to at least one brief.

## Threat note

The skill is part of the merge gate for ★ crypto work, so an attacker aims for a PASS rather than a break. After this fix the routes red-team check 1 found are closed: hard items cannot be parked at *cannot tell* (W1), a weakness cannot be "answered" by the implementer or waved through as "unspecified" (W2), text in a fetched paper or crate cannot steer the verdict or edit the gate (W3), and the E1.4 misses are on the checklist (W4). C1 and C2 are wording; neither opens a path to an unsafe PASS.

Findings: none blocking. Notes C1, C2.
