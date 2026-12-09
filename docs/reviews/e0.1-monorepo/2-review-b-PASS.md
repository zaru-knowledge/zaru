VERDICT: PASS (my lens: build, licences, hygiene). Reviewed e0.1-monorepo @ 7842b55 against main. No blockers.

CONFIRMED OK
- Fresh clone builds and tests with the lock file: clean build, 0 tests (none expected), clippy -D warnings clean, rustfmt clean, clone stays clean. Toolchain: cargo/rustc 1.95.0.
- Licence files are byte-identical to the canonical texts (cmp shows no difference; SHA-256 matches): core/, circuits/, sdk/flutter/, sdk/server/ LICENSE = apache.org LICENSE-2.0.txt (cfc7749b...); services/LICENSE = gnu.org agpl-3.0.txt (0d96a4ff...). Plain ASCII, LF line endings. These are the places D-022 names.
- No dependencies (core/zaru/Cargo.toml [dependencies] is empty; Cargo.lock lists only zaru 0.0.0). No binary, generated or executable files: every tracked file is mode 100644 and text. The only generated file is core/Cargo.lock, which should be committed. Hidden files: .gitignore, .github/CODEOWNERS and .github/protected-paths only, all expected.
- Crate metadata: publish = false comes from the workspace (cargo metadata shows publish []), license Apache-2.0, edition 2024, resolver 3.
- .gitignore: target/ ignores core/target (checked with git check-ignore). No untracked files. git diff --check finds no whitespace errors.
- 4 commits, all conventional (build(core)/chore/chore/docs).
- .github/protected-paths matches the protected list in CLAUDE.md.

FINDINGS
1. note: core/Cargo.toml:1-9 and core/zaru/Cargo.toml. No rust-version and no rust-toolchain.toml. Edition 2024 needs Rust 1.85+ and lock v4 needs cargo 1.78+, so an older toolchain fails the build with no clear message. Checked by reading the files and cargo metadata (rust_version None). Picking a toolchain is a dependency choice, so it belongs to E0.2 or goes to the owner. It is not an E0.1 fix.
2. note: core/zaru crate. `cargo package --list -p zaru` shows no LICENSE in the crate: the file sits at core/LICENSE, not core/zaru/. This has no effect while publish=false. It matters when a crate is published (crates.io name 'zaru').
3. note: .gitignore:1-4. Covers only .DS_Store and target/. There are no ignore rules yet for Flutter (.dart_tool/, build/), Node (node_modules/), .env or IDE files. Checked with git check-ignore on sdk/flutter/.dart_tool/x, node_modules/x, .env: none ignored. Those trees are empty today, so add the rules with E8.2a, E0.4 and E9.1. The .env rule could come earlier.
4. note (deliverable completeness, outside my core lens): the E0.1 deliverable is only partly met until the owner answers. CODEOWNERS (.github/CODEOWNERS:1-18) is all comments and assigns no owners (E0.1-1). Conventional commits are not enforced (E0.1-2). No licence is set for apps/regression, redteam, infra, docs or the root (E0.1-3). No root LICENSE exists. All of these are raised correctly in docs/owner-queue.md under D-028. Do not mark E0.1 done until the owner answers; a merge as a partial scaffold is fine.

NOT CHECKED: whether GitHub accepts the CODEOWNERS syntax (the repo does not exist yet); the Flutter and Node toolchains (nothing to build).

COMMANDS (scratch = <scratch dir>)
git diff --stat main...e0.1-monorepo; git diff main...e0.1-monorepo -- . ':!*LICENSE'
git checkout --detach e0.1-monorepo (in my worktree); git ls-files -s | awk '$1!=\"100644\"'; git ls-files | xargs file | grep -v text
curl -sSfL -o apache.txt https://www.apache.org/licenses/LICENSE-2.0.txt; curl -sSfL -o agpl.txt https://www.gnu.org/licenses/agpl-3.0.txt; shasum -a 256; cmp <dir>/LICENSE <canonical>
git clone --no-local --branch e0.1-monorepo <local zaru clone> $scratch/clone; cd core; CARGO_TARGET_DIR=$scratch/target cargo build --locked --offline; cargo test --locked --offline; cargo clippy --locked --offline --all-targets -- -D warnings; cargo fmt --check; cargo metadata --locked --offline --format-version 1 --no-deps; cargo package --list --locked --offline -p zaru; git status --porcelain
git log --format='%h %s' main..e0.1-monorepo; git diff --check main...e0.1-monorepo; git check-ignore -v core/target/x sdk/flutter/.dart_tool/x node_modules/x .env
Only the two licence URLs went to outside services, with no project details. Nothing was committed, changed or pushed. My worktree is left detached at 7842b55.
