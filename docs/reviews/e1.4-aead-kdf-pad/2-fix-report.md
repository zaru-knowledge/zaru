# E1.4 fix 1: report against the second review and red-team check 1

- **Pull request:** #9, branch `e1.4-aead-kdf-pad`. Before: `e231278`. Fix commit: `1ae1a31`.
- **Merged in first:** the second review (`e1.4-review-2`, `d77214e`), red-team check 1 (`e1.4-redteam-1-main`, `2f659c0`) and `origin/main` (`f35b254`, which brings secure CI and the secret scan).
- **Findings answered:** [1-review.md](1-review.md) S1 to S4, N1 to N7; [1-redteam.md](1-redteam.md) S1 to S5, N1 to N9.
- Line numbers below refer to files at `1ae1a31`. Paths under `core/zaru/` are written from that folder.

## Checks run (cargo 1.95.0, macOS aarch64)

- `cargo fmt --all --check`: clean.
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`: clean.
- `cargo test --locked --workspace --all-features` (the CI command, debug build): 34 pass, 1 ignored. That is 24 unit, 2 AEAD vector, 4 SHAKE256 vector, 1 record round trip, 1 doctest and 2 `compile_fail` doctests; the ignored one is the throughput measurement.
- The two `compile_fail` doctests were checked to fail for the intended reason only: with the marker removed they fail with E0624 ("associated function `new` is private") and E0277 ("`Fake: alg::sealed::Sealed` is not satisfied"), and nothing else.
- The local pre-commit hook (gitleaks with the repo config, local paths, emails) passed on the fix commit.

## Red-team check 1

| Finding | Status | Where |
|---|---|---|
| **S1.** Any crate can claim an official algorithm id | Fixed. `Algorithm` has a private supertrait `sealed::Sealed`, so no other crate can implement it or `Aead`, `Kdf`, `PassphraseHash` or `Padding`. `AlgorithmId::new` is `pub(crate)`. The red team's attack is now two permanent `compile_fail` doctests (building the id; implementing `Algorithm` with a copied id). Narrowing the API was named in the integrator's brief | `src/alg.rs:11-45` (doc and doctests), `:72` (`new`), `:87-95` (seal); `impl sealed::Sealed` next to each `impl Algorithm` |
| **S2.** `Argon2idParams` has no floor and no ceiling | Fixed with interim bounds, as the brief set them: private fields, `Argon2idParams::new` returns `Result` and refuses memory outside 64 MiB to 2 GiB, passes outside 3 to 16, lanes outside 1 to 16; `hash` refuses salts under 16 bytes and outputs under 32 bytes and wipes `out`. The floor is RFC 9106 §4's second recommended option; every bound is marked in the code as an agent default, not an owner number, until E0.9 sets the D-045 numbers. Owner queue E1.4-5 asks the owner to confirm or replace them | `src/kdf.rs:39-49` (module doc), `:138-163` (constants), `:165-215` (type and constructor), `:262` (salt and output check); tests `:378`, `:405` |
| **S3.** AES-256-GCM-SIV does not commit to its key | Documented, design unchanged. New owner-queue entry E1.4-4 for E0.9 and E1.6, in plain words, with options and a recommendation | `src/aead.rs:34-41`; `docs/owner-queue.md:250` |
| **S4.** `Key256::take_from` doc claims more than it delivers | Fixed in the docs: moves and stack temporaries are not wiped, the same for the SHAKE256 state moved into its reader; pass keys by reference. No code change (the heap-box option changes the type and is not needed to meet the finding) | `src/aead.rs:47-54`, `:100-102`, `:110-111` |
| **S5.** E1.4-2 should cover domain separation | Added to E1.4-2 as a sub-question: label registry, a fixed KDF prefix, binding the target algorithm id. The raw-SHAKE256 rule is also in the module doc | `docs/owner-queue.md:230-235`; `src/kdf.rs:25-38` |
| N1. `Error::Aead` text says "decryption" | Fixed: "AEAD operation failed"; the variant doc names sealing too | `src/error.rs:12-15`, `:31` |
| N2. Library allows ciphertexts 16 bytes above any valid seal | Fixed: `open` refuses `sealed` longer than `P_MAX + TAG_LEN` before allocating; `open_in_place` refuses a buffer longer than `P_MAX` and zeroes it. Not unit-tested: a test would need a 64 GiB buffer | `src/aead.rs:94` (`P_MAX`), `:221`, `:266` |
| N3. State RFC 8452 §9 per-key limits | Fixed with the review's S3 (below) | `src/aead.rs:22-31` |
| N4. `derive_key(label, &[])` gives a public constant | Fixed: `derive_key` refuses an empty input list with `Error::Length`; `derive` is unchanged, so the existing framing test still holds | `src/kdf.rs:98`; test `:474` |
| N5. No `hash_key -> Key256` | Added `PassphraseHash::hash_key`, writing straight into a `Key256`; tested against `hash` | `src/kdf.rs:234-240` |
| N6. Dead "wrong-size nonce" branch | Fixed with the review's N2 (below) | `tests/aead_vectors.rs:164-170` |
| N7. No pad, seal, open, unpad test per bucket | Added: smallest and largest record of every bucket; checks the sealed size is the bucket plus 16 | `tests/record_round_trip.rs:29` |
| N8. ADR-0079 benchmark item 6 | Added as an ignored test that prints throughput at the four bucket sizes; the module doc gives the commands for the hardware and forced-software paths. One local run (release, Apple silicon, hardware path): about 2.2 to 3.1 GiB/s seal and 1.2 to 1.5 GiB/s open. Device numbers stay with the device benchmark work | `tests/record_round_trip.rs:1-17`, `:56` |
| N9. Regression app not mentioned | Stated in the PR body: no SDK API changed, the core reaches Dart at E1.7a | PR body |

## Second review

| Finding | Status | Where |
|---|---|---|
| **S1.** `libc 0.2.191` is shipped on aarch64 Android and Linux and no record names it | Listed for owner approval with the ADR-0079 follow-up that E1.4-3 already proposes, and named in the PR body | `docs/owner-queue.md:247` |
| **S2.** `Argon2id` accepts parameters below any floor | Fixed with the red team's S2 (above); tracked in owner queue E1.4-5, which names E0.9 and E1.7a | see red team S2 |
| **S3.** Nonce section misses RFC 8452 §9 | Fixed: the RFC's "RECOMMENDED … randomly generated" and fixed-nonce advice are quoted, the three random-nonce bounds are listed, and E1.6 is named as owner of random nonces and any per-key limit | `src/aead.rs:12-31` |
| **S4.** No stated separation between the KDF and raw `shake256` | Fixed with the red team's S5 (above) | `src/kdf.rs:25-38`; `docs/owner-queue.md:230` |
| N1. `pad.rs` claims the zero-tail check reads every byte | Reworded: no constant-time claim, and why none is needed (unpadding runs after authentication) | `src/pad.rs:26-32` |
| N2. Dead branch at `tests/aead_vectors.rs:174-175` | Fixed: every Wycheproof case must have a 96-bit nonce, or the test panics with the case id | `tests/aead_vectors.rs:164-170` |
| N3. The `argon2` `alloc` feature does nothing | Kept, as ADR-0079 pins it; noted in the E1.4-3 follow-up | `docs/owner-queue.md:248` |
| N4. `Key256` copies leave stack temporaries | Fixed with the red team's S4 (above) | `src/aead.rs:47-54` |
| N5. Id name uses K and M, doc uses KiB and MiB | Renamed to `size-buckets-4KiB-64KiB-1MiB-16MiB`, to match the doc and E1.4-1's recommendation. If the owner picks powers of ten, the name changes with the sizes. No wire code exists yet | `src/pad.rs:66` |
| N6. Salt length beyond the library minimum | Now enforced (16 bytes) as part of the interim floor, because the brief set the floor at RFC 9106 §4's second option, which includes a 128-bit salt; E0.9 still decides (E1.4-5) | `src/kdf.rs:158-160`, `:262` |
| N7. Stale integrator note; branch behind `main` | `origin/main` merged. The PR body's hook note is replaced | PR body |

## Not changed, on purpose

- The AEAD primitive and the KDF frame: D-009 and owner queue E1.4-2 own them.
- ADR-0079's table: E1.4-3 asks for the follow-up; the ADR changes once the owner answers.
- The secret-scan allow-list for `core/zaru/tests/vectors/`: a separate pull request.
