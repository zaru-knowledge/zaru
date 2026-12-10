# E1.4 check 4: PR #17 (fix 1 and finalize)

- **Pull request:** #17, branch `e1.4-aead-kdf-pad-2`, tip `05e0ddd` (base `438573f`). Replaces #9 (`e1.4-aead-kdf-pad`, tip `db183b1`).
- **Read against:** [1-review.md](1-review.md), [1-redteam.md](1-redteam.md), [2-fix-report.md](2-fix-report.md), [3-finalize.md](3-finalize.md), hive card HAG-81 (`humanQA`), `CLAUDE.md`, D-044, D-045, D-049, ADR-0079.
- **Date:** 2026-12-10.
- **Verdict: FAIL (cannot merge).** Checks (1) and (2) below PASS on their content, and all 8 CI checks on `05e0ddd` are green. But `main` moved to `b22404e` (#15, D-048) after #17 was opened, and #17 no longer merges: `docs/decisions.md` conflicts (F1). Resolving it is an edit to the work and to a protected path, so it is out of this check's scope. No merge; PR #9 left open.

## Finding

- **F1 (blocker): merge conflict with `main` in `docs/decisions.md`.** `git merge-tree --write-tree origin/main origin/e1.4-aead-kdf-pad-2` reports `CONFLICT (content): Merge conflict in docs/decisions.md`. `main` (`b22404e`) added the D-048 row after D-047 (`docs/decisions.md:56` on `main`); #17 adds the D-049 row at the same place (`docs/decisions.md:56` on `05e0ddd`). `docs/owner-queue.md` and `docs/adr/0079-crypto-library-selection.md` merge without conflict. Fix: merge `origin/main` into `e1.4-aead-kdf-pad-2`, keep both rows (D-048, then D-049), and let CI run again (the merge also brings `main`'s new `.github/protected-paths`, `policy.yml` and `tools/protected_paths.py`).
- **N1 (with F1): stale sentence in the D-049 row.** `docs/decisions.md:56` (at `05e0ddd`) ends "D-048 is held by the open PR #10, so this row is D-049." PR #10 was replaced by #15, which merged D-048. Update the sentence when resolving F1.
- **N2: PR body is stale in two places.** It says the KDF framing is "pending E1.4-2" and the Argon2id bounds are "marked as an agent default", both answered on HAG-81. The PR body is not a committed file; fix it before merging so the merge message does not repeat it.

## (1) The fix (fix 1, `e231278..db183b1`)

Checked on the tree of `05e0ddd` (same `core/zaru/src` code as `db183b1` plus the finalize's comment changes, see (2)). `cargo 1.95.0`, macOS aarch64.

| Item | Result |
|---|---|
| `Algorithm` sealed | PASS. `pub trait Algorithm: sealed::Sealed` (`core/zaru/src/alg.rs:95`), `Sealed` in a `pub(crate)` module (`alg.rs:87-91`); `impl sealed::Sealed` next to each of the four `impl Algorithm`. `Aead`, `Kdf`, `PassphraseHash`, `Padding` all have `Algorithm` as supertrait. |
| `AlgorithmId::new` crate-private | PASS. `pub(crate) const fn new` (`alg.rs:72`); fields private. |
| `compile_fail` doctests fail for the right reason | PASS. Both carry the error code (`compile_fail,E0624`, `compile_fail,E0277`, `alg.rs:31`, `:38`), so rustdoc fails them on any other error. The same code in an outside crate gives exactly one error each: E0624 "associated function `new` is private" and E0277 "the trait bound `F: alg::sealed::Sealed` is not satisfied". |
| `Argon2idParams` checked constructor | PASS. Private fields, no `Default`, `new` returns `Result` and checks memory 65,536..=2,097,152 KiB, passes 3..=16, lanes 1..=16 (`core/zaru/src/kdf.rs:190-202`); `Argon2id::hash` refuses salt < 16 and output < 32 and wipes `out` (`kdf.rs:264-267`). |
| `derive_key` refuses empty inputs | PASS. `inputs.is_empty()` returns `Error::Length` (`kdf.rs:99-101`); `derive` refuses an empty label or output (`kdf.rs:125-127`). The trait is sealed, so no outside type can override the default method. |
| `P_MAX` in `open` | PASS. `open` refuses `sealed.len() > P_MAX + TAG_LEN` before allocating (`core/zaru/src/aead.rs:267`); `open_in_place` refuses `buf.len() > P_MAX` and zeroes it (`aead.rs:222-224`). `P_MAX = 1 << 36` (`aead.rs:95`). |
| Doc fixes | PASS. Spot-checked every row of the fix report's tables against the code: nonce section with RFC 8452 §9 (`aead.rs:12-31`), key commitment (`aead.rs:34-42`), `Key256` wiping limits, `Error::Aead` text, `pad.rs` no constant-time claim, KDF/raw-SHAKE256 separation (`kdf.rs:25-38`), id name `size-buckets-4KiB-64KiB-1MiB-16MiB`. |

**Attacks from outside the crate** (a scratch crate depending on `zaru` by path, one example per attempt; none compiled):

| Attempt | Error |
|---|---|
| `AlgorithmId::new(Function::Aead, "AES-256-GCM-SIV")` | E0624, `new` is private |
| `AlgorithmId { function, name }` struct literal | E0451, private fields |
| `impl zaru::alg::sealed::Sealed for F` | E0603, module `sealed` is private |
| `impl Algorithm for F { const ID = Aes256GcmSiv::ID }` | E0277, `F: Sealed` not satisfied |
| `impl Kdf for F` / `impl Aead for F` / `impl Padding for F` | E0277, `F: Algorithm` not satisfied |
| `Argon2idParams { memory_kib: 8, passes: 1, lanes: 1 }` | E0451, private fields |
| `Argon2idParams::default()` | E0277, no `Default` |

At run time from the same crate, `Argon2idParams::new` refuses (65,535, 3, 1), (65,536, 2, 1), (2,097,153, 3, 1), (65,536, 17, 1), (65,536, 3, 0), (65,536, 3, 17), (0, 0, 0) and (`u32::MAX` ×3), and accepts (65,536, 3, 1) and (2,097,152, 16, 16); `hash` with a 15-byte salt or a 31-byte output returns `Error::Params` and leaves `out` all zeros; `derive_key(b"l", &[])`, `derive_key(b"", &[b"x"])` and `derive` into an empty output all fail. Not covered: `unsafe` (`transmute`) from outside, which no Rust visibility rule stops.

**Local runs on the `05e0ddd` tree:** `cargo test --locked --workspace --all-features`: 24 unit, 2 AEAD vector, 4 SHAKE256 vector (renamed files), 1 record round trip (+1 ignored throughput), 1 doctest, 2 `compile_fail` doctests, all pass. `cargo fmt --all --check` and `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`: clean.

## (2) The finalize ([3-finalize.md](3-finalize.md))

**Tree.** The finished #9 tree (`688ea77`) was never pushed and is not in this clone, so it was rebuilt: #9's tip merged with the base, then compared with #17.

```sh
T=$(git merge-tree --write-tree db183b1 438573f)   # clean, no conflict
git diff -M --stat "$T" 002c96b                       # the finalize's changes only
git diff --stat 002c96b 05e0ddd                       # only 3-finalize.md (+4 lines)
```

The middle diff holds exactly what [3-finalize.md](3-finalize.md) lists and nothing else: the five renames, the reference fixes in `core/zaru/tests/shake_vectors.rs`, `core/zaru/tests/VECTORS.md` and `core/README.md`, the comment changes in `core/zaru/Cargo.toml`, `src/aead.rs`, `src/kdf.rs` and `src/pad.rs` (comments only, no code line changed), `docs/owner-queue.md`, `docs/adr/0079-crypto-library-selection.md`, the D-049 row in `docs/decisions.md`, and `3-finalize.md`. `002c96b`'s message lists the squashed commits. So the tree of `05e0ddd` is the #9 tree merged with `438573f`, plus the finalize, plus the report. PASS.

**Renames.** The four `.rsp` files show `similarity index 100%`; `vectors/README.md` → `tests/VECTORS.md` has its paths updated to `vectors/…` and one added line on the lower-cased names; the SHA-256 values are unchanged. The old names remain only in `docs/reviews/` (history), `tools/test_pre_commit.py` (examples the rule must refuse) and the one `VECTORS.md` line that names NIST's originals, as the report says. The CAVP tests pass on the new names. PASS.

**Owner answers (card HAG-81).** Compared by script against `q`, `options`, `a`, `askedAt` and `answeredAt` in the hive card, not retyped:
- "Approve all three" (asked 2026-12-10T02:28:15.229Z, answered 05:26:57.765Z): question quoted word for word in owner-queue E1.4-1, E1.4-2 and E1.4-3, answer quoted word for word; ADR-0079 "E1.4 follow-up" quotes item 3 and the answer. PASS.
- "Approve both" (asked 02:55:22.886Z, answered 05:23:08.909Z): question and answer word for word in owner-queue E1.4-5 and ADR-0079. PASS.
- "Add the key fingerprint" (asked 02:55:22.886Z, answered 05:23:39.202Z): question and answer word for word in owner-queue E1.4-4. PASS.

**D-049.** Quotes the answer "Add the key fingerprint" and the option detail "32 bytes per record; specified in E0.9, built in E1.6", both exactly as on the card, with the timestamps; the rest is marked as agent-written from the entry's recommended option. PASS (see N1 for the stale last sentence).

**ADR-0079.** Selection table: `aes`/`polyval` `zeroize` and direct `zeroize =1.9.2` (`alloc`); `argon2` `alloc` noted as doing nothing; graph: `libc 0.2.191` under both `cpufeatures 0.3.1` rows; "Buffer wiping" and "Argon2id" caveats updated with the interim bounds (64 MiB, 3 passes, 16-byte salt, 32-byte output; 2 GiB, 16 passes, 1 to 16 lanes), matching `kdf.rs`. The agent reading of "Approve both" as covering salt, output and lanes is marked as such. PASS.

**Open sub-question.** The E1.4-2 domain-separation sub-question is split out as open and named in `kdf.rs:34-38`; it blocks E0.9 and E1.8, not this merge. Agreed.

## CI on `05e0ddd`

All 8 check runs completed with `success`: `secret scan (gitleaks, local paths, emails)`, `review gate (light or protected)`, `allowed tree entries (M11)`, `policy (commits, SPDX, tool tests)`, `rust (core)`, `cargo audit (core)`, `sbom and reproducibility (core)`, `find workspaces`. The `main` copy of the secret check on the range: `pre-commit --range origin/main origin/e1.4-aead-kdf-pad-2`: 2 commits, clean.

## Next

Merge `origin/main` into `e1.4-aead-kdf-pad-2` (F1, with N1), fix the PR body (N2), wait for CI, then a short check 5 of the merge commit only, and merge #17 with the title "chore(merge): E1.4 AEAD, KDF and padding, check 5 PASS (#17)"; close #9 pointing to #17.

## Threat note (checker)

An outside crate cannot name an official algorithm id, implement any of the core traits, or build Argon2id parameters outside the approved interim bounds; each attempt fails to compile. The only path left is `unsafe` code in the caller's own process, which is outside any API boundary.
