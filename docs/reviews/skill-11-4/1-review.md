# Review 1 (second review): checklist 11.4 follows the D-007 test-build rule (PR #21, card HAG-18)

Second review by worker-zaru-pr21-review (temp), 2026-12-10, of branch `skill-11-4` at tip `5d3824e` against its base `main` (`d4aa87f`). Docs only, three files: `.claude/skills/crypto-redteam/references/checklist.md`, `docs/implementation-plan.md`, `docs/reviews/skill-hqc/0-change.md`. Skill changes are high-risk (HAG-82).

Read: the full diff `git diff d4aa87f 5d3824e`; D-007, D-041 and D-044 as written at `5d3824e` (`docs/decisions.md:15`, `:49`, `:52`); the whole of checklist §1, §3, §4 and §11; plan rows E1.1, E1.2 and E1.5 (`docs/implementation-plan.md:96-100`). Line numbers below are at `5d3824e`.

## Verdict: PASS (no blockers), two should-fixes, one nit

The new 11.4 text matches D-007 clause by clause, cites only D-007 and not the plan's agent-reading mechanics, and agrees with 1.1, 1.2, 3.1 and 4.x. The plan edit only adds "pending review" to an agent-reading marker. The change touches the two spots named plus its own change record, nothing else.

## Blockers

None.

## Should-fix

- **S-1. The 11.4 question still says "a release"; the new sentence says "a production release".** `.claude/skills/crypto-redteam/references/checklist.md:317-320`: the stem asks whether a single-KEM id is accepted by "a test configuration that can reach a release", and the new sentence then narrows the finding to "a production release". A beta build is distributed to testers and is, in plain words, a release; a red-teamer who stops at the stem would flag the allowed ML-KEM-1024-alone beta build. The added sentences resolve it, so this is not a blocker, but the stem could read "that can reach a production release" (or "a release (for single-KEM ids, see below)") so the two sentences cannot be read against each other.
- **S-2. The end of the allowance is implicit.** `checklist.md:321-323`: "Until FIPS 207 is final, a development or beta build that uses ML-KEM-1024 alone ... is allowed". D-007 (`docs/decisions.md:15`) gives the same "Until FIPS 207 is final" limit, so the text is correct. But the checklist is used after that date too, and only the word "Until" carries the change. One clause would make it explicit: "once FIPS 207 is final, a single-KEM id in any build is a finding". This states what D-007 already says, not a new rule.

## Nits

- **N-1.** `checklist.md:322`: "uses ML-KEM-1024 alone" does not say under which id. 3.1 (`checklist.md:73-77`) already makes a placeholder or no-op HQC half behind the hybrid id a finding, so an ML-KEM-alone test build that reuses the hybrid id is still caught there. A "(3.1)" cross-reference would save a reader the search. The checklist must not prescribe the plan's own test suite id, which is still an agent reading pending review (`docs/implementation-plan.md:97`, `:100`); a cross-reference to 3.1 does not.

## What was checked, and the result

| Check | Result |
|---|---|
| 11.4 against D-007 "Until FIPS 207 is final, development and beta builds may use ML-KEM-1024 alone, clearly marked; production refuses it" | Matches: same gate (FIPS 207 final), same builds (development or beta), same algorithm (ML-KEM-1024 only, not any single KEM), same condition (clearly marked), production must refuse it. A single HQC id stays a finding, as D-007 allows only ML-KEM alone. |
| 11.4 against D-007 "nothing ships with only one key exchange" | Holds: a single-KEM id is a finding whenever a production release can accept it, whatever build flag is used. |
| 11.4 sources | Cites D-007 only. Does not import the plan's "own test suite id ... stub build flag ... signed policy list" mechanics, which the plan marks as agent reading pending review (`implementation-plan.md:97`, `:100`). Right: a red-team checklist should not bind an unreviewed reading. The owner's words behind D-007 ("Yes, test builds only", HAG-18) are quoted in `decisions.md:15`, not retyped in the checklist. |
| Consistency with the rest of the checklist | 1.1 (`:13-15`, banned primitive in "a test path that can reach production"), 1.2 (`:19-24`), 3.1 (`:70-84`, HQC gate, no placeholder HQC half behind the hybrid id, pre-final HQC is a different id caught by 11.4), 4.x (`:170-176`, "the hybrid falls with ML-KEM alone") and 11.3 (`:313-315`, forced "one family only") all still hold; none of them is weakened. 11.3 still makes a downgrade to one family in a production negotiation a finding, which the 11.4 allowance does not touch. |
| D-041 (`decisions.md:49`, "every renewal uses both families") and D-044 (`:52`) | Not touched; the 11.4 allowance covers dev and beta only, and D-041's guarantee is about strict-mode production traffic. No conflict. |
| Plan E1.2 marker (`implementation-plan.md:97`) | Only change: "(agent reading of the HAG-18 answer: ..." becomes "(agent reading of the HAG-18 answer, pending review: ...". Now matches the second marker in the same row ("How (agent reading of the HAG-18 answer, pending review)") and E1.5 (`:100`). No deliverable, dependency or size changed. |
| Change record (`docs/reviews/skill-hqc/0-change.md:32-39`) | Both rows match the diff; line references `checklist.md:317` (item 11.4 starts there) and `implementation-plan.md:97` are right. |
| Scope | `git diff --stat d4aa87f 5d3824e`: 3 files, +14/-2, only the two spots and the change record. No other checklist item, no `SKILL.md`, no `decisions.md` change. |
| Commit hygiene | One commit, conventional (`docs(skill): ...`), co-author line present. No absolute local path, account name, email or secret in the diff. |

## Not checked

- CI status of PR #21 on GitHub. The crypto red team for this PR is a separate temp (worker-zaru-pr21-redteam).
