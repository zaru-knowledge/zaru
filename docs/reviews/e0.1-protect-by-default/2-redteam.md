# Red team: protected by default (E0.1-12)

Branch `e0.1-protect-by-default`, commit `677a180` on `main` `6592658`. Independent red team (E13) by a temp agent, 2026-12-09. Owner words read from hive `tasks.json` (HAG-59, HAG-66, HAG-57, HAG-71 "Zaru E0.1-14"). Earlier findings read: `docs/reviews/e0.1-monorepo/`.

**Verdict: FAIL.** One reproduced break (B1): a single Dart file on the safe list turns the regression test gate off.

## Blockers

### B1. `flutter_test_config.dart` is test-harness config, and it is on the safe list

- **Where:** `.github/protected-paths:78` (`/apps/regression/test/**/*.dart`) and `:79` (`/apps/regression/integration_test/**/*.dart`).
- **Attack:** add `apps/regression/test/flutter_test_config.dart` (or one in any subfolder of `test/` or `integration_test/`). `flutter test` loads it automatically, from the test file's folder up to the package root, and runs every test file through its `testExecutable`. If it never calls `testMain`, no real test runs. The path matches the safe pattern, so the change gets the light review only, and the D-025 gate (the regression app must stay green) passes with nothing tested.
- **Reproduced** in a scratch Flutter package (`flutter create -t package`, Flutter on this Mac):
  - `test/ftc_test.dart` with `expect(1, 2)`: `flutter test` exit 1.
  - Add only `test/flutter_test_config.dart`:
    ```dart
    import 'dart:async';
    import 'package:flutter_test/flutter_test.dart';
    Future<void> testExecutable(FutureOr<void> Function() testMain) async {
      test('ok', () {}); // the real tests are never registered
    }
    ```
    `flutter test` prints "All tests passed!", exit 0.
  - A glob-to-regex matcher written to M1 to M3 marks `apps/regression/test/flutter_test_config.dart`, `apps/regression/integration_test/flutter_test_config.dart` and `apps/regression/test/sub/flutter_test_config.dart` as safe.
- **Why it is a break, not an owner choice:** the file's own header (`:26` to `:31`) and the change note say build and toolchain config never goes on the safe list. This file is test-runner config written in Dart; the `*.dart` pattern lets it through. E0.1-14 option C warns that tests "could be weakened" by editing them; it does not tell the owner that one new file disables all of them.
- **Smallest fix:** add a rule M8 to `.github/protected-paths` (M2 forbids `!` negation, so it must be a rule): "A path whose file name is `flutter_test_config.dart` is protected wherever it sits." Add it to the E0.1-14 matching rules and to the checker test list (`:110` onward). Better, in the same rule (see S1): also protect any path with a `hook`, `tool`, `bin` or `test_driver` folder in it, and any path below a folder other than `apps/regression/` that holds its own `pubspec.yaml`.

## Should fix

### S1. Other Dart files that act as build code can sit under the safe patterns

- **Where:** `.github/protected-paths:77` to `:79`.
- `**/` lets a nested package live under `lib/` or `test/`. Its `pubspec.yaml` is protected (one heavy review, for example "add a test fixture package"), but from then on its `hook/build.dart` (native-assets build hook, runs at build time), `tool/*.dart` and `bin/*.dart` are light review. Matcher result: `apps/regression/lib/fixture_pkg/hook/build.dart` and `apps/regression/test/fixtures/pkg/tool/gen.dart` are safe.
- A `build.yaml` (protected) that names a builder in `lib/` (for example `package:regression/builder.dart`) makes that `.dart` file build-time code under light review.
- **Smallest fix:** the M8 rule in B1 (the folder names, the nested `pubspec.yaml` test), plus one sentence: "a `.dart` file that a protected config file names (a builder in `build.yaml`) is protected", for E0.2.

### S2. The owner's HAG-66 sentence was removed without asking

- **Where:** `CLAUDE.md:34`.
- HAG-66 (E0.1-13): the owner chose "Add one sentence now" ("A protected path always gets the heavy review, whatever this line says."), not the option "Fix it in the E0.1-12 change". This change deletes that sentence on the agent's reading that it is no longer needed. Neither E0.1-13 nor E0.1-14 tells the owner. Until E0.2 exists, agents decide review depth by reading this line, and its summary ("docs prose ..., the regression app's own source, and READMEs") is wider than the list: "READMEs" reads as any README, the list has nine.
- **Smallest fix:** keep the owner's sentence at the end of `CLAUDE.md:34`; it is still true and costs nothing. Or ask the owner in E0.1-14 before removing it.

