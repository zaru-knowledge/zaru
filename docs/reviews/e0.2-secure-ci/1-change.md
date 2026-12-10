# Change note: secure commits in CI and pre-commit (card HAG-76)

Not a review. A note from the agent that built the change (worker-zaru-secure-ci, temp), on branch `e0.2-secure-ci` from `main` at `3928d38`, 2026-12-09.

Owner, on HAG-76: "Ensure code and files committed are always secure from hereon out."

## Required check for the ruleset

New job in `.github/workflows/policy.yml`, name kept stable so the ruleset can require it:

- **`secret scan (gitleaks, local paths, emails)`**

It runs on every `pull_request` event (no paths filter, no `if`) and on every push to `main`. After this merges, add that exact name to the required checks of the `main` ruleset (29154255), next to `policy (commits, SPDX, tool tests)`, `allowed tree entries (M11)` and `review gate (light or protected)`. That is a settings change outside the repo; this branch does not make it.

## What changed

| Path | What it does |
|---|---|
| `.github/workflows/policy.yml` | New job `secrets`: takes `tools/git-hooks/pre-commit` and `tools/install-gitleaks.sh` from the **base** commit (head copy only while the base has none, with a warning), installs the pinned gitleaks, runs the hook with `--range BASE HEAD` and, on pull requests, `--message-file` holding the pull request title and body (a squash merge writes the commit message from them; passed through environment variables and a file, never `${{ }}` in the script). The `policy` job installs gitleaks too and runs `tools/test_pre_commit.py` in its existing tool-tests step. |
| `tools/git-hooks/pre-commit` | One self-contained Python file, so a clone can copy it like `commit-msg` (no tracked code runs from the work tree). Local mode checks the staged diff and the author and committer email git will record; `--range` checks every commit in `merge-base..head`: added lines (`diff-tree -p -m --root --text`, merges against each parent, binary blobs as text), every written path (from a separate `--name-only -z` list, so binary and empty files count), messages, author and committer emails; then gitleaks over the commits, over the printable runs of every binary blob written (gitleaks skips binary content), and over the pull request title and body. |
| `.github/gitleaks.toml` | gitleaks' default rules plus one reviewed allow-list entry: the crate name `libcrux-secrets` followed by another `libcrux-` crate name, for rule `generic-api-key` only, anchored on the whole match (seen in `docs/reviews/e1.1-library-adr/4-version-audit.md`, line 145). The only gitleaks finding in the full history (186 commits) on 2026-12-09 was that line, in 2 commits. |
| `tools/install-gitleaks.sh` | Installs gitleaks `8.30.1` for Linux x64/arm64 and macOS arm64/x64, checking the archive's SHA-256 against a hash pinned in the script. Hashes read from the release's `checksums.txt` and GitHub's asset digests, and checked against downloads, on 2026-12-09. |
| `tools/test_pre_commit.py` | 36 tests: path and email rules (positive and negative), diff parsing, and end-to-end runs of the real hook on throwaway SHA-256 repos (secret, secret removed later, inline `gitleaks:allow`, `.gitleaksignore`, evil merge, binary blob, binary and empty file names, pull request title and body, gitleaks git error, base config wins over a loosened head config, missing base, missing gitleaks, staged mode, installed as a hook). Secrets, paths and emails in the test file are built from parts, so it passes its own checks. |
| `README.md` | "Commits": how to install gitleaks and the pre-commit hook. |

## Rules, as built

- **Secrets:** gitleaks over `-m merge-base..head` (CI) or the staged diff (local). Config from the base (CI) or the index (local). `--ignore-gitleaks-allow`; `-i` points at an empty folder; in CI the scan source is the git folder, because gitleaks also reads a `.gitleaksignore` at the top of its source and a commit cannot write there. An added `.gitleaksignore` file is a finding on its own. `GITLEAKS_CONFIG*` environment variables are cleared. Output is redacted. gitleaks 8.30.1 exits 0 when its own `git` call fails (it only logs `ERR`); the hook treats any `ERR` or `FTL` log line as a failure (fail closed). Found while testing, 2026-12-09.
- **Absolute local paths:** `/Users/<name>`, `/home/<name>`, `<drive>:\Users\<name>` (also `\\` or `/`), where `<name>` is letters, digits, `.`, `_`, `-`. Not when the match follows a letter, digit or one of `._~%+-` (web addresses such as `.../edu/home/alina/...`).
- **Emails:** allowed only for local part `noreply`/`no-reply`, `users.noreply.github.com`, the RFC 2606/6761 reserved names (`example.com/.net/.org`, `.example`, `.invalid`, `.test`, `.localhost`), and the list in the hook: `crypt@bis.doc.gov` and `enc@nsa.gov` (public export-control addresses already in `docs/owner/H6-counsel-brief.md`) and `git@github.com` (SSH remotes).

## Agent choices to review (implementation mechanics; reverse if wrong)

1. `/Users` and `/home` are matched case-sensitively, so REST routes such as `/users/42/` pass. On macOS `/users/<name>/` also resolves and would pass.
2. Placeholder names `user`, `username`, `example`, `runner` are allowed after `/Users/` or `/home/`.
3. Author and committer emails and commit messages are checked too (beyond "added lines"); every commit on `main` today uses a `users.noreply.github.com` address, so nothing existing breaks.
4. The head copy of the hook, installer and config is used only while the base lacks it. That window is this change itself, which is protected and gets the heavy review.

## Open for the owner

- **New dependency (CLAUDE.md "Always ask"):** gitleaks `8.30.1` (MIT, a Go binary downloaded from its GitHub release, hash pinned). The tool was named in the dispatch for HAG-76, not by an owner answer. If the owner wants a different scanner or version, the swap is confined to `tools/install-gitleaks.sh` and `.github/gitleaks.toml`.

## Threat note

An attacker who controls a pull request could try to land a secret or an identifying path or email. The checks run over every commit that would land (not only the net diff), so a secret added and removed again still fails; merge commits are scanned against each parent; binary blobs, file names and the pull request title and body (the squash-merge message) are scanned too; and a gitleaks run that errors fails instead of passing. Inline suppressions, `.gitleaksignore` files and config environment variables are ignored, and the hook, installer and config come from the base, so editing them in the same pull request does not loosen the check. The pull request can still edit `policy.yml` itself (a `pull_request` workflow runs the head's copy); that is caught by the protected-path review gate, which runs from the base, and by the second review and red team every `.github` change needs. The gitleaks binary is hash-pinned, so a replaced release asset fails the install. Local hooks are opt-in and can be skipped with `--no-verify`; CI is the enforcement point.
