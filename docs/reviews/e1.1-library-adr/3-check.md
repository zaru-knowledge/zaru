# Check 3: fix of ADR-0079 crypto library selection (E1.1)

- **Diff checked:** `422a70b..3191d31` on `agent/worker-zaru-e11-fix1` (ADR-0079, `docs/adr/README.md`, `docs/owner-queue.md`, `2-fix-report.md`).
- **Against:** `1-review.md` (B1-B2, S1-S7, section 6) and `1-redteam.md` (B1-B2, S1-S11, notes, rewritten questions), using the map in `2-fix-report.md`.
- **Checker:** independent check temp, 2026-12-09. Did not see the fixer's working notes.
- **Verdict: PASS.** No blocker, no should-fix. Three nits below; none changes what the owner is asked. The ADR stays **Proposed**: owner questions E1.1-1 to E1.1-10 are open, and both KEM pins wait on H4-2.

## 1. Findings against the fix

Every row of the fix report was checked against the ADR text at `3191d31`.

| Finding | Resolved? | Where in the ADR |
|---|---|---|
| Review B1 (KEM code before H4-2) | Yes. Status, Decision ("No KEM code (E1.2) is written before the consultant's H4-2 answer"), Consequences ("not even the ML-KEM half") and Q E1.1-1 all agree with HAG-18. | 3, 37, 282, 340 |
| Review B2 (libcrux proofs overstated) | Yes. README wording quoted, `verification_status.md` counts given, "more verified", partial proofs named in Q E1.1-3 and Open risks. | 84, 294, 346 |
| Review S1 / red team B1 (second Keccak, duplicates, RNG) | Yes. Transitive table, "Two Keccak implementations", 7 duplicates with Q E1.1-8, one wrapper-owned `getrandom`, benchmark 1 and the vector plan cover `keccak 0.1.6`. | 56-78, 149, 189, 268 |
| Review S2 (transitive list) | Yes. | 60-68 |
| Review S3 (release age even-handed) | Yes. | 82, 101, 287 |
| Review S4 (Rust 1.89 not forced) | Yes. Q E1.1-6 options A/B. | 207, 262, 310 |
| Review S5 (licence wording) | Yes. One list, `services/` named, Q E1.1-7. | 14, 74, 315 |
| Review S6 (README next number) | Yes, 0080. | README 9 |
| Review S7 / red team B2 (SIMD switch enforcement) | Yes. Three `build.rs`, `libcrux-sha3`, `LIBCRUX_ENABLE_SIMD128`, Cargo feature, tool paths; NEON CI gate in the rules; Q E1.1-3 A includes the gate. | 92, 253, 294 |
| Red team S1 (feature lines) | Yes, every row `default-features = false`; McEliece size assert. | 41-52, 127 |
| Red team S2 (same-day release, org move) | Yes, plus Q E1.1-9. | 96, 326 |
| Red team S3 (advisories) | Yes, table includes RUSTSEC-2026-0212, -0385, -0003. | 223-238 |
| Red team S4 (typo-squats) | Yes, allow and ban lists. | 252 |
| Red team S5 (build-time code) | Yes. | 240-246, 251 |
| Red team S6 (shared secret) | Yes. | 93, 254 |
| Red team S7 (Unicode-3.0) | Yes. | 74, 315 |
| Red team S8 (Android ABIs) | Yes, plus Q E1.1-10. | 13, 331 |
| Red team S9 (Rust version vs E0.2) | Yes, CI 1.95.0. | 262, 310 |
| Red team S10 ("wipes the buffer") | Yes, "restores the ciphertext". | 199, 205 |
| Red team S11 (Argon2d access) | Yes, passed to E0.9. | 218 |
| Red team notes (fips205 owner, `rand 0.8`, `RUSTFLAGS`, wasm32) | Yes. The UNVERIFIED trusted-publishing note was rightly left out. | 138, 128, 246, 255, 78 |
| Rewritten owner questions | Yes. One list E1.1-1..10, plain, each with options and a recommendation; `docs/owner-queue.md` entries (from line 420) match the ADR; the only other owner-queue change is the intro sentence naming E1.1-1..10 as open. | 278-336 |

