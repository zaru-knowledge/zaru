# Check 4: second review and red-team re-check of fix pass 3 (E0.1-12) — FAIL

Combined independent second review and red-team re-check of branch `e0.1-protect-by-default` at `2ec0e70`, fix diff `677a180..2ec0e70` (the two check commits `950ad99` and `7360c11`, merge `1b5f188`, fix `2ec0e70`). Reviewer: worker-zaru-flip-check2 (temp), 2026-12-09. The change itself was not edited. Owner words read by script from the hive `tasks.json`: HAG-59, HAG-66, HAG-57, HAG-71. Not merged: the merge waits for the owner's answer on HAG-71.

## Verdict

**FAIL: one blocker (B1), one should-fix (S1).** Every finding from both earlier checks is fixed. Checks 3, 4 and 5 pass. B1 is a new break that I reproduced end to end. Under the `CLAUDE.md` merge policy ("Any reproducible red-team break blocks the merge"), it blocks the merge.

## Blocker

### B1. A safe Dart file that a protected test-config or build-time file imports, or pulls in as a `part`, runs as test-runner config but gets only the light review

- **Where:** `.github/protected-paths:73-87` (rule M8) and the safe patterns `:103-104`. The owner sees this claim at `docs/owner-queue.md:348` and `:398`.
- **Attack (two steps):**
  1. A heavy-reviewed change adds `apps/regression/test/flutter_test_config.dart` (protected under M8a). Its only job is to hand off to a shared helper: `import 'support/harness.dart'; … testExecutable(testMain) => runHarness(testMain);`. In another form it holds only `part 'support/cfg_part.dart';`. Both forms look harmless to a reviewer.
  2. From then on, `test/support/harness.dart` or `test/support/cfg_part.dart` decides whether any test runs. Both paths match `/apps/regression/test/**/*.dart`, and no M8 clause touches them, so they are **SAFE**. A light-review edit there turns off the D-025 gate, which is the same effect as the red team's B1.
- **Reproduced** in a scratch package (`flutter create -t package`, Flutter on this Mac). `test/ftc_test.dart` holds `expect(1, 2)`:
  - with no config file: `flutter test` exits 1;
  - with the red team's config file: exits 0, "All tests passed!" (the old B1 still works in Flutter; the M8a matcher now protects the file, see below);
  - B-step 1, a config file that calls `runHarness`, with a helper that calls `testMain`: exits 1;
  - B-step 2, **only the helper edited** so that it never calls `testMain`: exits 0, "All tests passed!";
  - C, the config file holds only `part 'support/cfg_part.dart';` and the part file defines `testExecutable`: exits 0.
- **The same gap at build time:** `apps/regression/hook/build.dart` (protected under M8b) that imports `package:regression/src/x.dart` runs that safe file at build time. A builder named only in `build.release.yaml` (build_runner reads `build.<name>.yaml` under `--config <name>`) is not covered by M8c, which names only `build.yaml`. The matcher marks `apps/regression/lib/src/release_builder.dart` SAFE.
- **Why this is a break and not an owner choice:** the card text the owner is asked to approve says "Always protected, even inside those folders: … test-runner config files … and anything that runs at build time" (`owner-queue.md:348`). With this gap, that sentence is false.
- **Smallest fix:** in `.github/protected-paths`, add to M8:
  > e. it is a .dart file that a file protected by M8a, M8b or M8c imports, exports or includes as a `part`, directly or through other such .dart files (resolve relative and `package:regression/` URIs; an unresolvable URI protects the whole change).

  Then widen M8c to `build.yaml` **or `build.*.yaml`**. Add three tests to the checker list: the helper, the part file, and `hook/build.dart` importing `package:regression/…`. Finally, append "and the Dart files they import" to the rule summary at `owner-queue.md:398`. The card text at `:348` stays word for word, because the fix makes it true. This is a protected edit, so it needs its own check.

## Should-fix

### S1. Generated Dart files are on the safe list
- **Where:** `.github/protected-paths:102-103`. The matcher marks `lib/src/model.g.dart`, `test/mocks.mocks.dart` and generated `lib/l10n/app_localizations.dart` SAFE. Their sources (`build.yaml`, `l10n.yaml`, `*.arb`) are protected.
- **Risk:** a light-review hand edit can make the generated code differ from what its protected source would produce. This is no worse than editing ordinary safe Dart in `lib`, so it is not a break, but the review never sees the mismatch.
- **Smallest fix:** add a note for E0.2: "CI regenerates generated Dart files (`*.g.dart`, `*.mocks.dart`, l10n output) and fails on any difference."

