# Second review: protected by default (E0.1-12) — FAIL

Independent second review of branch `e0.1-protect-by-default`, one commit `677a180` on `main` `6592658`. Reviewer: worker-zaru-flip-review (temp). The change itself was not edited.

Owner words were read from the hive's `tasks.json` (`a`, `chosen`, option text): HAG-59 (E0.1-12), HAG-66 (E0.1-13), HAG-57 (E0.1-11) and HAG-71 ("Zaru E0.1-14", still open). Earlier findings read: `docs/reviews/e0.1-monorepo/`.

## Verdict

**FAIL**: one blocker. The rest of the change is sound.

## Blocker

**B1. The change removes the sentence the owner chose in E0.1-13 (HAG-66), and the owner did not agree to that.** `CLAUDE.md:34`.
- Owner answer HAG-66: `a` = "Add one sentence now", `chosen` = [1]. The sentence: "A protected path always gets the heavy review, whatever this line says." The owner was offered option 0, "Fix it in the E0.1-12 change … that change rewrites this line to match", and **did not choose it**.
- `677a180` drops the sentence and the change note calls it "replaced". No owner answer says the sentence ends when E0.1-12 is applied. Treating it as superseded is an agent's assumption (D-028).
- The record is now wrong too: the E0.1-13 "Agent reading" (`docs/owner-queue.md:1636`) still says the sentence is in `CLAUDE.md`.
- The sentence still does a job. `docs/implementation-plan.md:288` still gives "docs" and "tooling" the light review (see S1). The sentence is the line that overrides that.
- **Smallest fix:** add the sentence back, word for word, at the end of `CLAUDE.md:34`. The change then still touches only lines 34 and 35. Change "replaced" in `1-change.md` to match. If the sentence should go, ask the owner in E0.1-14. Do not remove it first.

## Should-fix

**S1. The plan still states the old merge policy.** `docs/implementation-plan.md:288-289`
- Line 288: "*Non-protected paths* (UI, docs, examples, tooling, infra modules) auto-merge …".
- Line 289 lists a short protected set.
- Both lines now contradict `CLAUDE.md:34-35`, so an agent could cite the plan to skip the heavy review (stop condition 10).
- The contradiction was already on `main`, but the flip turns it into a direct conflict.
- **Smallest fix:** replace both bullets with one line: "Merge policy: see `CLAUDE.md`; `.github/protected-paths` holds the light-review list; every other path is protected." This is a protected edit, so it needs the same review as this change. If it is out of scope here, raise it in the owner queue.

**S2. The root README describes the old list.** `README.md:32`
- It says "Protected paths are listed in .github/protected-paths". That file now lists the paths that are **not** protected.
- **Smallest fix:** "Every path is protected except the light-review list in [.github/protected-paths](.github/protected-paths)."

**S3. E0.1-14 option B's downside describes risk that option A already carries.** `docs/owner-queue.md:349`
- Option B's con says "a README inside a code folder (for example `core/` or `sdk/`) can tell agents how to treat that code and would get the light review".
- The proposed list (option A) already makes `/core/README.md`, `/circuits/README.md`, `/sdk/flutter/README.md`, `/sdk/server/README.md` and `/services/README.md` light review.
- So the owner may read A as safe from that risk when it is not.
- **Smallest fix:** add this to A's con: "five of the nine READMEs sit at the top of code folders (`core`, `circuits`, `sdk/flutter`, `sdk/server`, `services`) and can steer agents working there". Narrow B's con to "READMEs deeper in code folders, and new ones".

## Notes (no change needed on the branch)

**N1. The hive card HAG-71 does not match queue entry E0.1-14.** For god to fix on the card, not on the branch.
- The card's question (b) offers two options; the queue offers three (C, "the team plus your own line for some docs", is missing).
- The card says READMEs are "the root one and one per top folder (9 files)". Two of the nine are `sdk/flutter` and `sdk/server`, which are not top folders, and `docs`, `tools`, `apps` and `.github` have none.
- The owner answers on the card, so the card should match the queue.

**N2. CODEOWNERS now gives the team docs that had no owner before.** `docs/architecture.md`, `docs/product.md`, `docs/threat-model.md`, `docs/owner/` and `docs/reviews/` now go to the team through the `*` default. Before this change they had no code owner, so no one loses review rights. E0.1-14 (b) asks the owner about this openly. Fine as long as the branch waits for that answer, as the change note says it will.

## Checks asked for

| Check | Result |
|---|---|
| Applies HAG-59 exactly | **Yes.** `a` "Flip: protected by default", `chosen` [0], quoted word for word in `.github/protected-paths:13-18`, the E0.1-12 entry and `1-change.md`. Every path is protected unless it is on the safe list. |
| HAG-66 superseded | **No.** See B1: the owner chose "Add one sentence now", not "Fix it in the E0.1-12 change". |
| HAG-57 / E0.1-11 owners kept | **Yes.** `LICENSE*`, `/docs/owner-queue.md` and `/docs/adr` belong to `@tnghieu` (CODEOWNERS:100-102). `/docs/implementation-plan.md` belongs to the team (:87). The E0.1-1 and E0.1-6 owner lines are kept (:96-99). |
| `CLAUDE.md` changes only lines 34-35 | **Yes.** `git diff -U0 6592658 677a180 -- CLAUDE.md` shows one hunk, `@@ -34,2 +34,2 @@`. The problem is what line 34 dropped (B1), not where the change sits. |
| Safe list stays within the card's detail | **Yes, narrower.** The detail says "docs prose that is not a binding or record doc, the regression app own source, and READMEs". The list is `/docs/research/*.md` (4 files, one level), Dart files only under the regression app's `lib`, `test` and `integration_test` (none exist yet), and 9 READMEs by exact path (all 9 exist; `docs/adr/README.md` and `docs/reviews/**/README.md` are left out). Nothing outside the three kinds. Two judgement calls are put to the owner openly: research notes as "prose", and tests as "own source". |
| E0.1-14 plain and honest | **Mostly.** Every path is listed, the matching rules are summarised, the paths left protected are named, options have pros and cons, and the answer is marked _open_. One misleading con (S3). |
| CODEOWNERS order lets owner lines win | **Yes.** GitHub applies the last matching line. `*` is the first rule (:37). Team `/.github` (:91) is above owner `/.github/CODEOWNERS` and `/.github/protected-paths` (:98-99). Team `/core` and `/circuits` (:40-41) are above owner `LICENSE*` (:100). The owner lines are the last 7 lines of the file. |

Also checked:
- The matching rules M1 to M7 keep the earlier red-team fixes: no trailing `/` (red team 2 B1), a symlink target is protected (N1), non-ASCII paths are protected (N2), case is ignored (E0.1-8), and renames are turned off (N2).
- The E0.2 notes say to read the list from the base branch and to fail closed (protect everything) if the list is empty or cannot be read.
- No build or test was run: the change touches docs and config only.
