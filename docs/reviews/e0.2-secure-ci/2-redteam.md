# Red team 1: secure CI (PR #4, card HAG-78 / HAG-76)

Red team by worker-zaru-sci-redteam (temp), 2026-12-09, on branch `e0.2-secure-ci` at tip `83e782b`. Written without the implementer's working notes; the change note `1-change.md` was read for scope only.

Owner, on HAG-76: "Ensure code and files committed are always secure from hereon out."

## Verdict: FAIL

Four reproducible breaks get a secret, a local path or a personal email past `secret scan (gitleaks, local paths, emails)`: a full `--range` run of the PR's own hook ends `checked 1 commit(s): clean`, exit 0. CLAUDE.md: "Any reproducible red-team break blocks the merge. Once fixed, the attack becomes a permanent regression test."

## How it was tested

- The PR's `tools/git-hooks/pre-commit`, `.github/gitleaks.toml` and `tools/install-gitleaks.sh`, taken from `83e782b`. gitleaks 8.30.1 installed with that installer: the SHA-256 check passed.
- A throwaway SHA-256 repo with the config on a `base` commit. Each attack is one commit on top, run through `python3 pre-commit --range base HEAD` (with `--message-file` for the pull request body), which is the command the CI job runs.
- The test secrets are well-formed but made up: a `ghp_` GitHub token shape and an AWS key pair, built from parts. None is written in this file.

## Controls (caught: the check works for these)

| Input | Result |
|---|---|
| GitHub token, or AWS key pair, in a text file | exit 1 (gitleaks) |
| Token base64-encoded, hex-encoded, or inside a binary blob between NUL bytes | exit 1 |
| Token in a small zip (stored, not deflated) | exit 1 |
| Token in the pull request body (`--message-file`) | exit 1 |
| `/Users/<name>` and `<name>@gmail.com` in a text file | exit 1 |
| Config that gitleaks cannot parse (gitleaks panics) | exit 2, fails closed |
| `edited` is in the `pull_request` types (`policy.yml:40`), so a title or body edited after a green run is checked again | ok |

## Blockers

**B1. Secrets in commit messages, file names and author names are never scanned for secrets.** `tools/git-hooks/pre-commit:340-345` checks these fields for paths and emails only. gitleaks runs over the patches (`:368`), not over messages, paths or names.
- Commit message body `token=<ghp token>`: exit 0. Same for an AWS key pair in the message: exit 0.
- An empty file named `<ghp token>.txt`: exit 0.
- `GIT_AUTHOR_NAME="Name /Users/<name> <ghp token>"`: exit 0. The name field is not checked for paths either.

All of them land on `main` for good with a merge commit (the merge flow in use). Fix: write every commit message, every written path and every author and committer name into the folder that `scan_binary_blobs` (`:263-276`) hands to `gitleaks dir`, and run `check_text` over the names too. Add a regression test for each.

**B2. UTF-16 text and compressed blobs are not inspected.** `scan_binary_blobs` keeps only runs of 8 or more ASCII bytes (`:273`). UTF-16 puts a NUL after every ASCII character, so it yields no runs. Compressed data yields no plaintext at all. The `--text` diff (`:199`) has the same blind spot for paths and emails.
- `token = "<ghp token>"` saved as UTF-16LE: exit 0.
- `/Users/<name>` and `<name>@gmail.com` saved as UTF-16LE: exit 0.
- Token plus `/Users/<name>` in a `.gz` file: exit 0.
- Token in a `.env` inside a deflated zip (90% compression): exit 0.

Fix options (the second and third are owner calls: they change which files the repo accepts):
- decode UTF-16 (a byte-order mark, or alternating NULs) before scanning;
- refuse compressed or archive blobs (zip, gz, xz, bz2, docx/xlsx/pptx, PDF with Flate streams), unless an entry is on a reviewed list;
- or unpack them and scan what is inside.

**B3. Common local-path forms get past the path rule.** The lookbehind `_BEFORE` (`pre-commit:69`) skips a match when the character before the `/` is a letter or digit. It does the same when the text is escaped. Each line below, alone in a file, gives exit 0:

| Form | Where it comes from in practice |
|---|---|
| `-I/Users/<name>/include`, `-L/home/<name>/lib` | compiler and linker flags, build logs |
| `/mnt/c/Users/<name>/...` | WSL (Windows Subsystem for Linux) |
| `/c/Users/<name>/...` | Git Bash, MSYS |
| `/var/home/<name>/...` | Fedora Silverblue and other image-based Linux systems |
| `/Volumes/<disk>/Users/<name>` | external and backup disks on macOS |
| `\/Users\/<name>\/...` | JSON with escaped slashes (PHP `json_encode`, some loggers) |
| `%2FUsers%2F<name>` | URL-encoded paths |
| `/USERS/<name>`, `/users/<name>` | macOS is case-insensitive (agent choice 1) |
| `/Users//<name>` | a doubled slash |
| `/Users/<non-ASCII name>` | `_NAME` (`:70`) is ASCII only |

