VERDICT: FAIL. Branch e0.1-monorepo at 7842b55, based on main e5d9844. The files in the branch are clean; the breaks are in what the protected-path list leaves out. Every fix below changes the protected list, which CLAUDE.md owns, so each needs the owner (stop condition 3 / D-028). Nothing enforces the list until E0.2, so no live check is bypassed today; the breaks become real the moment E0.2 enforces this list as written.

HOW I TESTED. Read CLAUDE.md, docs/decisions.md and the E0.1 plan row on main. Did not read the builder's folder. All experiments ran in scratch copies (git archive of the branch); the repo and my worktree are unchanged, nothing committed or pushed. Pattern matching used git's own matcher with the list as an exclude file, case-sensitive as on a Linux host: `git -c core.ignorecase=false -c core.excludesFile=<copy of .github/protected-paths> check-ignore --no-index -v <path>` on real files in an empty scratch repo.

BLOCKERS

B1. Root-level build and git control files are unprotected, and they control the protected core build. File: .github/protected-paths:11 (only `/core/` covers the Rust build). Unmatched: `.cargo/config.toml`, `rust-toolchain.toml`, `.gitattributes`, `.gitignore`, root `Cargo.toml`.
- Code execution in the core build: put `[build] rustc-wrapper = "tools/w.sh"` in a root `.cargo/config.toml` plus `tools/w.sh`, then `cd core && cargo build --locked --offline`. The wrapper ran 6 times. Both paths are UNMATCHED. Cargo reads config from every parent folder, so the same file can also redirect the registry or patch dependencies.
- Toolchain swap: a root `rust-toolchain.toml` with `channel = "attacker-chosen-1.0"`, then `cd core && rustup show active-toolchain` gives: custom toolchain 'attacker-chosen-1.0' specified in override file .../rust-toolchain.toml.
- Review blinding: a root `.gitattributes` with `core/** -diff`, then append a function to core/zaru/src/lib.rs; `git diff -- core/` prints only "Binary files ... differ" and the stat shows 0 insertions. Agents review with git diff.
- Release tampering: `core/LICENSE export-ignore` in root `.gitattributes`; `git archive HEAD | tar -t | grep -c core/LICENSE` gives 0 (1 before).
Fix: protect `/.cargo/`, `/rust-toolchain*`, `/.gitattributes`, `/.gitignore`, root `/Cargo.*`.

B2. The list and CODEOWNERS do not protect themselves, and CI config has no pattern. File: .github/protected-paths:21-25. UNMATCHED: `.github/protected-paths`, `.github/CODEOWNERS`, `.github/workflows/release.yml`. A light-review change can delete a line from the list, and the E0.2 change that adds CI would not count as protected under this list. The builder already raised this as owner queue E0.1-5 (recommends protecting all of `.github/`); I confirm it is reproducible and agree with that recommendation. It stays a blocker until the owner answers.

SHOULD-FIX

S1. Case-variant paths escape the list but land inside core/ on macOS. File: .github/protected-paths:8-9 (format does not say how case is matched). A commit whose only changed path is `Core/zaru/build.rs` is UNMATCHED. Cloned on this Mac (case-insensitive disk), the file sits in the core crate, and `cargo build --locked --offline` ran it: output file contained "build.rs from Core/ executed". iOS builds need macOS. Limit I found: overwriting an existing file this way did not work (`Core/zaru/src/lib.rs` collided and the real file won), so the attack adds files, it does not replace them. Fix: the list must state case-insensitive matching, and E0.2 must reject paths that differ from a protected path only by case. Same result for `Circuits/`, `docs/Spec/`, `claude.md`, `services/Identity/`, `sdk/.../Keys/`.

S2. CODEOWNERS assigns nothing. File: .github/CODEOWNERS:1-18, every line is a comment (`grep -vcE '^\s*(#|$)'` gives 0). Disclosed, waiting on owner queue E0.1-1. Until then the deliverable "Repo with CODEOWNERS" is a placeholder.

S3. Licence files, manifests and lockfiles next to protected code are unprotected. UNMATCHED: `services/LICENSE`, `sdk/flutter/LICENSE`, `sdk/server/LICENSE`, `services/Cargo.toml`, `services/Cargo.lock`, `services/common/src/lib.rs`, `sdk/server/Cargo.toml`, `sdk/server/package.json`, `sdk/flutter/pubspec.yaml`, `sdk/flutter/pubspec.lock`. So the AGPL text for services and the Apache text for both SDKs can be edited under light review, and a lockfile or shared crate that the identity, vault and pir services build from can be swapped (dependency confusion) without the heavy review. (`core/LICENSE` and `circuits/LICENSE` are PROTECTED.) This gap is in CLAUDE.md's own list; E0.1 copied it faithfully.

