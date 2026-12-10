# Check 4: secure CI fix 1 (PR #4, cards HAG-76, HAG-78)

Check by worker-zaru-sci-check1 (temp), 2026-12-10, on `e0.2-secure-ci` at tip `aea1883`. Diff `83e782b..aea1883`, against review 2 (`2-review.md`) and red team 1 (`2-redteam.md`) as mapped in `3-fix-report.md`. Scope as set by god: accidental leaks; deliberate encoding (base64 emails and paths, rot13, split strings) is out of scope. The owner approved gitleaks and making its check required (HAG-78).

## Verdict: PASS

Every blocker (B1 to B4) and every should-fix (red team S1 to S5, review 1 to 4) is fixed in code, with a test. Every bypass I retried now fails, without printing the value. The scan job runs from the base copy only. No new finding blocks the merge.

## Tests rerun

| Check | Result |
|---|---|
| `tools/install-gitleaks.sh` (8.30.1, darwin_arm64) | SHA-256 matched, installed |
| `python3 tools/test_pre_commit.py` with that gitleaks | 49 tests, OK, exit 0 |
| `tools/test-commit-msg.sh`, `tools/test_spdx_headers.py`, `tools/test_protected_paths.py` | all pass |
| Hook over this branch (`--range origin/main HEAD --config .github/gitleaks.toml`) | 5 commits, clean |

## Bypasses retried

A throwaway SHA-256 repo with `.github/gitleaks.toml` on a `base` commit; one commit per attack, run through `python3 tools/git-hooks/pre-commit --range base HEAD --config ...` (the CI command). Test values were built from parts and never written here. Exit 1 means a finding; 2 would mean a setup error. For every row, the output was also searched for the token and the name: none was printed.

| Class (red team) | Attack | Before (`2-redteam.md`) | Now |
|---|---|---|---|
| B2 UTF-16 | token in UTF-16LE with a byte-order mark | exit 0 | exit 1 |
| B2 UTF-16 | `/Users/<name>` in UTF-16LE, no byte-order mark | exit 0 | exit 1 |
| B2 UTF-16 | personal email in UTF-16BE, no byte-order mark | exit 0 | exit 1 |
| B2 gzip | token in a `.gz` file | exit 0 | exit 1 |
| B2 gzip | `/Users/<name>` in a `.gz` file | exit 0 | exit 1 |
| B2 zip | token in a `.env` in a deflated zip | exit 0 | exit 1 |
| B1 metadata | token in the commit message body | exit 0 | exit 1 |
| B1 metadata | token as a file name | exit 0 | exit 1 |
| B1 metadata | token in the author name; token in the committer name | exit 0 | exit 1, exit 1 |
| B1 metadata | `/Users/<name>` in the author name | exit 0 | exit 1 |
| B3 paths | `CFLAGS=-I/Users/<name>/include` | exit 0 | exit 1 |
| B3 paths | `-L/home/<name>/lib`, `/users/<name>`, JSON `\/Users\/<name>`, `C:\Users\<name>`, `/mnt/c/Users/<name>` | exit 0 | exit 1 each |
| B4 emails | `<name>%40<personal domain>` in a web address | exit 0 | exit 1 |
| B4 emails | `&#64;` entity; full-width at sign | exit 0 | exit 1 each |
| B1 / S3 | token in `--message-file` (pull request body, merge message) | caught | exit 1 |
| S3 | `%40` email in the branch line of `--message-file` | not checked | exit 1 |
| S2 pre-push | token committed with `--no-verify` on a side branch, cherry-picked, pushed to a bare SHA-256 remote with the hook installed as `pre-push` | not checked | push refused (exit 1), branch not on the remote |
| Control | `/Users/<name>`, `/home/runner`, `dev@example.com` | exit 0 | exit 0 |

## Base-copy trust (red team S1, review should-fix 4)

- The job is on `pull_request_target` and `push` to `main` only (`.github/workflows/secret-scan.yml:29-33`); the old `secrets` job is gone from `policy.yml`.
- The trusted copy is checked out from `pull_request.base.sha`, or `before` on a push (`secret-scan.yml:65-70`); a zero or missing base fails (`secret-scan.yml:56-63`, `:104-108`).
- The change is fetched as git data with `sparse-checkout: "!/*"`, so no file of it is checked out or run (`secret-scan.yml:72-81`).
- Hook, installer and config come only from `trusted/`, and a missing one fails closed (`secret-scan.yml:86-91`, `:101-102`). There is no head-copy fallback in the workflow or the hook: without `--config` the hook reads the base commit's config and returns 2 if it is missing (`tools/git-hooks/pre-commit:801-816`).
- Pull request title, body and branch reach the shell only through environment variables and a file (`secret-scan.yml:94-111`). The token is `contents: read` (`secret-scan.yml:35-36`, `:49-50`).
- gitleaks reads its source from the git folder or a private temporary folder, with `--gitleaks-ignore-path` set to an empty folder and `--ignore-gitleaks-allow`, so no `.gitleaksignore` or inline allow in the change can silence it (`tools/git-hooks/pre-commit:665-700`). A gitleaks `ERR` or `FTL` line fails closed (`pre-commit:696`).
- Push runs are never cancelled; pull request runs are (`secret-scan.yml:40-42`).

## Findings map, spot-checked

| Finding | Where fixed | Checked |
|---|---|---|
| RT B1 | `commit_meta` `pre-commit:634`, `names` `:592` | probes above |
| RT B2 | `_expand` `:343`, `_decodings` `:390`, `needs_blob_scan` `:515` | probes above |
| RT B3, S4; RV should-fix 2, nits 1, 5 | `_SEP`, `PATH_RE` `:139-141`, `text_forms` `:217` | probes above |
| RT B4 | `text_forms` `:217` before `EMAIL_RE` | probes above |
| RT S5, RV nit 4 | `email_allowed` `:159`: no-reply local part rule gone | read |
| RV should-fix 1, RT N2 | `shown` `:566`, report read from JSON, `--redact` `:678` | no value printed in any probe |
| RT S2, RV should-fix 3 | `check_push` `:835`; README "Commits" installs both hooks | pre-push probe above |
| RT S3 | `--range X X --message-file`; README step for the merging agent | probe above |
| RV nit 2 | local mode uses `gitleaks dir` on a private folder | read |
| RV nit 3 | `secret-scan.yml:40-42` | read |

## Agent choices (3-fix-report.md)

1. All-digit name segments allowed: agree; a numeric id names nobody.
2. Reserved example domains and two named no-reply addresses on the allow-list: agree; RFC 2606 and 6761 names belong to nobody, and both addresses are already on `main`.
3. `PATH_ALLOW_LIST` (`pre-commit:118-129`): agree; each entry is a whole public address or the one test string, anchored, and the list is in a protected path.
4. gitleaks on forms before case-folding: agree; its rules are case-sensitive.
5. Every intermediate form checked: agree.
6. The merge push fails its `secret-scan` run once: agree and expected; `main` before the merge has no hook, and a fallback to the pushed copy would reopen S1.
7. Pre-push config from the remote's `main`, else the pushed commit: agree; it is a local guard, and CI is the trust anchor.
8. Caps (64 MiB, depth 4, 10,000 zip members), fail closed past them: agree.

## Notes, not blocking

- This pull request gets no `secret-scan` run (a `pull_request_target` workflow runs only from the base). The first pull request after the merge is the first real run; the integrator checks it with a probe.
- Red team S2 also asks for installing both hooks to be a rule in CLAUDE.md and in every temp brief. The branch documents it in README.md only, which is right: CLAUDE.md is a binding doc and the briefs are god's.