## 2. First-hand spot checks

A scratch Cargo project outside the repo, with exactly the feature lines of the selection table plus `getrandom =0.4.4`; `cargo 1.95.0`, nothing built.

1. **Dependency graph.** `Cargo.lock` 114 entries. Normal graph on `aarch64-apple-ios`: 52 crates = 51 + the wrapper's `getrandom`, as line 58 says; 5 of them are `zeroize_derive`, `syn`, `quote`, `proc-macro2`, `unicode-ident`. Duplicates on aarch64: exactly the 7 listed (`block-buffer`, `cpufeatures`, `crypto-common`, `digest`, `keccak`, `rand`, `rand_core`); on armv7 the same minus `cpufeatures`, with 50 crates (49 + `getrandom`). `getrandom 0.4.4` is reached only from our own crate and needs only `libc` and `cfg-if`. **Holds.**
2. **libcrux proof status.** `libcrux-ml-kem/proofs/verification_status.md` on `celabshq/libcrux` main, last commit 2026-03-10T03:52:30Z, says "treat the table below as a rough guide"; generic `ind_cpa` 0/21 and 0/21, `sampling` 0/5 and 0/5, `matrix` 0/5 correct, `serialize` 2/20 correct, `ntt` 4/8, `invert_ntt` 4/6; NEON arithmetic 0/13, NTT 0/7, compress 0/7, serialize 0/12. **Holds** word for word with line 84 and line 92.
3. **Licences and build scripts.** `cargo metadata` for aarch64-apple-ios: Apache-2.0 only for the six `libcrux-*` crates; MIT only for `classic-mceliece-rust` and `generic-array`; `(MIT OR Apache-2.0) AND Unicode-3.0` for `unicode-ident 1.0.27`; the rest MIT OR Apache-2.0. `build.rs` files: the 8 named plus `getrandom 0.4.4` (9). `LIBCRUX_DISABLE_SIMD128` and `LIBCRUX_ENABLE_SIMD128` are read in `libcrux-ml-kem`, `libcrux-sha3` and `libcrux-intrinsics` `build.rs`; `simd128` is a Cargo feature of `libcrux-ml-kem`; `keccak-0.1.6/src/lib.rs:66-70` gates `armv8` on feature `asm`; `MlKemSharedSecret = [u8; SHARED_SECRET_SIZE]` at `ind_cca.rs:30`. **Holds.**

## 3. Blockers

None.

## 4. Should-fix

None.

## 5. Nits (optional, no re-check needed)

- **N1.** `version_check 0.9.5` (build dependency of `generic-array`, runs inside its `build.rs`) is build-time code not named in "Build-time code" (line 243). Its licence is written in the legacy form `MIT/Apache-2.0`, which `cargo deny` reads as MIT OR Apache-2.0. Worth a mention when E0.2's `deny.toml` is updated.
- **N2.** Q E1.1-7 calls `unicode-ident` "a build-time text-table library"; it holds Unicode identifier tables. Plain enough for the owner; "a build-time Unicode table library" would be more exact.
- **N3.** `2-fix-report.md` says "51 crates in the normal graph"; with the wrapper's `getrandom` it is 52. The ADR wording ("51 ... plus `getrandom`") is correct, so only the report is loose.

## 6. Threat note

The fix closes the two ways the first version could mislead the owner: a KEM library built before the consultant clears D-007, and a "verified" claim wider than the proofs. The remaining risks (no audits, NEON and partly proven portable code, three Keccak copies, same-day releases, 32-bit ARM CT) are stated in the ADR and put to the owner as questions. Nothing is decided by this merge.