## Earlier findings: all fixed

| Finding | Status | Evidence |
|---|---|---|
| Review B1 / red team S2: HAG-66 sentence removed | Fixed | `CLAUDE.md:34` ends with "A protected path always gets the heavy review, whatever this line says.", matching the HAG-66 option detail character for character. `1-change.md:17` corrected. |
| Review S1: plan states the old policy | Fixed | `docs/implementation-plan.md:288`: one pointer line. The ★ sign-off still appears at `CLAUDE.md:38-40`. |
| Review S2: README | Fixed | `README.md:32`. |
| Review S3: option A's README risk | Fixed | The card's note sits in question (a) (`owner-queue.md:345`), and the five code-folder READMEs are named at `:397`. |
| Review N1: card and queue differ | Fixed | Check 4 below. |
| Red team B1: `flutter_test_config.dart` | Fixed for the file itself | M8a. Matcher: `test/`, `integration_test/`, `test/sub/` and `test/Flutter_Test_Config.dart` are all PROTECTED. A file it imports is not (B1 above). |
| Red team S1: `hook/`, `tool/`, `bin/`, `test_driver/`, `build.yaml`, nested `pubspec.yaml` | Fixed | Matcher: `lib/fixture_pkg/hook/build.dart`, `test/fixtures/pkg/tool/gen.dart`, `lib/x/bin/main.dart`, `integration_test/test_driver/app.dart` (M8b); `lib/build.yaml` and the builder it names (M8c); `test/fixtures/pkg/a.dart` beside a nested `pubspec.yaml` (M8d): all PROTECTED. |
| Red team S3: nested `CLAUDE.md` owner | Left to the owner, as intended | HAG-71 (b) option 3. |
| Red team S4: M5, M6 edge cases | Fixed | `.github/protected-paths:57-72`, `:125`. |

## Attempted bypasses that failed (rules M1 to M8 hold)

Each was run through the matcher (prefixed `apps/regression/` where relevant):
- `analysis_options.yaml` (at the root and in `lib/`), `dart_test.yaml` (at the root and in `test/`), `l10n.yaml`, `pubspec_overrides.yaml` (at the root and in `lib/`), `.dart_tool/package_config.json`: protected, because they are not `.dart` files.
- Assets a test reads (`test/goldens/home.png`, `test/fixtures/data.json`) and ARB sources: protected (not `.dart`). A `.dart` fixture such as `test/fixtures/expected.dart` is safe, but it is test code like any other, which is the risk the owner already sees under "Trim it".
- `test/.dart_tool/x.dart` is safe, but no tool reads a `.dart` file there. Harmless.
- A part file **outside** a protected library (both sides safe) is plain safe code. The gap appears only when a protected file names it (B1).
- Analyzer and lint plugins live in their own package with a `pubspec.yaml`, so M8d protects them.

## Checks asked for

| # | Check | Result |
|---|---|---|
| 1 | Every blocker and should-fix fixed; bypass reproduced and now protected | **Yes** for every earlier finding (table above). New blocker B1. |
| 2 | New bypasses of M1 to M8 | **B1** (imports and part files from protected config or build-time Dart; `build.*.yaml`), **S1** (generated Dart). |
| 3 | `CLAUDE.md` differs from `main` only at lines 34-35 and keeps the HAG-66 sentence word for word | **Yes.** `git diff -U0 main HEAD -- CLAUDE.md` shows one hunk, `@@ -34,2 +34,2 @@`. The sentence is the last sentence of line 34. |
| 4 | Owner queue E0.1-14 matches HAG-71 character for character | **Yes, by script.** Both questions and all six option label and detail blocks, rebuilt as `  > ` block quotes from `tasks.json`, each occur exactly once in the entry. The option tags and recommended marks match `recommended`, `askedAt` and the title are present, and the card is still unanswered. |
| 5 | Clean merge with `main` `6592658` | **Yes.** The merge base is `6592658` (the branch sits on `main`), and `git merge-tree --write-tree main HEAD` exits 0. |

## Method

- Ran a Python matcher written from `.github/protected-paths` for M1 to M3, M6 and M8a to M8d (`re.fullmatch`). M4, M5 and M7 need git trees and were reviewed as text.
- Ran the Flutter scratch package in the session scratchpad. Flutter needed the sandbox off to write its own cache; nothing outside the scratchpad was written.
- No build of the repo, no edits to the change, no deletions, no outside requests.
