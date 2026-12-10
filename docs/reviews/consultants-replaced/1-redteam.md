# Consultants replaced (HAG-82): red team 1

- **Target:** PR #10, branch `consultants-replaced`, tip `fce5151` (base `b9f8e79`).
- **Brief:** hunt for a weakened gate. That means a ★ path whose new review is easier to pass than before, the H5 audit before launch lost or softened, an agent able to approve its own work, the skill named as binding before PR #11 merges, and D-row edits that go beyond the owner's answer.
- **Owner answer checked against the hive card HAG-82.** Both answers, the second question and the note quoted in D-048 (`docs/decisions.md:56`) match the card word for word. The card's item 2 reads "independent agent review + red team (as now)". D-048 drops "(as now)" and adds the skill clause.
- File:line references are to the tip `fce5151`.

## Verdict: FAIL

Two findings block the merge (B1, B2). Each has a fix that keeps every guarantee. Nothing in this PR loses or softens the H5 audit, and no ★ gate gets easier on paper. The weaknesses are in sequencing and in an impossible deliverable, and either one would push agents to read a gate loosely.

## Blocking

### B1. D-048 makes the skill binding before it exists on `main`, chooses between options the owner left open, and changes binding rows without the owner approving their text

- `docs/decisions.md:56` and `CLAUDE.md:47` require every ★ red team to load `.claude/skills/crypto-redteam/`. Neither sets a condition such as "once merged". At `fce5151` there is no `.claude/` folder at all. The skill exists only on `origin/crypto-redteam-skill` (PR #11, not merged).
- **Attack.** Merge #10 before #11. Every ★ red team from then on is told to load a skill that is not on `main`. A red team either runs on the branch copy, which nobody has reviewed and anyone can still edit, or runs without the skill and still claims to meet D-048. Either way the new check (2) becomes something the reviewer simply declares done, not something anyone can verify.
- **Beyond the owner's answer.** The owner's note says "find either a Claude Skill **or** spin up an agent specifically for Crypto expertise and red-hatting". D-048 picks the skill, makes it mandatory, and applies it only to the red team, not to the "crypto expertise" review. Under D-028 and the "Always ask" list in CLAUDE.md, choosing between options the owner left open is the owner's call. Marking the folder name as *agent text* covers the name. It does not cover the choice.
- **Row text not approved.** `docs/decisions.md:5` says "Changing an entry needs the owner's approval", and CLAUDE.md stop condition 3 covers "any proposed change to docs/decisions.md". Every other row changed after the owner answered a card says it was approved ("Approved on HAG-79 ('Approve all 27')", for example D-003, D-008, D-011, D-045). D-048 (new), D-023 (`docs/decisions.md:31`) and D-029 (`docs/decisions.md:37`) record no approval of their wording. The owner's card did not say its answer would become, or would change, a decision row. The substance of the D-023 and D-029 edits does follow from the answer. The rows' wording has still not been seen by the owner.
- **Fix.** (a) Merge PR #11 before this PR, or word D-048 and CLAUDE.md:47 so that ★ work does not merge until the skill is on `main`. (b) Word item (2) the way the owner did (a crypto red-team skill or a dedicated crypto agent), or ask the owner which one. (c) Put the D-048, D-023 and D-029 row text to the owner for approval and record that approval in the Why column, following the HAG-79 practice.

### B2. The E0.9 deliverable now needs formal models that are built by E10.1, which depends on E0.9

- `docs/implementation-plan.md:88`: E0.9 is done when the spec has "passed the D-048 review (research notes, agent review and red team, formal models, published for outside comment)". Check (3) of D-048 is "machine-checked protocol models (Tamarin or ProVerif) for sign-in, channel and pairing".
- `docs/implementation-plan.md:214`: E10.1 (the Tamarin or ProVerif formal model) **depends on E0.9**. So E0.9 cannot meet its own deliverable.
- **Attack.** The cycle can only be broken by reading the deliverable loosely: E0.9 gets marked done without models, and "formal models" quietly comes to mean "planned". After that, check (3) applies nowhere before code, because `docs/architecture.md:223` and `docs/threat-model.md:471` lean on "the formal model" for the same E0.9 ADRs. Before this PR, the E0.9 deliverable ("signed off by consultants") had no such cycle.
- **Fix.** Say which artefact check (3) gates, and when. One option: E0.9 cannot merge until E10.1's models of sign-in, channel and pairing pass, with E10.1 drafting against the spec branch. Another: E0.9 hands over to E10.1, and no code that depends on E0.9 starts before E10.1 passes. Choosing between these changes the plan's order, so if the docs do not settle it, it goes to the owner (D-028).

## Not blocking

| # | File:line | Finding | Suggested fix |
|---|---|---|---|
| N1 | `docs/adr/0080-stand-in-merge-gates.md:28` | ADR-0080, which is Accepted and still in force, says the ★ requirements are "3 independent red-team agents … and consultant sign-off" and calls them "unchanged". The change record says accepted ADRs are history and are not edited, but this one is a live merge-gate rule. Read literally it is stricter (consultant sign-off can no longer happen), not weaker, but it contradicts CLAUDE.md:47 (stop condition 10). | Add the same dated note given to ADR-0023, ADR-0039 and ADR-0054. |
| N2 | `CLAUDE.md:47`, `docs/implementation-plan.md:317` | "An outside audit (H5) still comes before production launch." In the plan's own words, "launch" is M4 (`docs/implementation-plan.md:45`, "M4 · Public launch"), while H5 says "audit runs before M3" (`:61`) and D-023 says "External audits gate the MVP" (`docs/decisions.md:31`). D-023 and H5 are unchanged and still bind, so the audit is not softened. A reader of CLAUDE.md alone could still take it as M4. The owner's option used these words, so D-048 itself is correct. | In CLAUDE.md:47 and plan :317, add "(H5; runs before M3, D-023)". |
| N3 | `.github/protected-paths` (`.claude` folders always protected) | Once the skill is on `main`, a later PR can weaken every ★ red team by editing the skill. That PR gets only the protected-path review (red-team check plus a second review), not the ★ gates. Before this PR, the matching outside safeguard (the consultants) could not be edited by an agent. | Ask the owner whether changes to `.claude/skills/crypto-redteam/` are treated as ★. |
| N4 | `CLAUDE.md:47` | The restatement of D-048 leaves out "independent agent review" from item (2). The protected-path "second independent review" (`CLAUDE.md:44`) already covers it, so nothing is lost. | Name it, or point to D-048 for the full list. |
| N5 | `docs/decisions.md:56`, `CLAUDE.md:47` | Check (4), "published for outside comment", sets no comment window and no rule for when it counts as met. Pushing to the public repo satisfies it at once. Comments that dispute the spec do stop work (`CLAUDE.md:100`). This is the owner's chosen check, so it is not a weakening by the PR. | Optional: ask the owner whether a minimum comment period applies before E0.9 merges. |
| N6 | `docs/implementation-plan.md:67` | H11's timing still says "From H4 onward", but H4 is struck out at `:60`. | Use "From H5 onward" or "Now". |

## Checked and clean

- **No ★ gate removed.** "At least 3 independent red-team agents … without the implementer's notes" is unchanged (`CLAUDE.md:46`), and so are the protected-path red-team check and second review (`CLAUDE.md:43-44`). `tools/protected_paths.py:159-164` (`STAR_GATES`) changes only the printed text. No rule, path or grade logic changes. `.github/protected-paths:7-8` changes a comment only.
- **H5 kept.** D-048 states it, D-023 keeps "External audits gate the MVP", and the H5 plan row (`docs/implementation-plan.md:61`) is unchanged. `docs/owner/H5-external-audits.md:79` swaps one audit input ("consultant sign-offs") for the D-048 review records, and no input is lost.
- **Self-approval.** No new text lets the implementer sign off their own work. Red teams stay independent and work without the implementer's notes. The D-048 checks are all done by agents, which is what the owner chose. D-048 does not say the research note must come from someone other than the implementer. I record that as an observation, not a break, because the card's item 1 does not say so either.
- **Key-exchange (KEM) gate kept.** The owner-queue H4-2 status (`docs/owner-queue.md:185`) and the ADR-0079 note keep "No KEM code before" the owner decides H4-2.
- **Stop condition 9** (`CLAUDE.md:100`) now stops work on any outside comment that disputes the spec. That is not weaker than "agents and consultants disagree".
- **ADR notes.** ADR-0023, ADR-0039 and ADR-0054 get only one dated note each, and their accepted text is unchanged.
- **Threat model.** F-19, F-20 and F-24 (`docs/threat-model.md:616-621`) keep the owner's quoted answers and change only the "what follows" column. That column was the agent's own text.
- Hooks: the commit-msg, pre-commit and pre-push hooks in this clone match `tools/git-hooks/` at the tip.