S4. `target/` is unanchored. File: .gitignore:4. It ignores any folder named target at any depth: `core/zaru/src/target/mod.rs` and `infra/k8s/target/a.yaml` do not appear in `git status`, and `git add` refuses them. Source in such a folder is silently left out of commits and skipped by tools that honour .gitignore. Fix: `/core/target/`.

S5. `/sdk/**/keys/` matches folders only. File: .github/protected-paths:16. CLAUDE.md writes `sdk/**/keys` with no slash. A file named `sdk/server/rust/keys` is UNMATCHED; so are `sdk/flutter/lib/src/keys.dart`, `.../keystore/seal.dart`, `.../key/seal.dart`. Key code only gets the heavy review if it sits in a folder named exactly `keys`.

NOTES

N1. `docs/implementation-plan.md` is UNMATCHED and holds the ★ marks (30 lines) that decide which tasks need 3 red-teamers and consultant sign-off; removing a ★ is a light-review change. `docs/owner-queue.md` and `docs/adr/` (where owner answers are recorded) are UNMATCHED too, so a recorded "owner answer" can be written under light review. `services/log/` (a transparency-log service, if one is added) is UNMATCHED. All are gaps in CLAUDE.md's list, for the owner.
N2. For E0.2: `git diff --name-only -M` after moving core/zaru/src/lib.rs to sdk/server/lib.rs lists only `sdk/server/lib.rs`; with `--no-renames` it lists both. The check must use `--no-renames`.
N3. .github/protected-paths:8 says "gitignore / CODEOWNERS syntax". These are two different matchers; E0.2 should name one. I tested with git's matcher only.
N4. No Rust toolchain is pinned (no rust-toolchain file, no rust-version); core/Cargo.toml uses edition 2024 and resolver 3. Built here with cargo 1.95.0.
N5. The four commits are unsigned and carry the owner's name as author, so authorship cannot tell owner work from agent work.

CHECKED AND CLEAN
- Licence text: the four Apache files are byte-identical to https://www.apache.org/licenses/LICENSE-2.0.txt (sha256 cfc7749b...523d30) and services/LICENSE to https://www.gnu.org/licenses/agpl-3.0.txt (sha256 0d96a4ff...abcb0). Fetching those sent no project detail.
- Accidental publish: `cargo publish --dry-run --offline -p zaru` fails with "`zaru` cannot be published" (publish = false, inherited). No dependencies, so no dependency confusion in the branch itself. `cargo build --locked --offline` passes; `cargo package --list` shows only Cargo.lock, Cargo.toml, Cargo.toml.orig, src/lib.rs.
- Build-time execution in the branch: none. No build.rs, scripts, hooks, .cargo, Makefile, package.json or workflows; lib.rs is comments only. All 28 files are mode 100644: no symlinks, submodules or executable bits. No CRLF; the only non-ASCII characters are ★ and · in prose.
- CLAUDE.md, docs/decisions.md and docs/spec are untouched. The owner-queue diff only replaces "_None._" with five new open entries.
- All 9 listed patterns match the real paths they are meant to (core, circuits, services/identity|vault|pir, sdk/**/keys at depth 0 and deeper, docs/spec, CLAUDE.md, docs/decisions.md).

NOT CHECKED
- Whether the `zaru` name is free or owned on crates.io, npm or pub.dev: that needs an outside lookup naming the project, which the job forbids. Until the owner holds those names, name squatting is open.
- GitHub's real CODEOWNERS and branch-protection behaviour: no repo exists yet and gh is not installed.
- Case-collision behaviour on Windows or Linux; only this Mac was tested.

SUGGESTED OWNER QUESTION (one reply): extend the protected list in CLAUDE.md with `/.github/`, `/.cargo/`, `/rust-toolchain*`, `/.gitattributes`, `/.gitignore`, root and per-area manifests and lockfiles, every `LICENSE`, `docs/implementation-plan.md`, `docs/owner-queue.md`, `docs/adr/`; match case-insensitively; widen `sdk/**/keys` to `sdk/**/*key*`. Scratch evidence is in <scratch dir> (may be cleared).
