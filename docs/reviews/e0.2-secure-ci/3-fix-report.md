# Fix 1: secure CI (PR #4, cards HAG-76, HAG-78)

Not a review. Fix by worker-zaru-sci-fix1 (temp), 2026-12-10, on `e0.2-secure-ci` from `83e782b`, with red team 1 (`2-redteam.md`, `fd8333f`) and review 2 (`2-review.md`, `19a3471`) merged in first.

Owner, on HAG-76: "Ensure code and files committed are always secure from hereon out." The owner approved gitleaks and making its check required (HAG-78), which settles the review's merge precondition.

## Scope (decided by god, the integrator)

The threat is **accidental** leaks by agents and people, not a writer who disguises data on purpose: anyone with write access can always encode a secret deliberately. So the findings are fixed by class, not by listing each bypass:

1. One normalisation step before every check (decompress, decode UTF-16/32, then URL, JSON/C and HTML unescaping, NFKC, case-fold), with gitleaks and the path and email rules run on the result.
2. Commit messages, file names, branch names, author and committer names and the pull request title and body go through gitleaks too.
3. Path rule: a `users` or `home` folder after any separator, drive or mount prefix, followed by a name, whatever comes before, in any case.
4. Email rule after normalisation; only the GitHub no-reply domain and listed addresses.
5. Matched values are never printed.
6. A pre-push mode, and both hooks documented.
7. No head-copy fallback; the scan runs from the base branch on `pull_request_target`; job name kept.
8. Push-to-main scans are never cancelled.

**Out of scope:** base64-encoded emails and paths (gitleaks still decodes base64 for secrets), and any other deliberate encoding (rot13, split strings, `name at domain dot com`, zero-width characters).

## Findings map

Line numbers are on this branch's tip. "Hook" is `tools/git-hooks/pre-commit`; "tests" is `tools/test_pre_commit.py`; "workflow" is `.github/workflows/secret-scan.yml`.

| Finding | Fix | Tests |
|---|---|---|
| RT B1: secrets in messages, file names, author names | `Scan.commit_meta` (hook:634) sends author and committer names and emails and the message through `Scan.text` (hook:558), which runs the rules and queues every form for gitleaks; `Scan.names` (hook:592) does the same for file names; `gitleaks_forms` (hook:724) scans the queue | tests:413 `test_range_metadata_secrets`, tests:437 `test_message_file` |
| RT B2: UTF-16 and compressed blobs | `blob_texts` (hook:416): `_expand` (hook:343) decompresses gzip, zlib, bzip2, xz, zip members and PDF FlateDecode streams, nested to `MAX_DEPTH`, capped at `MAX_EXPANDED` (hook:134), fail closed (`Uninspectable`); `_decodings` (hook:390) adds UTF-8, UTF-16 and UTF-32 views. `needs_blob_scan` (hook:515) picks blobs by content (NULs, byte-order mark, format magic), not git's binary test, since git calls some compressed files text | tests:159 `Normalise`, tests:373, tests:398, tests:404 |
| RT B3, RV should-fix 2, RV nit 1, RT S4, RV nit 5: path forms | `PATH_RE` and `_SEP` (hook:139) match after any `/` or `\` run or a drive, any preceding character, case-folded, any non-separator name (non-ASCII too); `text_forms` (hook:217) decodes `\/`, `%2F`, entities and full-width forms first | tests:70 `LocalPaths`, tests:373 |
| RT B4: encoded emails | `text_forms` decodes `%40`, `&#64;`, `&#x40;`, `@`, full-width at sign (NFKC) before `EMAIL_RE` | tests:114, tests:373 |
| RT S5, RV nit 4: no-reply at any domain | `email_allowed` (hook:159): the no-reply local-part rule is gone; only `users.noreply.github.com`, `EMAIL_ALLOW_LIST` (hook:102) and the reserved example names | tests:114, tests:127 |
| RV should-fix 1, RT N2: values in CI logs | Every finding prints its place and rule only (`Scan.add`, hook:553; `finish`, hook:747); gitleaks writes a JSON report the hook reads, never its own finding output; a file name with a finding prints as `(withheld)` (`Scan.shown`, hook:566) | tests:456 `test_output_never_prints_values`; `assert_masked` in every end-to-end case |
| RT S2, RV should-fix 3, RT N3: commits that skip pre-commit | Pre-push mode (`check_push`, hook:835; chosen by the file name `pre-push`): every commit the remote lacks, plus local and remote branch names. README "Commits" installs the same file as `pre-commit` and `pre-push` | tests:565 to tests:598 (clean push, cherry-pick and merge of a `--no-verify` commit, branch name, message, deletion) |
| RT S3: merge message not scanned before it exists | `--range X X --message-file F` checks a message with no commits; README tells the merging agent to run it on the merge title, message and branch name before calling the merge API | tests:447 |
| RT S1: job runs from the pull request's own `policy.yml` | The job moved to `secret-scan.yml` on `pull_request_target` (workflow:30): it checks out the base as `trusted` and fetches the head as git data with `sparse-checkout: "!/*"` (workflow:80), the way `review-gate.yml` does. On a push to `main` the trusted copy is `main` before the push (`before`), never the pushed commit; a zero or missing `before` fails. The job name `secret scan (gitleaks, local paths, emails)` is kept; it is gone from `policy.yml` | tests:626 |
| RV should-fix 4: head-copy fallback | Removed from the workflow and the hook: CI passes `--config` from the trusted checkout; without it the hook reads the BASE commit's config and fails closed (exit 2) if missing (`check_range`, hook:801) | tests:471, tests:481 |
| RV nit 2: work-tree `.gitleaksignore` silences local mode | Local mode no longer runs `gitleaks git --staged` on the work tree; staged lines go through `gitleaks dir` on a private temporary folder | tests:524 |
| RV nit 3: push scans cancelled | `cancel-in-progress` is true only for pull request runs, and push runs group by commit (workflow:42) | tests:636 |
| RT N1: `<id>+<login>` no-reply address names an account | Accepted: the commit identities on `main` already use it | tests:127 |
| RT N4, agent choice 2: placeholders | Kept, plus `name`, and any name that starts with `<`, `$`, `%`, `{`, `*` or `~` (templates and variables) | tests:101 |
| RT N5 | No change needed (the head-copy window is gone) | |
| RT regression list | One test per row of B1 to B4 and the cherry-pick and merge cases | tests:70 to tests:640 |

