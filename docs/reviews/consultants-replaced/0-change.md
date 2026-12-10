# Consultants replaced (HAG-82): change record

- **Branch:** `consultants-replaced`, from `origin/main` `b9f8e79`. Docs only.
- **Owner answer, HAG-82** (hive card; quoted in the new D-048 row word for word, checked by script against the card):
  - First question (have the consultants been retained?): "We don't need to hire other specialists right now, let's attempt to do our own research to determine the best way to go about this is. What is the current problem or friction of this implementation or design?"
  - Second question ("Without outside consultants, what replaces their sign-off on high-risk (starred) crypto work?"): chose "Use 1 to 4; keep an outside audit before production launch (H5)", with the note "We can use 1 to 4 and find either a Claude Skill or spin up an agent specifically for Crypto expertise and red-hatting."
- **What replaces consultant sign-off ("the D-048 review"):** (1) a research note per design question; (2) independent agent review + red team, the red team loading the crypto red-team skill (`.claude/skills/crypto-redteam/`, being written separately); (3) machine-checked protocol models (Tamarin or ProVerif) for sign-in, channel and pairing; (4) the spec published in the public repo for outside comment. The outside audit (H5) stays before production launch.

## Decisions

- **New row D-048** in the `decisions.md` table. Naming the skill's folder is marked *agent text*.
- **D-023 changed:** "Retained cryptography consultants … review protocol ADRs and the high-risk items" becomes "No cryptography consultants are retained for now; protocol ADRs and the high-risk items get the D-048 review instead." "External audits gate the MVP" is unchanged.
- **D-029 changed:** "consultant review" and "the consultants have reviewed them" become the D-048 review. So ADR-0030 to ADR-0037 are now accepted after the D-048 review, not consultant review.
- Changing D-023 and D-029 follows from the owner's answer, which replaces consultant sign-off; both rows cite HAG-82 in their Why column.

## Accepted records kept as written

