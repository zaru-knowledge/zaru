# Consultants replaced (HAG-82): owner answers applied

- **Pull request:** #10, branch `consultants-replaced`. Main `1561bc3` (with the crypto red-team skill, PR #11) merged first, then one commit.

| Owner answer (HAG-82, word for word) | Applied | Where |
|---|---|---|
| "Approve the wording" (2026-12-10T05:22:41Z), on the wording in [2-fix-report.md](2-fix-report.md) | The "awaits owner approval" markers are replaced by the approval, quoted with its time. The approved text is kept as it was | `docs/decisions.md` D-023, D-029, D-048; `CLAUDE.md` merge policy and stop condition 9; `docs/implementation-plan.md` "The D-048 review" |
| "Yes, treat skill changes as high-risk" (question: "Should changes to the crypto red-team skill itself get the full high-risk review?") | Any change under `.claude/skills/crypto-redteam/` gets the ★ gates, whatever the task. The checker lists such paths as "star gates REQUIRED" (text) and "Star gates required" (Markdown), comparing without regard to case like the safe list. Two tests added | D-048 (sentence and Why); `CLAUDE.md` merge policy (new bullet); plan "The D-048 review"; `tools/protected_paths.py` (`STAR_PATH_PREFIX`, `star_paths`, both renderers); `tools/test_protected_paths.py` |
| "What do you mean by this" (on the comment-period question) | Not a choice. Recorded as open entry HAG82-1 with a plain rewording, options and a recommendation | `docs/owner-queue.md`, section "Open" |

The card summary of the approved wording said formal proofs come "before the spec is approved"; the approved text says the E10.1 models gate acceptance of the E0.9 ADRs and of anything built on them. The approved text is kept.

**Second commit (comment period):** the owner answered the reworded question "No fixed wait" (2026-12-10T05:25:53Z; option detail "approve once our checks pass; fix later comments as they come"). D-048 gains that sentence, quoting the option detail; `CLAUDE.md` merge policy says "with no fixed wait (HAG-82)"; HAG82-1 moves to "Answered" in `docs/owner-queue.md`.

**Rows awaiting owner wording approval:** none. The comment-period sentence in D-048 is the owner's chosen option detail, word for word.
