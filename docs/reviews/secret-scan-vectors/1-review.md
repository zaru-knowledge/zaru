# Review 1: secret-scan-vectors (PR #12)

Second review by worker-zaru-pr12-review (temp), 2026-12-10, of branch `secret-scan-vectors` at tip `6873ed9`. Diff against `origin/main` at the branch point (`f35b254`): `.github/gitleaks.toml`, `tools/git-hooks/pre-commit`, `tools/test_pre_commit.py`. All three are protected paths (heavy review). Line numbers refer to the tip. The reviewer decides nothing.

## Verdict: FAIL, one blocker, two should-fixes, two nits

The gitleaks entry itself is right: it matches only hex values in the three named folders, for the `generic-api-key` rule only. The hook change is not: it lets every gitleaks rule, not only `generic-api-key`, skip a vector-folder file whose name matches gitleaks' default `Database.refactorlog` path entry. That file is caught on `main` today. The tests do not cover it.

## What I ran

| Check | Result |
|---|---|
| gitleaks on PATH | 8.30.1 (the pinned version) |
| Both local hooks (pre-commit, pre-push) | installed per README "Commits" (main's copy) |
| `python3 tools/test_pre_commit.py` | 56 tests, OK (49 on main plus 7 new) |
| PR hook and config over the E1.4 branch (`e1.4-aead-kdf-pad`, 8 commits, `--range origin/main`) | clean |
| main's hook with the PR config over the same range | FAIL: 4 `generic-api-key` findings after normalisation in `aes_gcm_siv_test.json`, so the hook change is needed as well as the entry |
| Every vector file on the E1.4 branch against the entry's path regex | all 6 match; `README.md` and the `.rs` files do not |
| Probes, below | one weakening found |

Probes: a throwaway SHA-256 repo with the PR's `gitleaks.toml` in a base commit, one commit per probe, run with `--range base HEAD --config ...` (the CI command) through the PR hook and through main's hook. Exit 1 is a finding. No probe printed its value.

| Probe | PR hook | main hook |
|---|---|---|
| GitHub token in `core/zaru/tests/vectors/wycheproof/Database_refactorlog.json` | **0** | 1 |
| Non-hex key in `.../wycheproof/Database-refactorlog.txt` | **0** | 1 |
| GitHub token in `.../nist-cavp/xDatabaseXrefactorlogY.rsp` | **0** | 1 |
| Control: GitHub token in `.../wycheproof/aes.json` | 1 | 1 |
| Hex-only value in `.../wycheproof/aes.json` (allowed by design) | 0 | 1 |
| Upper-case hex in a vector file (allowed by design) | 0 | 1 |
| Hex key in `docs/notes.md` | 1 | 1 |

## Checks against the brief

1. **The entry matches only hex values in the three folders: confirmed.** `.github/gitleaks.toml:51-57`. `condition = "AND"` needs both the path and the value regex. The path regex is anchored at both ends (Go `$` is end of text without `(?m)`), names the crate `core/zaru` and the three folders, and allows one file name of `[A-Za-z0-9_-]` with a `.json`, `.txt` or `.rsp` extension, so no deeper folder and no `..`. The value regex `^[0-9a-fA-F]+$` targets the secret only. `targetRules = ["generic-api-key"]` leaves every other rule in force (control row: a GitHub token in a vector file still fails).
2. **The hook change does not weaken any other path or form: not met.** Blocker B1. Apart from it, non-vector items go to `+other/<n>.txt` (`pre-commit:745`, `:788-790`), which matches no default path entry. Commit messages, author fields and file names carry no path (`:568`, `:617`), so they are never mirrored. The cwd change keeps the config and report in their own private folder (`:677-693`). The `.gitleaksignore` and inline-allow defences are unchanged (`:684-685`).
3. **The tests prove both: partly.** `test_range_vector_hex_keys_allowed` (`test_pre_commit.py:384`) shows the entry is not vacuous in both scans. `test_range_vector_hex_key_outside_vector_paths_fails` (`:398`) covers path shapes and four default-list names. `test_range_real_token_in_vector_path_fails`, the layering, staged and pre-push tests cover the rest. Missing: the `Database.refactorlog` shape (B1), and a test that the mirrored shape stays clear of the default list as gitleaks changes (S1).

## Blocker

**B1. A vector-folder file named like `Database?refactorlog` skips every gitleaks rule in both scans.** `tools/git-hooks/pre-commit:741-744` (`VECTOR_PATH`) and the claim at `:736-739` that the shape "matches none of those entries". gitleaks 8.30.1's default global path allow-list (embedded in the binary) holds the unanchored, unescaped entry `Database.refactorlog`, where `.` is any character. `Database_refactorlog.json`, `Database-refactorlog.txt` and `xDatabaseXrefactorlogY.rsp` fit `VECTOR_PATH`, so the forms scan now writes them at their repo path and gitleaks skips the whole file for all rules. The history scan already skips them, so on this branch nothing scans them; on `main` the forms scan writes them as `<n>.txt` and catches the token (probe rows 1 to 3). This is a weakening of a path and of rules other than `generic-api-key`, and it is reachable by accident only with an odd file name, but the brief asks for no weakening. Possible fixes, for the author to choose: exclude `Database.refactorlog` in the lookahead at `:743`; or, better, have `mirror_path` refuse any name that a default path entry matches (see S1); then add the three names to the list at `test_pre_commit.py:413-418`.

## Should-fix

**S1. The mirrored shape depends on a hand copy of gitleaks' default path list.** `tools/git-hooks/pre-commit:730-744`. The safety argument is a reading of today's default list; B1 shows that reading is easy to get wrong, and a gitleaks upgrade (`tools/install-gitleaks.sh` pin) can add entries silently. Add a test that checks every name `VECTOR_PATH` can produce against the default list of the pinned gitleaks: for example, write probe files at mirrored names holding a known token and assert the forms scan alone reports them, including a name per default entry that could fit the shape. That turns the comment into a checked property.

**S2. A hex-only secret in a vector folder passes.** `.github/gitleaks.toml:51-57` (probe rows 5 and 6). This is what the brief asks for, and the comment at `:36-50` says so in its own terms. Recording it because hex is a common secret shape (raw keys, some API tokens): the residual risk is a real hex secret pasted into one of these three folders. Worth one line in the README "Commits" section (`README.md:44`), which describes the allow-list but not this exception, so a reader of the README knows the folders are scanned more loosely.

## Nits

1. `tools/test_pre_commit.py:377`: the comment says `core/*/tests/vectors/<source>/`; the entry and `VECTOR_PATH` allow only `core/zaru`.
2. A value of hex, a space, then a token (`"key": "<hex> <token>"`) in a vector file passes on this branch. On `main` it fails only because the hex part is flagged; the token part matches no rule either way. Not a regression of this change; noted so nobody reads the "hex then non-hex tail" test (`test_pre_commit.py` in `test_range_real_token_in_vector_path_fails`) as covering it.

## Threat note

An attacker, or an accident, could use the vector exception to land a secret in the public repo. The entry limits that to `generic-api-key` findings whose whole value is hex, in three named folders. B1 is the one way found in which the hook change reaches further: a file name chosen to fit a sloppy default entry turns off all rules for that file. Once B1 is fixed and S1 adds a check, I found no other way past.