ADR-0023, ADR-0039 and ADR-0054 keep their accepted text; each gets one dated note that "the consultants" there now means the D-048 review. ADR-0079 gets a dated note that H4-2 now rests on agent research (PR #6). Other accepted ADRs and dated research notes that send a question "to the consultants" are history and are not edited; D-023 as changed and this note's reading apply.

## Owner tasks and queue

- Plan H4 is struck through and marked replaced; E0.9 no longer depends on H4; H11 no longer names consultants.
- `docs/owner/H4-crypto-consultants.md`: a status line says the pack is not used for now and kept as reference.
- Owner-queue H4-1 (may one firm consult and audit): marked moot for now; it returns if consultants are retained later.
- Owner-queue H4-2 (Classic McEliece): marked as resting on agent research, `docs/research/mceliece-h4-2.md` (PR #6), and the owner's decision on it. No KEM code before then.

## Checker text (added on the orchestrator's request)

- `tools/protected_paths.py:159-164` (`STAR_GATES`): the checker now prints "the D-048 review (research notes, crypto red-team skill, Tamarin or ProVerif models, spec published for outside comment)" in place of "consultant sign-off".
- `.github/protected-paths:7-8`: the comment now says ★ tasks need "the D-048 review (docs/decisions.md), which replaced consultant sign-off". Comment only; no rule changes.
- `python3 -m unittest test_protected_paths test_spdx_headers test_pre_commit` (from `tools/`): 159 tests, exit 0.

## Every changed line

| File:line (new) | Removed | Added |
|---|---|---|
| `CLAUDE.md:47` | sign-off. | the D-048 review in place of … sign-off: a research note per design question, the red team loading the crypto red-team skill (`.claude/skills/crypto-redteam/`), machine-checked models (Tamarin or ProVerif) for sign-in, channel and pairing, and the spec published in the public repo for outside commen |
| `CLAUDE.md:100` | and consultants … spec; | spec, or outside comment on the published spec (D-048) disputes it; |
| `docs/adr/0023-people-consultants-audits-budget.md:29` | — | - *Note, 2026-12-10: consultant review is replaced by the D-048 review (HAG-82); read "the consultants" here as that review.* |
| `docs/adr/0039-adr-acceptance-and-threat-model-rank.md:47` | — | - *Note, 2026-12-10: consultant review is replaced by the D-048 review (HAG-82); read "the consultants" here as that review.* |
| `docs/adr/0054-status-of-restating-adrs.md:37` | — | - *Note, 2026-12-10: consultant review is replaced by the D-048 review (HAG-82); read "the consultants" here as that review.* |
| `docs/adr/0079-crypto-library-selection.md:3` | — | *Note, 2026-12-10: on HAG-82 the owner chose in-house research instead of consultants (D-048); H4-2 now rests on the agent research note `docs/research/mceliece-h4-2.md` (PR #6) and the owner's decision on it.* |
| `docs/adr/README.md:10` | review. … the consultants … reviewed them: | review, now the D-048 review (HAG-82). … they … had the D-048 review: |
| `docs/adr/README.md:56` | consultants have reviewed it: | it has had the review that replaced … consultants' (D-048, HAG-82): |
| `docs/architecture.md:92` | and … consultants) | under … D-048 review) |
| `docs/architecture.md:223` | reviewed by consultants | given the D-048 review |
| `docs/decisions.md:31` | Retained … (at least one ZK specialist and one PQ/protocol specialist) review … items. | No … are retained for now; … items get the D-048 review instead. … Changed: HAG-82 (D-048) replaces the retained consultants. |
| `docs/decisions.md:37` | consultant … the consultants … reviewed them. | the D-048 … they … had the D-048 review. … Changed: HAG-82 (D-048) replaces consultant review. |
| `docs/decisions.md:56` | — | \| D-048 \| **No consultants for now; high-risk (★) crypto work gets four checks instead.** (1) a research note per design question; (2) independent agent review + red team; the red team loads the crypto red-team skill (`.claude/skills/crypto-redteam/`); (3) machine-checked protocol models (Tamarin  |
| `docs/implementation-plan.md:7` | consultant | the D-048 |
| `docs/implementation-plan.md:35` | consultant | the D-048 |
| `docs/implementation-plan.md:60` | Retain … consultants: at least one ZK/STARK specialist and one PQ/protocol specialist \| Week 2 (they … E0.9) | ~~Retain … consultants~~ Replaced on HAG-82 (D-048): no consultants for now; ★ work gets the D-048 … \| None now |
| `docs/implementation-plan.md:67` | consultants, | — |
| `docs/implementation-plan.md:88` | E1.1, H4 … signed off by consultants; … consultants … review | E1.1 … passed the D-048 review (research notes, agent review and red team, formal models, published for outside comment); … be reviewed |
| `docs/implementation-plan.md:168` | and … consultants; | under … D-048 review; |
| `docs/implementation-plan.md:317` | **Consultants … ADR, … responses. | **The D-048 … (HAG-82; replaces consultant review) covers … ADR … responses: a research note per design question, independent agent review and a red team loading the crypto red-team skill, machine-checked models (Tamarin or ProVerif) for sign-in, channel and pairing, and the spec published for outsi |
| `docs/implementation-plan.md:324` | consultants; | D-048 review; |
| `docs/owner-queue.md:166` | — | - **Status, 2026-12-10:** moot for now. On HAG-82 the owner chose no consultants (D-048), so no firm consults. If consultants are retained later, this question returns. |
| `docs/owner-queue.md:185` | — | - **Status, 2026-12-10:** on HAG-82 the owner chose in-house research instead of consultants: "let's attempt to do our own research to determine the best way to go about this is". H4-2 now rests on agent research, `docs/research/mceliece-h4-2.md` (PR #6), and the owner's decision on it. No KEM code  |
| `docs/owner/H4-crypto-consultants.md:3` | — | **Status, 2026-12-10: not used for now.** On HAG-82 the owner chose no consultants for now and the D-048 review in their place, with an outside audit (H5) kept before production launch. This pack is kept as reference. |
| `docs/owner/H5-external-audits.md:79` | sign-offs (H4). | the D-048 review records (they replace … sign-offs, HAG-82). |
| `docs/threat-model.md:89` | consultants, | consultants (now the D-048 review, HAG-82), |
| `docs/threat-model.md:471` | reviewed by consultants | given the D-048 review |
| `docs/threat-model.md:616` | consultants | D-048 review |
| `docs/threat-model.md:617` | consultants, | D-048 review, |
| `docs/threat-model.md:621` | consultants | D-048 review |
| `docs/threat-model.md:641` | with … consultants | under … D-048 review |

Long cells are cut at 300 characters; `git diff --word-diff b9f8e79` shows them whole.
