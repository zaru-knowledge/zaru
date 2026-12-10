<!-- SPDX-License-Identifier: Apache-2.0 -->
# Fix 1: secret-scan-vectors (PR #12)

Not a review. Fix by worker-zaru-pr12-fix1 (temp), 2026-12-10, on `secret-scan-vectors` from `6873ed9`, with `origin/main`, review 1 (`1-review.md`, `ac1ccca`) and red team 1 (`1-redteam.md`, `21e31c2`, PoCs `tools/test_redteam_pr12.py`) merged in first. gitleaks 8.30.1 (the pin). Line numbers refer to this fix's tip.

## Map of findings

| Finding | Fix | Proof |
|---|---|---|
| B1 (review and red team): a vector file named to fit the default entry `Database.refactorlog` skips every rule | The class is closed, not only that name. (1) Name rule: any file under `core/zaru/tests/vectors/` (prefix compared without regard to case) whose name is not lower-case letters, digits, `-`, `_` plus `.json`, `.txt` or `.rsp`, or is one of `VECTOR_NAMES_REFUSED`, is a finding: in pre-commit, pre-push and the CI secret scan (`--range`) (`tools/git-hooks/pre-commit:609-614`, `:736-775`). (2) `VECTOR_PATH` (the only paths the forms scan writes at their repo path) is now lower case only and limited to the two folders with an entry (`:764-766`); `mirror_path` also applies the name rule (`:778-783`). | `DefaultPathAllowList` in `tools/test_pre_commit.py:553` reads the default config out of the pinned gitleaks binary (checks `gitleaks version` against `VERSION=` in `tools/install-gitleaks.sh`), takes every global path entry, and decides over all strings, with an automaton product (`compile_nfa`, `witness`, `:477-550`), that no path `VECTOR_PATH` allows, minus the refused names, matches any entry, with and without a `./` prefix. An entry the model cannot read fails the test. A gitleaks upgrade that adds an entry an allowed path fits fails it too. Not vacuous: it finds the B1 path under the old `VECTOR_PATH`, Python's `re` agrees, and every refused name is shown to be needed. End to end: `test_range_vector_name_policy`, the three review names in `test_range_vector_hex_key_outside_vector_paths_fails`, and the four B1 PoCs. |
| Option to turn off the default global path allow-list | Not available. In gitleaks 8.30.1, `[extend] useDefault = true` merges the default allow-lists unconditionally (`config/config.go`, `extend`: "append allowlists, not attempting to merge"). `[extend]` only has `disabledRules`, which drops rules, not allow-lists. The other way, `useDefault = false` with a copy of the default rules, is the hand copy the brief rules out. | |
| False comment at `pre-commit:736` ("matches none of those entries") | Replaced by the comment at `:736-761`, which says why a reading of the list is not a proof and points to the test that is one. | |
| S1 (red team): any hex value under any key passes | Two entries in place of one (`.github/gitleaks.toml:59-73`), `regexTarget = "line"`: the whole line must be one key field of that source (`Key =`, `Record authentication key =`, `Record encryption key =` in `rfc8452/*.txt`; `"key":` in `wycheproof/*.json`) with exactly 32 or 64 lower-case hex digits. Those are the only fields and lengths `generic-api-key` flags in PR #9's vectors (profiled: 50 RFC lines of 32, 153 Wycheproof lines of 32 and 64). The NIST CAVP SHAKE256 files flag nothing, so `nist-cavp/` has no entry. | `test_s1_hex_real_secrets_in_vector_file` (all 10 cases, including `twilio_auth_token`, `private_key`, `password`, `secret_key_base`) now fails the scan as it should. `test_range_vector_entry_is_narrow` adds other key names, upper case, lengths 40, 48 and 128, a second field on the line, and RFC/JSON lines in the wrong folder. |
| Review S1: the shape rests on a hand copy of the default list | As B1: the property is now checked against the list inside the pinned binary. | `DefaultPathAllowList` |
| Review S2: a hex-only secret in a vector folder passes | Narrowed by the S1 fix. README "Commits" (`README.md:46`) now states the loosening and the residual risk: a real 128-bit or 256-bit key written as hex in one of those fields, in one of those two folders, passes. | |
| Nit 1: comment said `core/*/tests/vectors/<source>/` | Rewritten for the two folders in `core/zaru` (`tools/test_pre_commit.py`, the comment above `default_only_config`). | |
| Nit 2: `"<hex> <token>"` passes | Now fails: the line entry needs the whole line to be the key field. | `test_range_vector_entry_is_narrow` |

The red-team PoCs stay as tests in `tools/test_redteam_pr12.py`, unchanged, and now run in CI (`.github/workflows/policy.yml`, tool tests). Changed tests: `CAVP` now names a lower-case file and is expected to fail (no entry); `test_mirrors_only_vector_files` moves `nist-cavp/` paths and capitals to the refused side; the case-clash part of `test_range_vector_forms_in_several_layers` cannot happen for vector files any more (capitals are refused), so `test_place_folds_case_and_folders` checks `_place` on its own.

## What I ran

| Check | Result |
|---|---|
| `python3 tools/test_pre_commit.py` | 64 tests, OK |
| `python3 tools/test_redteam_pr12.py` | 10 tests, OK: every PoC now sees the scan fail |
| PR #9 range (`--range origin/main origin/e1.4-aead-kdf-pad`, 8 commits), new hook and config | gitleaks: no finding (1,218 `generic-api-key` findings with main's config). The hook fails it on file names only: `nist-cavp/SHAKE256{LongMsg,Monte,ShortMsg,VariableOut}.rsp` and `core/zaru/tests/vectors/README.md` |
| Same range, new config, name rule switched off in a scratch copy of the hook | clean |

## For PR #9

Once this merges, PR #9 needs to (a) rename the four NIST files to lower case (for example `shake256shortmsg.rsp`) and (b) move `core/zaru/tests/vectors/README.md` out of `core/zaru/tests/vectors/` (for example to `core/zaru/tests/vectors.md`), or give it a name the rule allows. That follows from the brief ("any file under core/zaru/tests/vectors/"), which I applied as written. If the owner wants a README in that folder, the name rule needs a reviewed exception, and the proof would cover it.

## Threat note

An attacker, or an accident, could try to land a secret in a vector file. Now only a line that is exactly one key field of RFC 8452 or Wycheproof, with a 32 or 64 lower-case hex value, in one of two folders, passes `generic-api-key`. Every other rule, and every other line, still applies. No vector file can carry a name that gitleaks' built-in path list skips: the hook refuses such names, and a test proves the rule against the list in the pinned binary on every run, so a gitleaks upgrade that adds an entry fails CI before it can open a hole. The CI secret scan runs the base branch's hook, so the name rule binds pull requests once this change is on `main`.
