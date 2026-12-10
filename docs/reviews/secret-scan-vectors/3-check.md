<!-- SPDX-License-Identifier: Apache-2.0 -->
# Check 3: secret-scan-vectors, fix 1 (PR #12)

- **Pull request:** #12, branch `secret-scan-vectors`, tip `9e37afb`.
- **Scope:** a narrow re-check of the fix range `6873ed9..9e37afb` (one fix commit `9e37afb`; the rest are merges of `main`, review 1 and red team 1). Read against `1-review.md` (FAIL: B1, S1, S2, two nits), `1-redteam.md` (FAIL: B1, S1) and `2-fix-report.md`. Protected paths throughout (heavy review).
- **Brief from god:** confirm B1 is closed as a class in pre-commit, pre-push and the CI `--range` scan (name rule, plus the automaton test that reads the default allow-list from the pinned gitleaks binary and fails on upgrade); confirm S1 allows only 32 or 64 lower-case hex digits on the sources' key fields; confirm every red-team PoC now fails the scan and runs in CI; confirm no other path or form is scanned less than on `main`; try two fresh bypasses.
- **Checked by:** worker-zaru-pr12-check1 (temp), 2026-12-10. Not the implementer and not an earlier reviewer. gitleaks 8.30.1 (the pin).

## Verdict: PASS

No blocker, no should-fix. One nit (N1), not blocking.

## What I ran

| Check | Result |
|---|---|
| `python3 tools/test_pre_commit.py` at `9e37afb` | 64 tests, OK (includes `DefaultPathAllowList`, 5 tests) |
| `python3 tools/test_redteam_pr12.py` at `9e37afb` | 10 tests, OK: every PoC sees the scan fail |
| 14 probes of my own (below), through the PR's hook and config, `--range` | no bypass |
| The same probes through `main`'s hook and config | same result on every non-control probe |
| Required checks on `9e37afb` | all 4 green: allowed tree entries (M11), policy, review gate, secret scan |

## B1: closed as a class

- **Name rule** (`tools/git-hooks/pre-commit:769-775`, applied at `:609-614` inside `Scan.names`). Any file under `core/zaru/tests/vectors/` (prefix lower-cased first) whose last path part is not `[a-z0-9_-]+\.(json|txt|rsp)`, or is one of the three refused names, is a finding. `Scan.names` is the one path used by the commit walk (`:657`: `--range`, so CI, and pre-push) and the staged scan (`:874`: pre-commit). Names come from `diff-tree`/`diff --cached` with `--no-renames --diff-filter=d`, so the new side of a rename is checked. The four B1 PoCs (range, staged, pre-push) fail the scan.
- **Forms scan** (`:764-766`, `:778-783`). Only lower-case names in `rfc8452/` and `wycheproof/` are written at their repo path; everything else, `nist-cavp/` and capitals included, goes to `+other/<n>.txt` as on `main`.
- **Proof against the binary** (`tools/test_pre_commit.py:553-640`). `setUpClass` fails if gitleaks is missing or `gitleaks version` differs from `VERSION=` in `tools/install-gitleaks.sh` (`:565`). `default_config_from_binary` (`:330`) carves the embedded TOML out of the binary (the marker must occur exactly once) and `default_global_paths` keeps every allow-list without `targetRules`. The NFA product (`compile_nfa`, `witness`) decides over all ASCII strings that no path `VECTOR_PATH` allows, minus the refused names, matches any entry anywhere, with and without `./`. An entry the model cannot parse fails the test (fail closed). It is not vacuous: it finds the B1 path under the old pattern, Python's `re` agrees, and each refused name is shown to be needed. An upgrade of the pin that adds a matching entry fails it.
- **CI:** gitleaks is installed by the pinned installer before the tool tests (`.github/workflows/policy.yml`), so the proof runs on every pull request. As the fix report says, the CI secret scan runs the base branch's hook, so the name rule binds pull requests once this merges.

## S1: closed

- `.github/gitleaks.toml:59-73`: two entries, each `targetRules = ["generic-api-key"]`, `condition = "AND"`, `regexTarget = "line"`. Paths: `^core/zaru/tests/vectors/rfc8452/[a-z0-9_-]+\.txt$` and `^core/zaru/tests/vectors/wycheproof/[a-z0-9_-]+\.json$`. Line regexes are anchored at both ends and allow only `Key`, `Record authentication key`, `Record encryption key` (RFC) or `"key":` (Wycheproof) with exactly 32 or 64 `[0-9a-f]`, then only whitespace (and one comma for JSON). `nist-cavp/` has no entry.
- All 10 S1 cases in `test_s1_hex_real_secrets_in_vector_file` fail the scan; `test_range_vector_entry_is_narrow` (`tools/test_pre_commit.py:786`) covers other key names, upper case, lengths 40, 48 and 128, a second field on the line, and lines in the wrong folder.
- `tools/test_redteam_pr12.py` runs in CI (`.github/workflows/policy.yml:108`).

