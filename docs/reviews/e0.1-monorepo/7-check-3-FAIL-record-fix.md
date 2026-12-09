# Check 3 of `e0.1-monorepo`, and the fix it asked for

## Check 3 report

Reviewer: check 3. Range reviewed: `ddd40ac..1fad2e5` (the fixes for reports 4 and 5, and the E0.1-13 change). Verdict: FAIL, on the record only. Below is the `body` of its report, word for word; it held no absolute local paths, so no placeholder was needed.

```text
VERDICT: FAIL on e0.1-monorepo @ 1fad2e5. One blocker, and it is about the record, not the code. I changed nothing, merged nothing and pushed nothing. The main checkout is still on main ea0b3f9, with .claude/ untouched.

BLOCKER
B1. Owner answer E0.1-12 is recorded as unanswered. In tasks.json, HAG-59 has a = "Flip: protected by default" (chosen [0], answeredAt 2026-12-09T14:59:50Z). Commit 1fad2e5 was made at 18:32Z, about 3.5 hours later, and three places on the branch still call the question open:
 - docs/owner-queue.md:102-121: the entry sits under ## Open, and :121 says "Answer: none yet (2026-12-09)".
 - docs/owner-queue.md:138 (E0.1-13 Agent reading): "E0.1-12 is still open and may rewrite both bullets."
 - docs/reviews/e0.1-monorepo/6-owner-answer-E0.1-13.md:16: "E0.1-12 ... is unanswered".
 Merging would put a false record of the owner's answers on main. docs/owner-queue.md is protected and owned by the owner. It looks like fix 6 applied HAG-66 (answered at 14:59:26Z) but missed HAG-59, answered 24 seconds later.
 Smallest fix: move E0.1-12 to ## Answered. Quote the owner's words "Flip: protected by default", and quote the option's detail word for word: "Every change gets the second review and red team, except a short light-review list: docs prose that is not a binding or record doc, the regression app own source, and READMEs. Closes the whole class of gaps. More review work per change." Add an Agent reading line saying the answer is not applied on this branch yet. Correct :138 and 6-...md:16 to match. The fix is mechanical, but it edits a protected path, so a short re-check is needed (it can be narrow).
 OWNER DECISION NEEDED (or yours, if you judge it to be sequencing): should the flip go into e0.1-monorepo before merge, or into its own follow-up change? The queue's "when answered, it gets its own change" (:121) was written by an agent, and the owner never said when. My recommendation: a follow-up change. This branch only makes main stricter than it is today, and the flip has to define the exact light-review list, which is a protected CLAUDE.md edit and needs its own red team. The card's text already says agents make that edit.

SHOULD-FIX
S1. docs/reviews/README.md (e0.1-monorepo row) and docs/reviews/e0.1-monorepo/README.md:13 still say "fixes ... not yet reviewed", and neither lists file 6. The next passing reviewer updates both. Not a blocker.

CHECKED AND HOLDING
(1) Earlier blockers and should-fix items, all closed:
 - Second review B1 and red team 2 B3: CLAUDE.md:35 names the widened list and says .github/protected-paths is the full list.
 - Second review B2: E0.1-2 to -5 quote the owner and keep agent readings on separate lines.
 - S1: no merge conflict. S2: the stale WAITING text is gone. S4: E0.1-11 is applied in CODEOWNERS.
 - Red team 2 S3 and N3: the hook now judges the stored subject, and the description must start with printable ASCII.
 - Symlink reproduction, in a scratch repo from git archive 1fad2e5: symlinks .cargo -> tools/cargo-cfg, docs/spec -> ../redteam/s and docs/adr -> ../redteam/a now all MATCH under git check-ignore with core.ignorecase=true and the branch list.
 - Hook-install reproduction: fresh clone, hook installed by copying as the README says. An evil branch adds an executable tools/git-hooks/post-checkout; checking it out and back writes nothing. Control: with core.hooksPath=tools/git-hooks the hook RAN. Real git with the copied hook: --cleanup=verbatim '#wip x' gives rc 1; 'feat(core): ok' gives rc 0.
 - sh tools/test-commit-msg.sh: all tests passed. cargo build --locked --offline in core/: OK.
(2) New holes: none beyond E0.1-12's known groups.
 - Case variants match: Core/X, .GITHUB/x, docs/Spec, docs/ADR, docs/OWNER-QUEUE.md, Claude.md, x/y/.CARGO, KeyStore.dart.
 - CODEOWNERS order is right: owner lines last, last match wins.
 - Only one non-100644 file: tools/git-hooks/commit-msg (100755). No symlinks, no submodules.
 - The branch adds no build.rs and no dependencies. .gitignore adds only /core/target/.
 - Still UNMATCHED, and all in E0.1-12's groups, which the owner's flip will close: sdk/flutter/android/gradlew, tools/git-hooks/commit-msg, docs/architecture.md, .claude/settings.json, nested CLAUDE.md, services/identity-old.
(3) Owner words: every `a` of HAG-8/9/10/11/12/16/52/53/55/56/57/66 is quoted character for character in the queue (script check). Where a chosen detail is quoted, it matches too. No agent-made rule is presented as owner policy, except that the E0.1-12 status is wrong (B1). Recorded reviews 4 and 5 match god's .done bodies word for word, apart from the disclosed path placeholders.
(4) main ea0b3f9 is an ancestor of the branch. git merge-tree --write-tree main e0.1-monorepo is clean. git diff --check is clean.

NOT CHECKED: GitHub's own CODEOWNERS matching and the team slug (offline).
```

## Fix (commit after `1fad2e5`)

Not a review. A note from the agent that made the fix.

- B1: `docs/owner-queue.md` moves E0.1-12 from Open to Answered, quoting the owner's words and the chosen option's label and detail character for character from hive card HAG-59 (answered 2026-12-09T14:59:50Z). Its Agent reading says the flip is not applied on this branch: it is applied in its own follow-up change after this branch merges.
- Check 3's "owner decision needed" (flip before merge, or in a follow-up change): god, the hive orchestrator, judged it sequencing and chose the follow-up change, for the reasons check 3 gave: this branch only makes `main` stricter than today, and the light-review list needs its own red team. The owner did not decide the timing; the queue entry says so.
- B1, second and third places: the E0.1-13 Agent reading in `docs/owner-queue.md` and line 16 of note 6 no longer call E0.1-12 open.
- S1: `docs/reviews/README.md` and this folder's README now list note 6 and this note, and say check 3 reviewed `ddd40ac..1fad2e5`.

This fix edits `docs/owner-queue.md`, a protected path, so it needs a narrow re-check before merge. It has not been reviewed yet.