### S3. Nested `CLAUDE.md` is called a binding doc but CODEOWNERS gives it to the team

- **Where:** `.github/CODEOWNERS:96` (`/CLAUDE.md`, root only) against `.github/protected-paths:26` ("CLAUDE.md at any depth" is a binding doc).
- A new `apps/regression/lib/CLAUDE.md` or `core/CLAUDE.md` is protected (good) but needs only the team's approval, though E0.1-1 gives binding docs to the owner. GitHub matches CODEOWNERS with regard to case, so `Claude.md` beside `CLAUDE.md` also falls to the team; on a case-insensitive checkout (macOS) one of the two silently wins. Same for `AGENTS.md` and `.claude/`. Review depth is unaffected; only who approves.
- **Smallest fix:** name these in E0.1-14 (b) option C so the owner decides whether `CLAUDE.md` at any depth gets an unanchored `@tnghieu` line.

### S4. M5 and M6 leave edge cases to the implementer

- **Where:** `.github/protected-paths:55` (M5), `:58` (M6).
- M5: say how to resolve a symlink target: relative to the link's folder, normalised, following chains of symlinks; an absolute or out-of-repo target counts as pointing at everything (fail closed).
- M6: ASCII control characters pass. Matcher result: `README.md` followed by a newline and `apps/regression/lib/a<newline>b.dart` are safe, because in Python `$` also matches before a final newline. Harmless today, but a name with a newline breaks line-based tooling. **Fix:** M6 also rejects bytes below 0x20 and 0x7F; tell E0.2 to read `git diff -z` and anchor with `\Z` (or `re.fullmatch`).

## Nits

- N1. A safe README becomes code or a public page once a protected file pulls it in: `#![doc = include_str!("../README.md")]` in a crate runs its code blocks as doctests in `cargo test`; `sdk/flutter/README.md` becomes the pub.dev page. Neither holds today (`core/zaru/src/lib.rs` has no `include_str!`, no `readme =` in either `Cargo.toml`, no `pubspec.yaml` yet). Add a note for E0.2: a safe file that a protected file includes is protected, as in M5.
- N2. `docs/research/.md` and `APPS/REGRESSION/LIB/X.DART` are safe by M1 to M3. Harmless; listed for the E0.2 tests.

## Attacks tried that failed (the change holds)

- **Directory named like a file:** `README.md/Cargo.toml` is protected (M1). `apps/regression/lib/pubspec.yaml/x.dart` is safe, but no tool reads a folder named `pubspec.yaml`.
- **Case:** M3 folds both sides, so a case variant of a protected path is never safe; a case variant of a safe file is only another harmless file. A case-insensitive checkout cannot make a safe-matching path land on a protected one, since both would fold to the same safe pattern.
- **Look-alikes (Cyrillic, Kelvin sign, NFD):** rejected by M6. The one non-ASCII path today (`docs/archive/...`) is protected.
- **Symlinks, executables, submodules:** protected by M4 wherever they sit; a protected symlink pointing at a safe file is closed by M5 (see S4 for wording). `tools/git-hooks/commit-msg`, the only 100755 file, is protected.
- **Renames out of a protected path:** M7 (`--no-renames`) lists the old path.
- **Build config next to `lib/`:** `build.yaml`, `analysis_options.yaml`, `pubspec.*`, `dart_test.yaml`, `hook/` at the package root and the platform folders are protected (not `.dart`, or outside the patterns).
- **Research notes a build reads:** none; only ADRs and the owner queue link them as sources.
- **The list file itself:** protected by default, read from the base branch, so a PR cannot grade itself.
- **CODEOWNERS order:** `*` first, team lines, owner lines last; GitHub's last match gives `/core/LICENSE` and both `.github` owner files to the owner. Correct.
- **Owner words:** the safe list is narrower than HAG-59's option text, and E0.1-14 (HAG-71) asks the owner to approve it; HAG-57's owner lines are kept last.

## Method

Read the commit, the change note, the earlier E0.1 reviews and the owner cards. Built a scratch Flutter package to run B1 (exit 1 before, exit 0 after). Ran every listed path through a matcher written to M1 to M3 from the file's own patterns. M4, M5 and M7 need E0.2's checker and were reviewed as text.