## No path or form scanned less than on `main`

The fix only narrows: the name rule is new refusals; `VECTOR_PATH` lost `nist-cavp/` and capitals (both go back to `+other/`, as on `main`); the entry lost `nist-cavp/`, upper case, other key names and other lengths. Against `main` as a whole, the only loosening left is the intended one (S2, the residual risk the README now states at `README.md:46`). Non-vector items still go to `+other/<n>.txt`; messages, names and author fields carry no path. Every non-control probe below gives the same exit code with `main`'s hook and config as with the PR's.

## Fresh bypass attempts

Each probe is one commit on a throwaway repo, scanned with `--range` through the PR hook and config. Exit 1 is a finding. `HEX32`/`HEX64` are hex shapes, `TOK` a non-hex generic-key shape.

| Probe | PR | main |
|---|---|---|
| **1. Key field inside a JSON string value:** `"comment": "{\"key\": \"HEX32\"}",` in `wycheproof/a.json` | 0 | 0 |
| **2. Token after the hex on a key-field line:** `Key = HEX32 TOK` in `rfc8452/a.txt` | 1 | 1 |
| Same with a tab and `HEX64` | 1 | 1 |
| `"key": "HEX32", "api_token": "TOK",` | 1 | 1 |
| `"key": "HEX32\napi_token = TOK",` (escaped newline: the forms scan decodes it) | 1 | 1 |
| `"key": "HEX32" token = <GitHub PAT>` | 1 | 1 |
| `"key": "HEX32",` then `"api_secret":` and `"TOK"` on the next two lines (a match across lines) | 1 | 1 |
| `"key": "TOKTOK",` (non-hex value) | 1 | 1 |
| `"key":` with 40 hex digits | 0 | 0 |
| `Record encryption key =` with upper-case hex | 1 | 1 |
| GitHub PAT in `wycheproof/node_modules/a.json` (a skipped folder below the vector folder) | 1 | 1 |
| `"api_token": "TOK"` in `vectors/vendor/a.json` | 1 | 1 |
| Control: `  "key": "HEX32",` in `wycheproof/a.json` | 0 | 1 |
| Control: `Key = HEX64` in `rfc8452/a.txt` | 0 | 1 |

Probe 1 and the 40-digit line pass on both branches: gitleaks raises no finding on either line under its own rules (the scan is not the reason they pass), so neither is a weakening. Probe 1 cannot reach the allow-list anyway: the line regex needs the line to start with the key field. The line target removes the "hex then token" gap that review 1 nit 2 named: any extra text on the line keeps the finding. A `"key":` line can only be allowed with a 32 or 64 lower-case hex value, so the most that passes is the stated residual risk.

## Findings from review 1 and red team 1

| Finding | Status |
|---|---|
| B1 (review, red team) | Closed, above |
| S1 (red team) | Closed, above |
| Review S1 (hand copy of the default list) | Closed: checked against the pinned binary |
| Review S2 (hex secret in a vector folder) | Narrowed to two fields and two lengths; stated in `README.md:46` |
| Nit 1 (comment named `core/*`) | Fixed |
| Nit 2 (`"<hex> <token>"`) | Fixed (probes 2 to 6) |
| False comment at the old `pre-commit:736` | Replaced (`:736-760`) |

## Nit (not blocking)

**N1.** `README.md:46` says the name rule makes sure "no name can fall under gitleaks' built-in path allow-list". It checks the last path part only. A folder part below `core/zaru/tests/vectors/` (for example `node_modules/`) can still fit a default entry, so the history scan skips that file. The forms scan catches it (it goes to `+other/`), exactly as on `main` (probe `wycheproof/node_modules/a.json`), so it is no weakening. The sentence could say "file name" or the rule could also cover folder parts. Not needed for this merge.

## For PR #9

As the fix report says: once this merges, PR #9 must rename the four `nist-cavp/SHAKE256*.rsp` files to lower case and move `core/zaru/tests/vectors/README.md` out of that folder (or ask the owner for a reviewed exception).

## Threat note

An attacker, or an accident, could try to land a secret in a vector file. After this fix only a line that is exactly one key field of RFC 8452 or Wycheproof, holding 32 or 64 lower-case hex digits, in one of two folders, escapes `generic-api-key`; every other rule and line still applies. A file name that gitleaks' built-in path list would skip is refused in every scan, and a test proves that against the list in the pinned binary on every CI run, so a gitleaks upgrade cannot open the hole silently. The remaining risk is a real 128-bit or 256-bit key written as hex into one of those fields, which the README states.
