# Fix report: protected by default (E0.1-12), fix pass 3

Fixes every finding of the second review ([2-review.md](2-review.md)) and the red team ([2-redteam.md](2-redteam.md)). Branch `e0.1-protect-by-default` at `7360c11`, with the review branch (`950ad99`) merged in; both sit on `677a180`. Fixer: worker-zaru-flip-fix1 (temp). Owner words read by script from hive `tasks.json`: HAG-66 (E0.1-13) and HAG-71 ("Zaru E0.1-14"). Line numbers are on the fixed tree.

## Findings and where they are fixed

| Finding | Fix | Line(s) |
|---|---|---|
| Review B1: owner's HAG-66 sentence removed | Sentence put back word for word at the end of the line: "A protected path always gets the heavy review, whatever this line says." Change note now says the removal was an assumption and is undone. | `CLAUDE.md:34`; `1-change.md:17` |
| Review S1: plan states the old merge policy | The two sub-bullets replaced by one pointer to `CLAUDE.md`'s Merge policy. Nothing else in the plan changed. | `docs/implementation-plan.md:288` |
| Review S2: root README describes the old list | "Every path is protected except the light-review list in .github/protected-paths." | `README.md:32` |
| Review S3: E0.1-14 option B's con hid option A's risk | The entry now copies HAG-71, whose question (a) carries the README note for the whole list; the safe-list item 3 also names the five READMEs at the top of code folders. | `docs/owner-queue.md:345`, `:397` |
| Review N1: card and queue differ | Closed by the queue rewrite below (the card now leads). | `docs/owner-queue.md:335-402` |
| Red team B1: `flutter_test_config.dart` on the safe list | New rule M8a: that file name is protected anywhere. Header and E0.2 algorithm name M8; checker tests added for the three reproduced paths. | `.github/protected-paths:32`, `:73-87`, `:123`, `:144-147` |
| Red team S1: other build-time Dart under safe patterns | M8b: any `hook`, `tool`, `bin` or `test_driver` folder segment; M8c: `build.yaml` anywhere and any `.dart` a `build.yaml` names; M8d: anything below a folder (other than the repo root and `apps/regression/`) that holds its own `pubspec.yaml`. Checker tests added for each. | `.github/protected-paths:81-87`, `:147-155` |
| Red team S2: owner sentence removed; `CLAUDE.md` gloss wider than the list | Sentence restored (as review B1). Gloss now names what the list holds: the research notes, Dart files in the regression app's `lib`, `test` and `integration_test`, and nine READMEs named one by one, and says the rules protect some files even there. Only line 34 changed. | `CLAUDE.md:34` |
| Red team S3: nested `CLAUDE.md` owned by the team in CODEOWNERS | Left as is, per dispatch: HAG-71 question (b) option 3 offers the owner every `CLAUDE.md` at any depth. | `.github/CODEOWNERS` unchanged; `docs/owner-queue.md` (b) option 3 |
| Red team S4: M5 and M6 edge cases | M5: resolve targets from the link's folder, normalise `.` and `..`, follow chains; absolute, out-of-repo, looping or unresolvable targets protect the whole change (fail closed). M6: control bytes (below 0x20, 0x7F) protected too. M7: `git diff -z`, split on NUL. E0.2 note: compare with a full match (`re.fullmatch` or `\A...\Z`), never `$`. Tests added. | `.github/protected-paths:57-72`, `:123-127`, `:155-158` |
| Owner queue E0.1-14 | Question (a), question (b) and all six options copied from card HAG-71 by script and checked by script, line for line; the card's recommended options marked; matching rules updated for M8; stays _open_. The old A to D options are gone because the card offers different ones. | `docs/owner-queue.md:335-402` |

## Checks run

- `git diff -U0` on `CLAUDE.md`: one hunk, line 34 only. Line 35 already matched the list, so it was left alone.
- A matcher written to M1 to M3, M6 and M8a/b/d (Python, `re.fullmatch`): the seven red-team paths for M8a and M8b, `README.md` plus newline and `apps/regression/lib/a<newline>b.dart` are protected; a `.dart` beside a nested `pubspec.yaml` is protected; `README.md`, `apps/regression/lib/x/y/a.dart`, `apps/regression/test/a_test.dart` and `docs/research/x.md` stay safe; `docs/research/sub/x.md`, `README.md/Cargo.toml` and `core/zaru/README.md` stay protected. M4, M5, M7 and M8c need git trees; they are for E0.2.
- Owner-queue text: every non-empty line of both card questions, labels and details is found verbatim in the entry. The card writes `app`s` and `GitHub`s` with a backtick; it is kept as the card has it.
- No edits to `docs/decisions.md`; nothing deleted; no outside requests.

## Still open

- E0.1-14 (HAG-71) waits for the owner; the branch should not merge before that answer.
- This pass edits protected paths, so it needs its own second review and red-team check.
