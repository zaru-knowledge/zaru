# Zaru

**See no user, hear no query, speak no secret.**

Zaru provides anonymous, zero-knowledge sign-in and private encrypted storage for apps, and none of it relies on number theory. The server can't tell who signed in, what they stored, or what they read. The name comes from the three wise monkeys: Mizaru, Kikazaru, Iwazaru.

Status: planning. The first SDK is Flutter (iOS, Android, Web).

| Doc | What it is |
|---|---|
| [docs/decisions.md](docs/decisions.md) | Binding decisions |
| [docs/owner-queue.md](docs/owner-queue.md) | Open questions for the owner (until GitHub issues exist) |
| [docs/architecture.md](docs/architecture.md) | System design and open protocol problems |
| [docs/implementation-plan.md](docs/implementation-plan.md) | Epics, tasks, dependencies, milestones |
| [docs/product.md](docs/product.md) | Product, integration modes, pricing meters |
| [CLAUDE.md](CLAUDE.md) | Operating rules for agents |

## Repo layout

| Path | What goes there | Licence |
|---|---|---|
| `core/` | Rust workspace: the shared core (`zaru` crate) | Apache-2.0 |
| `circuits/` | STARK circuits | Apache-2.0 |
| `services/` | Server-side services | AGPL-3.0-only |
| `sdk/flutter/` | `zaru_flutter` package | Apache-2.0 |
| `sdk/server/` | Rust and Node server SDKs | Apache-2.0 |
| `apps/regression/` | Regression app (D-025) | Apache-2.0 |
| `redteam/` | Red-team harness (D-024) | Apache-2.0 |
| `infra/` | Cloud-neutral infra modules | Apache-2.0 |
| `docs/` | Decisions, plan, architecture, spec | Apache-2.0 |

Every path is protected except the light-review list in [.github/protected-paths](.github/protected-paths).

## Commits

Commits follow conventional commits (owner answer E0.1-2). Turn on the local check once per clone by copying the hook into your local hooks directory:

```sh
cp tools/git-hooks/commit-msg "$(git rev-parse --git-path hooks)/" && chmod +x "$(git rev-parse --git-path hooks)/commit-msg"
```

Do not point `core.hooksPath` at the tracked `tools/git-hooks/`: any branch could then add hooks there that run on your machine as soon as you check it out. Copy again after the hook changes.

The secret check (cards HAG-76, HAG-78) refuses a secret (gitleaks, with the reviewed allow-list in `.github/gitleaks.toml`), an absolute local path (a `Users` or `home` folder followed by a name, in any case, after any `/`, `\` or drive prefix) or an email address that is not a GitHub no-reply, reserved example or listed address. It decodes first: UTF-16 and UTF-32, gzip, zlib, bzip2, xz, zip members and PDF streams (fail closed past a size cap or on a decode error), then URL, JSON, C and HTML escapes and Unicode NFKC. It checks added lines, binary content, file names, commit messages, author and committer names and emails, and branch names, and prints only where a finding is and which rule, never the value. It guards against accidents; a writer who encodes a secret on purpose (base64 emails and paths, for example) is out of scope.

Test vectors are scanned more loosely in one narrow way. In `core/zaru/tests/vectors/rfc8452/` and `core/zaru/tests/vectors/wycheproof/`, a line that is exactly one key field of that source (`Key =`, `Record authentication key =` or `Record encryption key =` in RFC 8452 text; `"key":` in Wycheproof JSON) with a value of 32 or 64 lower-case hex digits is not reported (`.github/gitleaks.toml`). Residual risk: a real 128-bit or 256-bit key written as hex in one of those fields, in one of those two folders, passes the scan; never build vectors from a real key. Every file under `core/zaru/tests/vectors/` must have a name of lower-case letters, digits, `-` and `_` with a `.json`, `.txt` or `.rsp` extension, so that no name can fall under gitleaks' built-in path allow-list, which skips a file for every rule; the check refuses any other name, and `tools/test_pre_commit.py` proves the rule against the list inside the pinned gitleaks.

Install it twice per clone, as a pre-commit hook and as a pre-push hook (the same file). The pre-push hook is the one that matters on a public repo: a pushed branch is public at once, and git skips the pre-commit hook on `--no-verify`, `cherry-pick`, `merge`, `rebase`, `am` and `revert`, while every pushed commit goes through pre-push. It needs `python3` and the pinned gitleaks, installed with its SHA-256 checked:

```sh
sh tools/install-gitleaks.sh "$HOME/.local/bin"   # then make sure that folder is on PATH
hooks="$(git rev-parse --git-path hooks)"
for h in pre-commit pre-push; do cp tools/git-hooks/pre-commit "$hooks/$h" && chmod +x "$hooks/$h"; done
```

Before merging a pull request through the API, the merging agent checks the merge title and message (and the branch name, which GitHub's default message quotes) with the copy from `main`: write them to a file, then run `python3 tools/git-hooks/pre-commit --range origin/main origin/main --message-file <file>`.

CI runs the same check (`secret scan (gitleaks, local paths, emails)` in `.github/workflows/secret-scan.yml`) on every commit of a pull request and on the title, body and branch name. It runs on `pull_request_target`, so the workflow, hook, installer and config all come from the base branch and the pull request is read as git data only. Tests: `python3 tools/test_pre_commit.py` and `python3 tools/test_redteam_pr12.py`.

Allowed types: `feat`, `fix`, `docs`, `chore`, `refactor`, `test`, `ci`, `build`, `perf`, `revert`. The scope is optional and free-form; `!` or a `BREAKING CHANGE:` footer marks a breaking change. Tests: `sh tools/test-commit-msg.sh`. E0.2 runs the same check in CI.

Licences (D-022, owner answers E0.1-3 and E0.1-4): `AGPL-3.0-only` for `services/`; Apache-2.0 for everything else, including the root files and tooling (see [LICENSE](LICENSE)). Every source file carries an `SPDX-License-Identifier` header.
