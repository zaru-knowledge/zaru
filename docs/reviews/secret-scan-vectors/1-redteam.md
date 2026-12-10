<!-- SPDX-License-Identifier: Apache-2.0 -->
# PR #12 secret-scan-vectors: red team 1

Branch `secret-scan-vectors`, tip `6873ed9`. Scope: the gitleaks.toml
allow-list entry for hex keys in test-vector files and the hook's
`VECTOR_PATH` / layered forms scan (`tools/git-hooks/pre-commit`).
Attack list written before reading any implementer notes. gitleaks 8.30.1,
its default config read from the upstream `v8.30.1` tag.

PoC tests: `tools/test_redteam_pr12.py` (run
`python3 tools/test_redteam_pr12.py`). Each test asserts the scan SHOULD
fail; a failing test is a reproduced bypass. `PR12_HOOK=<copy of main's
pre-commit>` runs the same tests with main's hook and the PR's config.

## Verdict: FAIL (1 blocker, 1 should-fix)

| Test | PR hook (6873ed9) | main hook, same config |
|---|---|---|
| test_b1_range_pat_in_refactorlog_vector_file | **bypass** | caught |
| test_b1_range_private_key_in_refactorlog_vector_file | **bypass** | caught |
| test_b1_staged_pat_in_refactorlog_vector_file (pre-commit) | **bypass** | caught |
| test_b1_pre_push_pat_in_refactorlog_vector_file | **bypass** | caught |
| test_b1_control_refactorlog_outside_vectors_caught | caught | caught |
| test_b1_control_email_and_path_still_caught | caught | caught |
| test_s1_hex_real_secrets_in_vector_file (10 cases) | **all 10 pass** | caught |
| test_p_path_tricks_hold | caught | caught |
| test_p_symlink_at_vector_path | caught | caught |
| test_p_encoded_token_in_vector_file | caught | caught |

## B1 (blocker): gitleaks' default path allow-list matches inside VECTOR_PATH

gitleaks 8.30.1's default global allow-list has the unanchored path regex
`'''Database.refactorlog'''` (the `.` is any character). A file such as
`core/zaru/tests/vectors/wycheproof/Database_refactorlog.json` or
`.../xDatabase-refactorlog.txt` fits `VECTOR_PATH`
(`tools/git-hooks/pre-commit:741-744`) and the gitleaks.toml path entry
(`.github/gitleaks.toml:55`). gitleaks skips it in the history scan (as
before) and now also in the forms scan, because the PR writes the form at
its repo path (`tools/git-hooks/pre-commit:785`). Result: a GitHub token or
a PEM private key in that file passes CI (`--range`), pre-commit and
pre-push, with no gitleaks finding at all. Global path allow-lists need no
rule match, so this is not limited to hex or to `generic-api-key`.

On main, the forms scan writes every form as `<n>.txt` and catches all four
cases; the PR's comment says the shape "matches none of those entries"
(`tools/git-hooks/pre-commit:736`), which is false. The hook's own local
path and email checks do not use gitleaks and still fire.

Fix direction (for the implementer): exclude every default path entry, not
a hand list (`:743` names only three), or check written names against the
default list at run time, or keep neutral names and apply the vector
condition in the hook instead of through gitleaks' path matching. Make B1
a permanent regression test.

## S1 (should-fix): any hex value under any key name passes in a vector file

The entry (`.github/gitleaks.toml:52-57`) allows every `generic-api-key`
finding whose value is hex, whatever the key name and length. Real secrets
are often hex: all 10 cases in `test_s1_hex_real_secrets_in_vector_file`
pass (in `wycheproof/*.json` and `nist-cavp/*.rsp`): `twilio_auth_token`
and `datadog_api_key` (32 hex), `private_key` (64 hex, a raw AES-256 or
Ethereum key), `secret_key_base` (256 hex), `password` (32 hex). An agent
that builds vectors from a real key, or pastes config next to vectors, is
the accident class the hook exists for. Narrow the entry with a `line`
target to the key fields the three sources use (`"key"`, `Key =`,
`Record encryption key =` and similar) and/or the key lengths they use
(16, 24, 32 bytes).

## Probes that held

- Case: `Wycheproof/`, `core/Zaru/`, `.JSON`, `.Json` are not allowed
  (Go and Python regexes are case-sensitive; the tmp disk being
  case-insensitive does not matter as `_place` folds case).
- Unicode: Cyrillic look-alikes in folder or file name are not allowed
  (`[A-Za-z0-9_-]` is ASCII in both regexes).
- `..`, leading `./` or `/`, trailing space, `~`, newline, deeper folders:
  git refuses `..`; the rest fail both regexes.
- Other file types in vector folders (`.bin`, `.json.gz`): not allowed.
- Symlink committed at a vector path with a token as its target: caught
  (the blob is written as a regular file in a fresh folder, `open(.., "xb")`).
- Encodings: URL-encoded and HTML-entity tokens in a vector file are caught
  after normalisation; every form of a vector file stays at its repo path,
  so only `generic-api-key` with an all-hex value is allowed in any form.
  A hex-encoded token is hex, so it passes (covered by S1; the hook's
  threat note already puts deliberate encoding out of scope).
- Layers: non-vector items always go to layer 0 under `+other/<n>.txt`;
  vector paths start with `core/`, so they never share a name with them.
  No item other than a `VECTOR_PATH` match is written at a repo path.

## Not tested

The CI workflow on GitHub itself (runs the same hook with `--range` and the
base copy of the config, so the PoCs apply once this config is on main).
