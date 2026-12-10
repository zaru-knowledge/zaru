# Second review: e0.2-secure-ci (PR #4, tip 83e782b)

Reviewer: worker-zaru-sci-review (temp), 2026-12-09. Scope: correctness, fail-closed behaviour, tests, pinning and checksum, base-branch trust. Owner words read from the hive tasks.json, cards HAG-76 ("Ensure code and files committed are always secure from hereon out.") and HAG-78.

## Verdict: PASS, with should-fix items. Merge waits on the owner.

No blocker in the code. The check does what the change note says and fails closed on every error path I tried.

**Merge precondition (not a code defect):** gitleaks is a new dependency. CLAUDE.md lists "adding a new dependency" under "Always ask". The HAG-78 question ("OK to add `gitleaks` ... and make its check required on `main`?") has no answer yet. Do not merge until the owner answers it.

## What I checked

| Check | Result |
|---|---|
| `tools/test_pre_commit.py` (36 tests) with the pinned gitleaks on macOS arm64 | OK, 36 passed |
| Other tool tests in the `policy` job (`test-commit-msg.sh`, `test_spdx_headers.py`, `test_protected_paths.py`, `spdx_headers.py`) | all pass |
| Hook in CI mode over this PR (`--range main HEAD`) | clean, 1 commit; warns that the config comes from the head (expected for this PR) |
| `install-gitleaks.sh`: four pinned SHA-256 values against the release's `gitleaks_8.30.1_checksums.txt` | all four match; the darwin_arm64 download installed and checked |
| `actions/checkout` pin | same commit pin as the existing jobs on `main` |
| Triggers | `pull_request` types include `edited`, so a title or body change is scanned again; push to `main` scans too |
| Base trust | hook, installer and config come from the base commit; a zero or missing base fails (exit 1); `mb..head` is a superset of what would land, even if the PR's base SHA is stale |
| Fail closed | gitleaks `ERR`/`FTL` lines fail the run (test covers a bad ref, confirmed by hand); missing gitleaks, missing config, missing commit and any git error return 2 |
| Control probes on a throwaway SHA-256 repo | plain `/Users/<name>/` and a GitHub token are caught |

## Should-fix

1. **The check prints the identifier it found into the CI log, and the repo is public** (`tools/git-hooks/pre-commit:180`, `:193`, `:345`, `:351`). A finding prints the full match, for example `local path: /Users/<name>`. Actions logs on a public repo are readable by anyone, so the check adds one more public copy of the name it exists to keep out. Print the kind and location, and mask the name (for example `/Users/<redacted>`), at least in `--range` mode. gitleaks output is already `--redact`.
2. **A path right after a letter or digit is missed, which covers compiler and linker flags** (`tools/git-hooks/pre-commit:69`, `_BEFORE`). `CFLAGS=-I/Users/<name>/include` and `-L/home/<name>/lib` passed my probe. Such lines are a common accidental leak in build files. The look-behind exists to skip web addresses (`.../edu/home/alina/...`); a narrower rule (skip only when the match follows a URL path, or allow a single flag letter after `-`) would keep both. Add a test for each.
3. **Commits that never run the pre-commit hook are not checked locally.** Git does not run `pre-commit` for `cherry-pick`, `rebase`, `merge` (without a `pre-merge-commit` hook), `commit --no-verify`, `commit-tree` or history rewrites. On a public repo the push is the moment of exposure: a pushed PR branch is public, and GitHub keeps `refs/pull/N` even after a force push. The CI check stops the merge but not that exposure. The hook already has `--range`; a `pre-push` hook that runs it over `remote..local` would cover every way a commit gets made. Document it next to the pre-commit hook in `README.md`.
4. **Drop the head-copy fallback once this merges** (`.github/workflows/policy.yml:233`, and the config fallback at `tools/git-hooks/pre-commit:353-361`). Agent choice 4 says the window is only this PR. But the fallback stays in the code: a later PR that deletes the hook or config from `main` passes (it is graded by the base copy), and every PR after it then runs its own head copy. After this lands, a missing base copy should fail (exit 1) instead. That change can be a one-line follow-up PR.

## Nits

1. Other encodings slip past both the path and the email checks: JSON-escaped `\/Users\/<name>`, URL-encoded `%2FUsers%2F<name>`, and any UTF-16 file. A GitHub token in a UTF-16 file also passed gitleaks: the printable-run extraction (`tools/git-hooks/pre-commit:273`) sees one character between NUL bytes. Compressed content (zip, PDF streams) is out of reach too. Either handle the cheap cases (`\/`, `%2F`, UTF-16 decode of binary blobs) or name the gaps in the docstring.
2. Local mode honours an untracked `.gitleaksignore` in the work tree: gitleaks reads it from the source root (`tools/git-hooks/pre-commit:311`). My probe silenced a staged token that way. CI is not affected, because it scans the git folder. Scan the local mode from the git folder too, or say so in the docstring.
3. `cancel-in-progress: true` (`.github/workflows/policy.yml:49`) also applies to pushes to `main`. A second quick push cancels the first push's scan, and the second scan covers only its own `before..after`. The push scan comes after the fact anyway; consider `cancel-in-progress: ${{ github.event_name == 'pull_request' }}`.
4. `email_allowed` accepts local part `noreply`/`no-reply` at any domain (`tools/git-hooks/pre-commit:91`). `noreply@<personal-domain>` would pass. Low risk; narrowing it to known services would be stricter.
5. Agent choice 1 (case-sensitive `/Users`, `/home`): acceptable as built and documented. macOS resolves `/users/<name>`, and my probe confirmed it passes. Leave it unless the owner wants it tightened.

## Agent choices (from 1-change.md)

1. Case-sensitive `/Users` and `/home`: agree (nit 5).
2. Placeholder names `user`, `username`, `example`, `runner`: agree; none of them names a person.
3. Author and committer emails and messages also checked: agree. This is within HAG-76 and breaks nothing on `main`.
4. Head copy used only while the base lacks one: agree for this PR; see should-fix 4 for after it lands.

## Outside this PR (for the integrator)

- After the merge, add `secret scan (gitleaks, local paths, emails)` to the required checks of ruleset 29154255, as the change note says. Until then the check only reports.
- The hook protects only clones where it is installed. The agents' local clone needs it (and gitleaks) installed for the owner's "from hereon out" to hold before push.
