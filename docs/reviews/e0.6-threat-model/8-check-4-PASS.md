# E0.6 threat model: Check 4 (second review and red-team check of fix 3)

_Written by agent `worker-zaru-e06-check4` for the orchestrator, on branch `e0.6-threat-model`. It reviewed `1c166fb..ac4ff98`: fix 3 (`1e43574`, `bbabe75`, `69b7a26`, `52d5a3c`) and the merge of `main` at `5b97f6b` (`ac4ff98`)._

**Verdict: PASS.** No blocker and no should-fix. Two notes below; neither blocks the merge.

## Checks

1. **Earlier findings.** Every finding of the [red team](5-red-team-FAIL.md) (B1, B2, S1 to S9, N1 to N5) and the [third review](6-third-review-PASS.md) (S1 to S5, N1 to N7) is fixed in the files as [fix report 3](7-fix-report-3.md) says, or queued for the owner: B1's open part as E0.6-38, S8 as E0.6-37, N6 as E0.6-39, B2, S4 and S5 as E0.6-34 to E0.6-36 (answered "research first"). Read in the files: threat-model §1, TB-2, TB-8, TB-10, B-7, C-13, C-8, N-3, N-5, N-8, S-13, §5.7, §7, non-goals, §9 table and E0.9 items 19 to 23; ADR-0030 to 0038 ("Changed by" lines and updated finding lines); ADR-0042, 0043, 0045, 0046, 0047, 0048, 0050, 0056, 0057; adr/README. Third review S5 (`docs/reviews/README.md` row) is left for the orchestrator, as the report says; the row is accurate.
2. **Owner words.** A script read cards HAG-49, HAG-60, HAG-61, HAG-62, HAG-63, HAG-64, HAG-65, HAG-68 and HAG-69 from `tasks.json` (humanQA `q`, `a`, `options`, `chosen`). Every `a` is in `docs/owner-queue.md`, and in ADR-0069 to 0077 (HAG-49's first answer, which asked for a review, has no ADR, correctly). Every chosen option's label and detail (HAG-60, HAG-61) is in both. On the cards with no chosen option, every `q` paragraph and every option's label and detail is in the ADR. Matching ignored blockquote markers, bold markers and line breaks only; the one-line answers and labels also match raw. Every reading is under "How it is applied (agent reading, not owner words)" or marked "agent text"/"agent reading" in the queue, the threat model and fix report 2. The review copies 5 and 6 contain every line of the original message bodies.
3. **Precedence.** Where an owner answer and an older binding doc differ, the threat model §1 and §9, the ADR log README and every restating ADR route it to stop condition 10; none lets either side win silently. ADR-0071, 0072 and 0076 say a task touching the point stops until the docs are edited.
4. **Protected docs.** `git diff main e0.6-threat-model` touches only `docs/adr/`, `docs/owner-queue.md`, `docs/reviews/` and `docs/threat-model.md`. No change to `CLAUDE.md`, `decisions.md`, `implementation-plan.md`, `architecture.md` or `product.md`; the `CLAUDE.md` lines in `1c166fb..ac4ff98` come from `main` (`7887f32`, `1fad2e5`).
5. **Merge of `main`.** Against `main` (`5b97f6b`), the branch removes no line of `docs/owner-queue.md` or `docs/reviews/README.md`. Against the branch side (`52d5a3c`), the only removed line is E0.6-26's "Still open" line, which is extended with a note that the E0.1 answers bear on part (d) and that no answer is assumed.
6. **Merge with `main`.** `main` is the merge base (`5b97f6b`); `git merge-tree --write-tree main e0.6-threat-model` is clean. All relative links in the changed Markdown files resolve.

## Notes

- **N1. ADR-0077, Consequences, second bullet.** "The plan must move zero-knowledge authorization from M6 into M3" follows from the agent reading above it, not from an option the owner chose; the owner's second answer ("zero knowledge is important to be to get correct earlier") names no option, and the first option on that card also designs it in E0.9 now. The reading is labelled and the plan edit is only listed (fix report 2, plan item 13, marked agent reading). Whoever makes that plan edit should have the owner confirm the M3 placement first, since it changes scope and cost.
- **N2. ADR-0072, "How it is applied".** "as the card said ("I bring you the text")" quotes option 1's detail, which the owner did not choose. Harmless: the D-005 wording goes to the owner under stop condition 3 in any case.

## Not checked

- ADRs 0001 to 0029 and 0039 to 0041, 0044, 0049, 0051 to 0055, 0058 to 0068 beyond links (unchanged by fix 3 except as listed above).
- Owner words on cards other than the nine named in the dispatch (earlier reviews ran that check).
- Nothing outside the repo.
