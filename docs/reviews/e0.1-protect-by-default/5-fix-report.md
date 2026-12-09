# Fix report: protected by default (E0.1-12), fix pass 5: owner answers to E0.1-14

Applies the owner's answers on hive card HAG-71 (owner queue E0.1-14). Branch `e0.1-protect-by-default` at `2ec0e70` plus the check 4 record (`ffdfa94`). Fixer: worker-zaru-flip-fix2 (temp). Owner words read by script from hive `tasks.json`, both `humanQA` entries of HAG-71.

## Owner words

- (a) answer "Trim it" (answered 2026-12-09T20:11:28.898Z, chosen option index 2). Label "Trim it", detail "Remove the regression app code (and/or research notes); say which in your answer. Recommended: remove the regression app code." The answer does not say which.
- (b) answer "The Engineering team" (answered 2026-12-09T20:11:07.435Z, chosen option index 0). Label "The Engineering team", detail "`@zaru-knowledge/engineering` approves by default."
- Agent reading (god): the owner picked the recommended trim; research notes stay; the owner may say otherwise.

## Final safe list

`/docs/research/*.md` and nine READMEs by exact path: `/README.md`, `/apps/regression/README.md`, `/circuits/README.md`, `/core/README.md`, `/infra/README.md`, `/redteam/README.md`, `/sdk/flutter/README.md`, `/sdk/server/README.md`, `/services/README.md` (`.github/protected-paths:83-96`).

## Changes

| File | Change |
|---|---|
| `.github/protected-paths` | STATUS records answer (a) and the agent reading (`:20-27`). The three regression-app Dart patterns and their comment block are gone; the README block is now item 2. The "never on the safe list" header now says every code path, the regression app's included (`:32-38`). |
| `CLAUDE.md:34` | The gloss names exactly the remaining list: "today the research notes `docs/research/*.md` and nine READMEs named one by one"; "even inside these folders" became "even on that list", since no folder pattern holds code now. The owner's HAG-66 sentence is unchanged, word for word. Nothing else in `CLAUDE.md` changed. |
| `docs/owner-queue.md` | E0.1-14 moved to Answered, above E0.1-12. Both answers are quoted. The card's later paragraph ("Update after two attack checks") and the reworded option 3, both in place when the owner answered, are copied word for word, and the earlier wording is kept and marked as earlier. E0.1-12's Applied line now names the final list and the default owner. |
| `.github/CODEOWNERS` | First rule line `* @zaru-knowledge/engineering` confirmed (line 37); no rule changed. The comment that said (b) was still open now quotes the answer. |

## Rules removed, and why

- **M8 (a to d)**: test-runner config (`flutter_test_config.dart`), `hook`/`tool`/`bin`/`test_driver` folders, `build.yaml` and the Dart it names, nested packages. Every clause guarded Dart files under the regression app's safe patterns. The remaining safe paths are Markdown files: one folder level of `docs/research` and nine exact README paths. None can be a Dart file, a `build.yaml` or sit in those folders, so M8 can never fire. The header line and the E0.2 algorithm step that named M8 are gone too.
- **M8 checker tests**: the `flutter_test_config.dart`, `hook`, `tool`, `bin`, `test_driver`, builder and nested-`pubspec.yaml` cases, and `apps/regression/lib/build.yaml`. All are now protected by default and are no longer edge cases. They are replaced by: `docs/research/sub/a.md` (protected, one level only), and `apps/regression/lib/main.dart` and `apps/regression/test/a_test.dart` (protected, off the list). The executable, rename and newline tests now use `docs/research/` paths.
- **E0.2 note "CI jobs that run safe-path code must hold no release or deploy secrets"**: it existed for the regression app's tests. No safe path is code now.
- **Not added: check 4's generated-Dart note (S1) and its M8e/`build.*.yaml` fix (B1).** Both covered regression-app Dart on the safe list. That Dart is now protected by default, so check 4's B1 and S1 no longer apply.
- **Kept:** M1 to M7, unchanged. M2 still defines `**/`, although no remaining pattern uses it. I left it as it is because the dispatch said to keep M1 to M7.

## Open: for the next check

- **`/docs/research/*.md` matches `docs/research/CLAUDE.md`, and also `AGENTS.md`.** The file's own header says "CLAUDE.md at any depth" is never safe, and E0.1-12 lists a nested `CLAUDE.md` as something that steers agents. Today the folder holds only four research notes, so nothing is exposed yet. But a light-review change could add an agent instruction file there. This was already true before this pass: the pattern was the same in the first proposal. I did not add a rule, because the dispatch scoped the rules to the trim. I also did not keep the checker test I first drafted for this, because under the current rules it would pass as SAFE. Options: (1) a rule that protects agent instruction file names (`CLAUDE.md`, `AGENTS.md`) wherever they sit, which is stricter and keeps the owner's list; (2) state it as a known gap for E0.2. Recommendation: (1). It only narrows the list and matches the header.
- This is a protected edit (`.github/`, `CLAUDE.md`, `docs/owner-queue.md`), so it needs its own second review and red-team check before merge.

## Follow-up: agent instruction files (rule M8)

The first Open item is fixed by option (1). `.github/protected-paths` gets a new matching rule, M8: after folding to lower case, a path is protected if its file name is `claude.md`, `agents.md`, `gemini.md` or `.cursorrules`, or if any folder in it is named `.claude` or `.cursor`, at any depth and whatever list the path falls in. The E0.2 algorithm now applies M8 before the safe list. New checker tests: `docs/research/CLAUDE.md`, `docs/research/claude.MD`, `docs/research/AGENTS.md`, `docs/research/Gemini.md`, `docs/research/.cursorrules`, `docs/research/.claude/a.md`, `docs/research/.Cursor/rules.md` and `.claude/README.md` are protected; `docs/research/claude-notes.md` and `docs/research/agents-survey.md` stay safe, because M8 matches whole names only. The safe list itself is unchanged. The rule only narrows what is safe. The second Open item still applies: this edit needs its own second review and red-team check.
