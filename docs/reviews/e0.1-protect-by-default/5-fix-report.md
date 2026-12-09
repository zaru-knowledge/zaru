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

## Follow-up 2: M8 matches name prefixes (check 3)

Check 3 (FAIL) found that M8's exact name list missed `CLAUDE.local.md` and `AGENTS.override.md`; listing names one by one keeps missing variants. Fixer: worker-zaru-flip-fix4 (temp), on `a5835d1`.

- **`.github/protected-paths`, M8** now matches prefixes, after folding to lower case: (a) a file name that starts with `claude`, `agents`, `agent.`, `gemini`, `copilot`, `cursor`, `windsurf`, `cline` or `codex`; (b) any folder in the path named `.claude`, `.cursor`, `.github`, `.codex`, `.gemini`, `.windsurf` or `.vscode`; at any depth, before and regardless of the safe list.
- **Clause (c), added by me:** the same prefixes also match a file name with one leading dot removed. Without it, `.cursorrules`, which the earlier M8 protected and which has a checker test, would fall out of the rule (it starts with `.`, not `cursor`). It also covers `.clinerules`, `.windsurfrules` and `.codex`. It only narrows the safe list.
- **Accepted cost:** harmless names such as `claude-notes.md` and `agents-survey.md` are protected now. The two old "safe control" tests are now protected cases.
- **New checker tests:** `docs/research/CLAUDE.local.md`, `docs/research/AGENTS.override.md`, `docs/research/agents.md`, `docs/research/Gemini.MD` and `docs/research/copilot-instructions.md` are protected; `docs/research/pq-signatures.md` stays safe. All earlier M8 cases stay protected. I checked every case by hand against a short reference matcher; it is not committed, since the checker is E0.2's.
- **`docs/research/` today** holds no file that M8 now protects, so no current safe path changes depth.
- **`docs/owner-queue.md`:** check 3 S1: E0.1-14's Applied line no longer says only that M8 was removed; it says the old M8 went and a new M8 protects agent instruction files by name prefix. Check 3 N1: the Open preamble now says E0.1-14 was answered on 2026-12-09, not that it is open.
- Still a protected edit: it needs its own second review and red-team check before merge.

## Follow-up 3: research note names (check 4)

Check 4 (FAIL) found that `docs/research/QWEN.md` passed as light review, and so did `CRUSH.md`, `GROK.md` and `WARP.md`: a prefix list keeps missing new agent tools. This pass fixes the class, not the names. Fixer: worker-zaru-flip-fix5 (temp), on `9f5a3a3`.

- **`.github/protected-paths`, new rule M9:** a path that matches `/docs/research/*.md` is safe only if its file name, exactly as committed (case-sensitive, not folded by M3), fully matches `^[a-z0-9]+(-[a-z0-9]+)+\.md$`: lowercase letters, digits and hyphens, at least one hyphen. Agent instruction files usually have single-word names, so the hyphen requirement protects them whatever the tool. It also protects lowercase `qwen.md`, which matters because macOS file systems are case-insensitive. M3 now names M9 as its one exception; the safe list's item 1 and the E0.2 algorithm step name M9 too.
- **M8 stays as the backstop**, with `qwen`, `crush`, `grok` and `warp` added to its prefix list in (a). The rule text now says M9, not the prefix list, is what keeps agent files out of the research notes.
- **New checker tests:** `docs/research/QWEN.md`, `qwen.md`, `crush.md`, `Grok.md`, `WARP.md`, `notes.md` and `Pq-Signatures.md` are protected; `docs/research/pq-signatures.md` and `docs/research/host-app-trust.md` are safe. I checked every case, and the four current research notes (`host-app-trust.md`, `pairing-k-data.md`, `plan-simplification.md`, `strict-channel.md`), by hand against a short reference matcher; all four current notes stay safe. The matcher is not committed, since the checker is E0.2's.
- **`docs/owner-queue.md`:** E0.1-14's Applied line names the four new M8 prefixes and M9.
- **`CLAUDE.md:34`:** the gloss said "the research notes `docs/research/*.md`", which is now wider than the rule, so it now reads "the research notes `docs/research/*.md` whose names are lowercase letters, digits and hyphens with at least one hyphen". The owner's HAG-66 sentence is unchanged, word for word. Nothing else in `CLAUDE.md` changed.
- Still a protected edit: it needs its own second review and red-team check before merge.