Fix: match `/Users/` and `/home/` after any character, and handle web addresses with a narrow exception instead: a scheme and host earlier on the same line, or a known host list. Also decode `\/` and `%2F` before matching, and allow a non-ASCII `<name>`. Regression tests for every row above.

**B4. Encoded personal emails get past the email rule.** `EMAIL_RE` (`pre-commit:75-81`) needs a literal ASCII `@`. Each of these gives exit 0:
- `<name>%40gmail.com` (URL-encoded, which is common in git and web URLs);
- `<name>&#64;gmail.com` (HTML entity);
- `<name>＠gmail.com` (full-width at sign);
- base64 of `<name>@gmail.com` (gitleaks decodes base64 for secrets, but the email rule does not).

Fix: decode `%40`, `&#64;`, `&#x40;` and `＠` (NFKC normalisation) before matching. Base64 can be a should-fix if the owner prefers.

## Should-fix

**S1. The job runs from the pull request's own `policy.yml`.** The `secrets` job (`policy.yml:193-258`) is a `pull_request` job, so a pull request can edit it, for example by making the last step `exit 0`, and the required check still turns green. The change note leans on the review gate to catch this. But the review gate only labels the pull request (`review-gate.yml`: "Reports only"), and the ruleset requires 0 approvals, so the only barrier is agent discipline. Move the scan to its own `pull_request_target` workflow that runs the base copy and treats the head as data only, the way `review-gate.yml` already does. `pull_request_target` is on the org's allowed event list. The check that is made required should then be that workflow's job.

**S2. On a public repo, pushing to a pull request branch already publishes the content.** The CI check blocks the merge but cannot unpublish anything. Memory from the go-public work: `refs/pull/*` refs cannot be deleted. The local hook is the only check that runs before publication, and it has gaps:
- it is opt-in (README.md:44-48);
- `--no-verify` skips it;
- it does not run on `git cherry-pick`, `git merge`, `git rebase`, `git am` or `git revert`. Tested: a token committed with `--no-verify` on a side branch reached the checked branch through both `cherry-pick` and `merge --no-ff` without the hook running.

Fix: add a `pre-push` hook that runs `--range origin/main HEAD` (the same code), and make installing it a rule in CLAUDE.md and in every temp brief.

**S3. The merge commit itself is not scanned before it exists.** With merge commits (the flow in use), the merging agent writes the merge commit message through the API, and GitHub's default message names the head branch. Neither passes through `--message-file`. The `push` run on `main` (`policy.yml:41-42`) catches it only after it is public. Fix: the merging agent runs the hook's `check_text` and `gitleaks dir` on the merge title and message before calling the merge API. Branch names should be checked as well, since a branch name ends up in the default message.

**S4. Agent choice 1 (case-sensitive `/Users`).** Reverse it (see B3): `/users/<name>/` resolves on macOS. Exempt only REST-style segments, such as a numeric id or a scheme and host earlier on the line, rather than all lowercase forms.

**S5. A no-reply local part allows any domain** (`pre-commit:91`). `noreply@<personal-domain>` passes, and a personal domain identifies its owner. Limit the no-reply local part to a reviewed list of domains.

## Nits

- **N1.** `<id>+<login>@users.noreply.github.com` is allowed (`pre-commit:93`). It names a GitHub account. That is consistent with the commit identities already on `main`; record it as an accepted choice.
- **N2.** Path and email findings print the matched text (`pre-commit:180, 193, 345`) into Actions logs, which are public on a public repo. The text is already public in the pull request, but redacting it to a hash would keep logs clean if a pull request is later hidden.
- **N3.** The local hook cannot see the commit message (pre-commit runs before it exists). `tools/git-hooks/commit-msg` could run the same `check_text` and gitleaks over the message.
- **N4.** Agent choice 2 (placeholder names `user`, `username`, `example`, `runner`): fine, but `/home/runner` is the real home folder on GitHub runners, so it is a placeholder by luck, not by reservation. Prefer `<name>` in docs.
- **N5.** Agent choices 3 and 4: agreed. Choice 4's head-copy window is this change only, and this red team covers it.

## Regression tests to add once fixed

One test per row of B1 to B4, plus a cherry-pick and merge case for the pre-push hook (S2). They belong in `tools/test_pre_commit.py`, with the inputs built from parts as the file already does.
