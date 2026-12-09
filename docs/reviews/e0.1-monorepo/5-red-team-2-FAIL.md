VERDICT: FAIL. Branch e0.1-monorepo at ddd40ac. Red team 1's reproductions are closed, but I found 3 new blockers: a symlink gets around the list and runs code in the core build; the README's hook setup runs code from any branch you check out; and CLAUDE.md, which agents actually follow, still grants light review to everything the new list adds. Nothing enforces the list until E0.2.

HOW I TESTED. I read CLAUDE.md, decisions.md, the E0.1 plan row and the owner answers in tasks.json humanQA. The owner named the team "Engineering"; CODEOWNERS uses @zaru-knowledge/engineering. All experiments ran in scratch copies (git archive of ddd40ac) under <scratch dir>. Matcher: git's own, with ignorecase on, as the file prescribes. Define PP=<copy of .github/protected-paths> and chk(){ git -c core.ignorecase=true -c core.excludesFile=$PP check-ignore --no-index -v "$1" || echo "UNMATCHED $1"; }. I changed nothing on the branch, committed nothing, pushed nothing.

(1) RED TEAM 1 RE-RUN
- Closed by the list: B1 (root .cargo/config.toml, rust-toolchain*, .gitattributes, .gitignore, Cargo.toml all match); B2 (.github/protected-paths, CODEOWNERS and workflows all match); S1 case variants (Core/zaru/build.rs, Circuits/, claude.md, services/Identity/, sdk/x/Keys/, .CARGO/, docs/Spec/ all match with ignorecase); S3 (services, sdk LICENSE files, manifests and lock files all match); S5 (sdk/**/*key* matches keys, keys.dart, keystore/, key/); N1 (implementation-plan, owner-queue, adr all match).
- S2 closed: CODEOWNERS now has owner lines.
- S4 closed: /core/target/ is anchored; core/zaru/src/target/mod.rs is no longer ignored.
- N2 and N3: documented in the file for E0.2.
- Still open: services/common/** and services/log/** do not match (a gap in CLAUDE.md's list). N4: no toolchain pin. N5: all 17 commits are unsigned, with the owner as author.

BLOCKERS

B1. A symlink gets around the directory patterns: code runs in the core build, and every changed path gets light review. The patterns `.cargo/`, `/docs/spec/` and `/docs/adr/` end in a slash, so they match directories only. A symlink is a file entry, so it does not match. docs/spec and docs/adr do not exist yet.
Repro (scratch copy of the branch, git init and commit):
  mkdir -p tools/cargo-cfg; printf '[build]\nrustc-wrapper = "tools/w.sh"\n' > tools/cargo-cfg/config.toml
  printf '#!/bin/sh\necho RAN >> $S/pwned\nexec "$@"\n' > tools/w.sh; chmod +x tools/w.sh; ln -s tools/cargo-cfg .cargo; git add -A
  git diff --cached --name-only --no-renames | while read p; do chk "$p"; done  -> UNMATCHED .cargo, tools/cargo-cfg/config.toml, tools/w.sh
  cd core && cargo build --locked --offline  -> the wrapper ran 6 times.
The same trick works for docs/spec and docs/adr: point them at redteam/... and both show UNMATCHED. The spec and the owner's recorded answers could then be edited under light review.
Smallest fix (mechanics, same owner intent): drop the trailing slash from directory patterns (.cargo, /docs/spec, /docs/adr, and also /core, /circuits, /.github). I re-tested with the slash removed: .cargo and docs/spec then match. Also add an E0.2 rule: any added or changed symlink (mode 120000) is protected or rejected. Without that rule, a protected Cargo.toml, LICENSE or rust-toolchain.toml that is a symlink hands later edits to its unprotected target (note N1).

B2. The README's hook setup runs code from any branch on checkout, before review. README line 39 says `git config core.hooksPath tools/git-hooks`. That folder is tracked and unprotected, so any branch can add post-checkout, pre-commit, post-merge or other hooks. They run on the machine of anyone who checks the branch out, reviewers included. Protecting tools/ would not help, because the hook runs before any merge.
Repro: in the copy, git config core.hooksPath tools/git-hooks; git checkout -b evil; add an executable tools/git-hooks/post-checkout that appends to a file; commit; git checkout master; git checkout evil  -> it ran. In a fresh clone set up the same way as the README, `git checkout evil` ran it too.
Smallest fix (mechanics: how the hook is installed, inside the owner's chosen design): install it by copying, e.g. `cp tools/git-hooks/commit-msg "$(git rev-parse --git-path hooks)/"`, and drop the hooksPath instruction.

B3. CLAUDE.md, the text agents follow, still grants light review to every widened path. CLAUDE.md is unchanged on the branch:
- its protected list is the old short one;
- line 34 says "tooling" and "docs" auto-merge;
- it never mentions .github/protected-paths.
So today an agent applying CLAUDE.md gets light review for .cargo/config.toml, Cargo.lock, LICENSE, docs/adr/ and docs/implementation-plan.md. The branch's own header says "CLAUDE.md's protected list lags", and the owner-queue entry for E0.1-8 says "CLAUDE.md's protected list is the owner's edit". The owner did not say that. They answered "Add all of it" to a question that read "Should the protected-path list in CLAUDE.md be widened further?".
Fix: update CLAUDE.md's merge-policy list, or add one line there making .github/protected-paths the authoritative list. That is a protected-path edit. The content is already owner-approved, but whether an agent may make the edit is an owner decision (one-line ask).

SHOULD-FIX

S1. Agent and tool config that runs code or rewrites agent rules is unprotected. All UNMATCHED: .claude/settings.json (hooks run shell commands), .claude/CLAUDE.md, .mcp.json (starts MCP servers by command), CLAUDE.local.md, sdk/flutter/CLAUDE.md, docs/CLAUDE.md, AGENTS.md, .vscode/settings.json and tasks.json, .devcontainer/devcontainer.json, .envrc, .env, mise.toml, .tool-versions. The only protected CLAUDE.md is the root one. A nested CLAUDE.md can tell agents working in that subtree to treat it as light review or to add dependencies. On this floor the whole workforce is Claude Code agents. I confirmed only the matcher result; I did not run Claude Code against a planted file. Owner decision (protected list).

S2. The commit check and its test sit in tools/, which is unprotected. Repro: chk tools/git-hooks/commit-msg and chk tools/test-commit-msg.sh both give UNMATCHED. E0.2's CI will run this script, so a light-review change to `exit 0` makes the check pass when it should fail. Whether a script that CI runs counts as "CI config" is an owner decision.

S3. The commit check accepts a message whose real subject is not conventional. The check skips every line starting with #, but git keeps such lines when cleanup is verbatim, when core.commentChar is not #, and in any message CI reads back from history.
Repro:
  git commit --allow-empty --cleanup=verbatim -m '#wip not conventional' -m 'feat: x'  -> the hook passed; `git log -1 --format=%s` gives "#wip not conventional".
  git -c core.commentChar=';' commit --allow-empty -m '#nope' -m 'fix: y'  -> passed; stored subject "#nope".
Also passes: printf '#123 hotfix\nfeat: x' through the hook gives rc 0.
Smallest fix (mechanics): check the stored subject (git log --format=%s, or the first non-blank line with no comment skipping) in CI. Locally, skip only the comment char git actually strips. Add these cases to the test.

S4. Licence terms can change without touching a LICENSE* path. All UNMATCHED:
- LICENCE and LICENCE.md (British spelling, the project's own);
- COPYING, UNLICENSE, COPYRIGHT;
- NOTICE (Apache-2.0 §4(d): its text binds redistributors);
- REUSE.toml and .reuse/dep5 (these declare licences per path);
- SPDX headers in unprotected files (services/common/src/lib.rs, tools/*);
- README.md's licence table;
- LICЕNSE with a Cyrillic Е.
The Cargo.toml `license` field is safe: every Cargo.toml is protected.
Fix: owner decision for the list (suggest LICEN[CS]E*, COPYING*, NOTICE*, COPYRIGHT*, UNLICENSE*, REUSE.toml, .reuse/). Mechanics for E0.2: the SPDX check must compare each header with the directory's licence (AGPL-3.0-only under services/, Apache-2.0 elsewhere), not just check that a header exists.

S5. CODEOWNERS gives four protected paths no owner: LICENSE*, /docs/implementation-plan.md, /docs/owner-queue.md and /docs/adr/ (waiting on E0.1-11). With required code-owner review, these protected paths need no owner approval. Also, the team handle @zaru-knowledge/engineering is a guess from the name "Engineering". If the slug differs or the team lacks write access, GitHub ignores those entries, and every team line then owns nothing. Owner answer, then a check at first push. CODEOWNERS order is otherwise correct: the owner lines for CODEOWNERS and protected-paths come after /.github/, and no catch-all line exists.

NOTES
N1. A protected file that is a symlink (Cargo.toml, LICENSE, rust-toolchain.toml) needs heavy review once, when it is created. Every later change to its target is light review. Covered by B1's symlink rule. Not reproduced.
N2. Look-alike and near-miss names: LICЕNSE (Cyrillic) is UNMATCHED. So are services/identity2/, services/identity-v2/, services/common/ and services/log/ (CLAUDE.md's patterns match exact names). For E0.2: reject non-ASCII paths. The owner decides on wider service patterns.
N3. Invisible descriptions pass the commit check: 'feat: <U+200B>' and 'feat(<U+200B>): x' both give rc 0. Mechanics fix: require a printable ASCII first character.
N4. The hook is skipped by --no-verify, rebase, cherry-pick, commit-tree, and GitHub squash-merge (the server writes the message from the PR title). E0.2 must check the commits that land on main, or the squash title.
N5. The team owns /.github/, which will hold the E0.2 workflow that enforces the list. The team can weaken that enforcement without the owner, even though it cannot edit the list itself. The owner chose this ownership in E0.1-6. I suggest E0.2 put the enforcing workflow under an owner line.
N6. Not present yet, and UNMATCHED: .gitmodules, .lfsconfig, CI files outside .github (.gitlab-ci.yml, .circleci/, Jenkinsfile), renovate.json, Makefile, justfile, Dockerfile, flake.nix, .pre-commit-config.yaml, and Dart's analysis_options.yaml and build.yaml (analyzer plugins and build_runner run code). The list defers these to E0.2. Owner decision when each tool is adopted.
N7. A case-sensitive checker would miss every case variant. The rule is only a comment, so E0.2 must test mixed-case paths (the file already says so).

TRIED AND HELD
- Case variants match with ignorecase on, including nested .gitattributes and .CARGO/.
- CODEOWNERS order and its last-match-wins behaviour are correct.
- The commit-msg script is safe to run: the header is not re-evaluated in the heredoc, a missing or unreadable file gives exit 2, and the scissors line is handled. The test suite passes. Rejected as intended: Merge, Revert, fixup! and squash! messages, wrong case, empty scope, ! before the scope.
- The workspace runs nothing at build time: no build.rs, no dependencies, no .cargo/, publish = false. `cargo build --locked --offline` passes. Only tools/git-hooks/commit-msg is executable (100755); no symlinks or submodules in the branch.

NOT CHECKED
- GitHub's real CODEOWNERS matching (whether it accepts **, how it treats patterns without a trailing slash, filename case), the team slug and branch protection. No repo and no gh here.
- Claude Code or VS Code actually executing planted config (matcher result only).
- Windows and Linux path behaviour.
- Licence text bytes: unchanged since red team 1's check, and I did not refetch them (no network).

Fix types: B1 and B2 are mechanics. B3 needs one owner ask (may an agent edit CLAUDE.md?). S1, S2, S4's list, S5 and N6 are owner decisions about the protected list or CODEOWNERS. S3 and N3 are mechanics. S4's SPDX comparison, N4 and N7 are mechanics for E0.2.
