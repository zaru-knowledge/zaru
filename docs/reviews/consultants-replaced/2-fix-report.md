# Consultants replaced (HAG-82): fix report 2

- **Pull request:** #10, branch `consultants-replaced`. Fixes [review 2](1-review.md) and [red team 1](1-redteam.md), both FAIL on `fce5151`.
- **Base of this fix:** merged `consultants-replaced-review-2` (`b7e3b16`), `consultants-replaced-redteam-1` (`d29a7fa`) and `origin/main` (`f35b254`), then one fix commit.
- **Orchestrator decisions applied:** B1 option (a), item 2 worded as the owner did, no path, every changed row kept marked *agent text*; red team B2, the formal models gate acceptance of the E0.9 ADRs, not E0.9 itself.

| Finding | Fix | Where |
|---|---|---|
| Review B1, red team B1 (skill picked, folder missing) | Item 2 now reads "independent agent review + red team (as now), with crypto expertise from a Claude Skill or an agent specialised in crypto red-teaming". No path to `.claude/skills/` anywhere outside `docs/reviews/` (`git grep 'crypto-redteam\|crypto red-team skill'` finds none) | `docs/decisions.md:56` (D-048), `CLAUDE.md:47`, `docs/implementation-plan.md:317`, `tools/protected_paths.py:159-165` |
| Red team B1 (c) (row text not approved) | D-048, D-023 and D-029 each end with "*Agent text: this row's wording awaits owner approval (HAG-82).*" CLAUDE.md:47, :100 and plan :317 carry the same marker. The orchestrator asks the owner next | `docs/decisions.md:31`, `:37`, `:56`; `CLAUDE.md:47`, `:100`; plan `:317` |
| Red team B2 (E0.9 needs models that E10.1 builds after it) | E0.9 is done with the spec plus the plan for the formal models, research notes, agent review and red team, and publication. The E10.1 models gate acceptance of the E0.9 ADRs and of anything that builds on them, not E0.9 itself. Same sentence in D-048, CLAUDE.md:47 and plan :317. `architecture.md:223` and `threat-model.md:471` already say "before the code that depends on them is written" and agree | plan `:88`; `docs/decisions.md:56`; `CLAUDE.md:47`; plan `:317` |
| Review S1 (H2-1 still says ask the H4 consultant) | Dated status line: no consultant; input comes from a research note under the D-048 review; the decision stays with the owner | `docs/owner-queue.md:155` |
| Review S2, red team N1 (ADR-0080 says consultant sign-off unchanged) | Accepted text kept; dated note appended | `docs/adr/0080-stand-in-merge-gates.md:28` |
| Review S3 (ADR-0030 to 0038 status lines) | Dated note appended to each status line (line 3); Decision sections untouched | `docs/adr/0030` to `0038`, line 3 |
| Review S4 (new stop trigger) | Marked agent text, awaiting owner approval | `CLAUDE.md:100` |
| Review S5, red team N6 (H11 "From H4 onward") | Now "From H5 onward" | `docs/implementation-plan.md:67` |
| Review nit (next ADR number) | "Next number: 0081" | `docs/adr/README.md:9` |
| Red team N2 (launch vs M3) | "(H5; runs before M3, D-023)" | `CLAUDE.md:47`, plan `:317` |
| Red team N4 (independent agent review not named) | Named | `CLAUDE.md:47` |
| Red team N3 (who reviews edits to the crypto skill) and N5 (minimum comment period) | Owner questions; not decided here. Listed for the orchestrator's ask | — |

`0-change.md` is kept as the record of the first commit; where it names the skill folder, this report supersedes it.

## Checks

- `python3 -m unittest test_protected_paths test_spdx_headers test_pre_commit` (from `tools/`): Ran 159 tests, OK.
- `sh tools/test-commit-msg.sh`: all tests passed. `tools/spdx_headers.py`: passes.
- No absolute local path in the diff.

## Wording that now needs owner approval

| Row | In one plain sentence |
|---|---|
| D-048 (new) | No consultants for now; high-risk crypto work gets a research note, an agent review and red team with crypto expertise from a Claude Skill or a crypto agent, formal models that gate acceptance of the spec's records, and public comment on the spec, with the outside audit kept before launch. |
| D-023 (changed) | No crypto consultants are retained; their review becomes the D-048 review, and outside audits still gate the MVP. |
| D-029 (changed) | High-risk ADRs, and the ADRs that restate `architecture.md`, are accepted after the D-048 review instead of consultant review. |
| `CLAUDE.md:47` (★ merge gate) | High-risk tasks need the D-048 review in place of consultant sign-off. |
| `CLAUDE.md:100` (stop condition 9) | Work stops when agents disagree on the spec or outside comment on the published spec disputes it. |
| plan `:88` (E0.9 deliverable) | The spec task is done with the spec and the plan for its formal models; the models then gate acceptance of the spec's records. |