## Agent choices (implementation mechanics; reverse if wrong)

1. **All-digit name segments are allowed** (`/users/42`): a REST id names nobody. The red team suggested it (S4).
2. **Reserved example domains stay allowed** (`example.com`, `.invalid`, `.test` and the like). They belong to nobody by RFC 2606 and 6761, and CI test identities and commit messages on `main` use them. The scope line "only the GitHub noreply domain and the listed addresses" was read as aimed at the no-reply local-part rule (S5). `noreply@github.com` (GitHub's merge committer) and `noreply@anthropic.com` (the Co-Authored-By trailer) are now on `EMAIL_ALLOW_LIST` by name.
3. **A reviewed path allow-list** (`PATH_ALLOW_LIST`, hook:118). The wider rule matches two public academic web addresses already on `main` in `docs/research/availability-rollback.md` (lines 185 and 191), a shortened quote of one in the review notes, and a test string in this branch's first commit. Without the list, the push scan of this branch's own commits would fail. Each entry is anchored on the whole address.
4. **gitleaks runs on the forms before case-folding**: its rules are case-sensitive, so a folded copy would hide AWS-style keys. The path and email rules run on the folded forms.
5. **Every intermediate form is checked**, not only the last, so a decoding step can never hide what the raw text shows (for example `\x` in a Windows path).
6. **The push that merges this branch fails its `secret-scan` run once**: `main` before it has no hook, and there is no fallback to the pushed copy (an automated security review on this fix asked for `before` too). Every later push is scanned normally.
7. **Pre-push config**: the remote's `main` copy, else the pushed commit's (a local guard, not the trust anchor).
8. **Caps**: 64 MiB expanded per blob, nesting depth 4, 10,000 zip members. An encrypted zip member counts as a decode error.

## Checks run

- `python3 tools/test_pre_commit.py` with the pinned gitleaks 8.30.1 (macOS arm64): 49 tests, OK. The other tool tests in the `policy` job pass.
- The hook over this branch's whole range (`--range main HEAD --config .github/gitleaks.toml`): clean. Over the full history of `main`: clean once the allow-list entries were added.
- This pull request gets no `secret-scan` run: a `pull_request_target` workflow runs only once its file is on the base branch. The first pull request after this merges is the first real run. The push run for this merge fails closed once (agent choice 6); every later push to `main` is scanned.

## For the integrator

- After merging, add `secret scan (gitleaks, local paths, emails)` to the required checks of ruleset 29154255 (owner approval on HAG-78). It is now the job of `secret-scan.yml`, not of `policy.yml`.
- `pull_request_target` and `push` are both on the org's allowed event list.
- Red team S2 also asks for installing both hooks to be a rule in CLAUDE.md and in every temp brief. CLAUDE.md is a binding doc and the briefs are god's, so this branch only documents it in README.md.

## Threat note

An agent or person who pastes a token, a local path or a personal email into a file, a commit message, a file name, a branch name or a pull request, in plain text, an escaped or encoded form, a UTF-16 file or a compressed file, is stopped by pre-push before the push and by CI before the merge. CI runs only base-branch code on the pull request's git data, so a pull request cannot switch the check off. Logs never hold the value. A writer who sets out to hide data (base64, custom encodings) can still get it past the check. That is out of scope by decision, because write access always allows it.
