# Change note: owner answer E0.1-12 applied (protected by default)

Not a review. A note from the agent that applied the answer, on branch `e0.1-protect-by-default` from `main` at `6592658`.

## The owner's answer

Hive card HAG-59, owner-queue entry E0.1-12. The owner's words (`a`): "Flip: protected by default". The chosen option (`chosen` = 0), as the card showed it: label "Flip: protected by default", detail "Every change gets the second review and red team, except a short light-review list: docs prose that is not a binding or record doc, the regression app own source, and READMEs. Closes the whole class of gaps. More review work per change."

## What changed

- `.github/protected-paths`: inverted. It now holds a short light-review (safe) list; every path not on it is protected. The list, path by path:
  - docs prose: `/docs/research/*.md`;
  - the regression app's own source: `/apps/regression/lib/**/*.dart`, `/apps/regression/test/**/*.dart`, `/apps/regression/integration_test/**/*.dart`;
  - READMEs: `/README.md`, `/apps/regression/README.md`, `/circuits/README.md`, `/core/README.md`, `/infra/README.md`, `/redteam/README.md`, `/sdk/flutter/README.md`, `/sdk/server/README.md`, `/services/README.md`.

  The file also states matching rules M1 to M7 (whole path, file only; anchored patterns, no trailing slash, no negation; without regard to case; regular non-executable files only; not a symlink target; ASCII only; renames off) and the notes for E0.2. The old protected patterns are gone from the file because every one of those paths is now protected by default; they stay in git history and as owner lines in CODEOWNERS.
- `CLAUDE.md`: the two Merge policy bullets (lines 34 and 35) reworded. "Non-protected paths" became "Light-review paths": only the safe list, and a change is light review only if every path it touches is on it. "Protected paths" became every path not on the safe list. The first version of this change dropped the HAG-66 sentence ("A protected path always gets the heavy review, whatever this line says."); that was an agent's assumption (second review B1, red team S2), since the owner chose "Add one sentence now", not "Fix it in the E0.1-12 change". Fix pass 3 put the sentence back, word for word, at the end of line 34 ([3-fix-report.md](3-fix-report.md)). Nothing else in the file changed.
- `.github/CODEOWNERS`: a first line `* @zaru-knowledge/engineering` gives every path an owner. All existing lines are kept in their order; the owner lines (E0.1-1, E0.1-6, E0.1-11) stay last, so they win. Header comments updated.
- `docs/owner-queue.md`: E0.1-12's Blocks line now reads "E0.1 is not done until this is applied in its own change" ("answered and" dropped); an **Applied** line added to E0.1-12; a new Open entry E0.1-14 asks the owner to approve the exact safe list (listed in full) and who the default code owner is; one sentence added to the Open intro.

## Why these paths, and not others

The card's detail names three kinds of path. Each was read narrowly, and anything doubtful was left protected and named in E0.1-14 for the owner:

- **Docs prose that is not a binding or record doc.** Under `docs/`, everything is a binding or record doc (decisions, plan, architecture, product, threat model, ADRs, owner queue, owner docs, reviews, spec), a licence, or the archive (an old plan, with a non-ASCII path). Only `docs/research/` is left. Its notes say "decides nothing", but they feed the owner's decisions; E0.1-14 option C lets the owner drop them.
- **The regression app's own source.** Only Dart files in `lib/`, `test/` and `integration_test/`. Manifests, lock files, licence, `build.yaml`, `analysis_options.yaml`, build hooks (`hook/`), tools and the platform folders can change what is built or run, so they stay protected. The app has no backend layout yet. The tests are the D-025 gate; E0.1-14 flags that light review could weaken them.
- **READMEs.** The nine that exist, by exact path. A pattern for `README.md` at any depth would also cover READMEs in record folders (`docs/adr/README.md` sets the ADR format) and future ones in code folders; E0.1-14 option B offers that wider form to the owner.

## Symlinks and case (from docs/reviews/e0.1-monorepo/)

- No pattern ends in `/` (red team 2, B1). In a safe list a trailing slash would only make less safe, but the rule is kept so the file has one form.
- Rule M1 stops gitignore's "a directory pattern covers its contents" reading: a directory named `README.md` holding `Cargo.toml` stays protected. So git `check-ignore` must not be the matcher for this list.
- Rule M4 makes every symlink, executable and submodule protected wherever it sits; M5 protects a file that a symlink points at, which closes red team 2's N1 (a protected symlink handing edits to its target).
- Rule M3 keeps the owner's E0.1-8 answer (no regard to case). For a safe list it only makes case variants of a safe file safe; a case variant of a protected file is still protected.
- Checked with a short glob-to-regex matcher written to M1 to M3: `README.md`, `readme.MD`, `docs/research/x.md`, `apps/regression/lib/x/y/a.dart` and `apps/regression/test/a_test.dart` are safe; `README.md/Cargo.toml`, `docs/research/sub/x.md`, `docs/decisions.md`, `docs/adr/README.md`, `apps/regression/lib/build.yaml`, `apps/regression/lib/CLAUDE.md`, `apps/regression/pubspec.yaml`, `apps/regression/hook/build.dart` and `core/zaru/README.md` are protected. M4 to M7 need git modes and trees; they are for E0.2 to test.

## Notes for E0.2 (CI)

In `.github/protected-paths`, end of file. In short: list changed paths with `git diff --name-only --no-renames` over the commits that land on main; apply M6, M4, M5, then the case-folded whole-path match; the change is light review only if every path passes; fail closed on an empty, missing or unparsable list; read the list from the base branch, never from the PR; write the matcher directly, not with git `check-ignore`; test the cases listed there; keep release and deploy secrets out of jobs that run safe-path code. The earlier notes on the commit check (N4) and SPDX headers (S4) are kept.

## Still open

- E0.1-14: the owner approves, trims or widens the safe list, and names the default code owner. The branch should not merge before that answer.
- The file is still named `protected-paths` though it now lists safe paths; renaming it would touch every reference and was out of scope.
- This change edits `CLAUDE.md`, `.github/` and `docs/owner-queue.md`, all protected, so it needs the second review and the red-team check before merge. It has not been reviewed yet.
