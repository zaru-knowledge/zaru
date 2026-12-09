# Fix report 2: ADR-0079 crypto library selection (E1.1)

- **Branch:** `agent/worker-zaru-e11-fix1`, from `e1.1-library-adr` (f49fd7f), with review 1 (8a27885) and red-team check 1 (5b4ae7f) merged in.
- **Date:** 2026-12-09.
- **Scope:** docs only: `docs/adr/0079-crypto-library-selection.md`, `docs/adr/README.md`, `docs/owner-queue.md`. No Cargo.toml or code. Nothing is decided; every owner question stays open.
- **Line numbers** below are in the revised ADR unless another file is named.

## New first-hand evidence for this fix

A scratch Cargo project outside the repo pinned exactly the crates and feature lines now in the selection table (`default-features = false` throughout, `classic-mceliece-rust` with `mceliece6688128` and `zeroize`). It was resolved with `cargo tree` and `cargo metadata` for `aarch64-apple-ios`, `aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android`, `wasm32-unknown-unknown` and `x86_64-unknown-linux-gnu`. Nothing was built. Results:
- 51 crates in the normal graph on aarch64 and x86_64 (49 on armv7 and wasm32), 5 of them build-time only (`zeroize_derive` and its macro crates); `Cargo.lock` 114 entries. *Correction (2026-12-09, check 3 N3 and `4-version-audit.md`): with the wrapper's `getrandom` the normal graph is 52; with the build dependency `version_check 0.9.5` the shipped graph is 53 (51 on armv7 and wasm32), 6 of them build-time only.*
- 7 duplicate pairs. Red team counted 8 with default features; `getrandom` 0.2/0.4 disappears once library RNG features are off. No `getrandom` in any target graph with these features.
- Licences: MIT OR Apache-2.0, Apache-2.0 (libcrux), MIT (`classic-mceliece-rust`, `generic-array`), `(MIT OR Apache-2.0) AND Unicode-3.0` (`unicode-ident`).
- 8 `build.rs` files with these features (red team found 9; the ninth was `getrandom 0.4`, which comes back when the wrapper adds it).
- `keccak 0.1.6` ARMv8 path is behind feature `asm` (`src/lib.rs:66-70`).
- The three libcrux `build.rs` files (`-ml-kem`, `-sha3`, `-intrinsics`) all read `LIBCRUX_DISABLE_SIMD128` and `LIBCRUX_ENABLE_SIMD128`.
- Runner-up `slh-dsa 0.2.0` (`default-features = false`) resolves to `shake 0.1.0` / `keccak 0.2.2`, plus `pkcs8`, `der`, `spki`, `const-oid`, `hmac`, `sha2 0.11`, `signature`, `zerocopy`. That settles the red team's UNVERIFIED note.
- `getrandom 0.4.4`: MIT OR Apache-2.0, MSRV 1.85.
- Owner card HAG-73 (E0.2-1), read in `tasks.json`: answer "Approve, and also run cargo-audit", which approves Rust 1.95.0 and the `deny.toml` on `e0.2-ci`; its option text says the licence allow-list is "settled with E1.1".

## Review 1 (`1-review.md`)

| Finding | Fix | Where |
|---|---|---|
| B1 ML-KEM code may start before H4-2 | Status: both KEM pins wait on H4-2. Decision: "No KEM code (E1.2) is written before the consultant's H4-2 answer". Consequences: E1.2 waits on H4-2 and E1.1-1, -3, -4, -7, -8, -9, "not even the ML-KEM half". Q E1.1-1 says both pins still wait. HAG-18 option text quoted. | 3, 5, 37, 340, 282 |
| B2 libcrux verification overstated | Exact claim: README wording quoted; `verification_status.md` counts (`ind_cpa` 0/21, sampling 0/5, matrix 0/5 correct, serialize 2/20, ntt 4/8, invert_ntt 4/6); file is on main, last changed 2026-03-10, "a rough guide", not tied to 0.0.13 (match UNVERIFIED); `libcrux-sha3` pre-verification. "Verified" became "more verified". Q E1.1-3 says the portable path is partly unproven. | 84, 92, 294 |
| S1 fips205's own Keccak | "Two Keccak implementations" paragraph; SLH-DSA caveat; SHAKE256 scope line; CAVP vectors run through both copies; benchmark 1 reworded. | 70, 149, 180, 189, 268 |
| S2 transitive dependencies | Full table of required transitive crates per pick, with versions. | 56-68 |
| S3 release age weighed unevenly | Pick's same-day release and breaking changes stated; runner-up line says the same argument applies; Q E1.1-1 recommendation says the pick was also released today. | 82, 101, 282 |
| S4 Rust 1.89 not forced | AES caveat: `aes ^0.9`, 0.9.2 = 1.85, no security fix in 0.9.3/0.9.4. Q E1.1-6 rewritten with options A (0.9.4, floor 1.89) and B (0.9.2, floor 1.88). | 207, 310 |
| S5 licence wording, list mismatch | Context covers core and `services/` (AGPL-3.0-only); one list, put to the owner as Q E1.1-7 (Apache-2.0, MIT, Unicode-3.0 minimum, or the wider list). | 14, 74, 315 |
| S6 README next number | `docs/adr/README.md:9` now 0080. | README 9 |
| S7 SIMD variable enforcement | NEON gate rule: our build files set the variable; CI builds aarch64 through the app's tool path with `cargo build -vv` and fails on any `libcrux-*` rustc call with `feature="simd128"` or on `LIBCRUX_ENABLE_SIMD128`. | 253, 294 |
| Section 6 plain rewrites of Q1, Q3, Q6 | Used as the base of E1.1-1, E1.1-3, E1.1-6, with red-team facts added. | 282, 294, 310 |

## Red-team check 1 (`1-redteam.md`)

| Finding | Fix | Where |
|---|---|---|
| B1 second Keccak, duplicates, RNG stacks | Transitive table; Keccak paragraph; 7-pair duplicate list against E0.2 `multiple-versions = "deny"` (Q E1.1-8); "Randomness": one wrapper-owned `getrandom 0.4.4`, all library RNG features off, seeds passed in and wiped; benchmark 1 and vector plan cover `keccak 0.1.6`. | 52, 56-76, 149, 189, 268, 320 |
| B2 SIMD switch not enforced | Caveat: three `build.rs` read the variable, it also switches `libcrux-sha3`, `LIBCRUX_ENABLE_SIMD128`, the `simd128` Cargo feature, build tools can drop the variable; `libcrux-secrets` aarch64 `asm!` outside proofs with RUSTSEC-2026-0212. NEON CI gate rule. Q E1.1-3 option A includes the gate. Benchmark 3 notes `libcrux-sha3`. | 92, 94, 253, 270, 294 |
| S1 feature pins | Every row `default-features = false` with exact features; McEliece wrapper asserts 6688128 sizes at compile time; `shake` `zeroize` on. | 41-52, 127, 188 |
| S2 same-day release, org move | "Maintainer change" caveat; Q E1.1-9 (release-day wait). | 96, 326 |
| S3 unlisted advisories | Advisories table incl. RUSTSEC-2026-0212, -0385, -0003; CT harness covers `ctutils`/`cmov` through `zaru::aead`. | 223-238, 258 |
| S4 typo-squats | Crate-name allow-list and ban list rule. | 252 |
| S5 build-time code | "Build-time code": 8 `build.rs` (+`getrandom`), proc-macro, lock-only `cfg(hax)` deps, RUSTSEC-2026-0173, `[graph] targets`. | 240-246, 251 |
| S6 ML-KEM shared secret | Caveat and wiping rule: `Zeroizing` at the call site, with a test. | 93, 254 |
| S7 Unicode-3.0 | Licence paragraph; Q E1.1-7. | 74, 315 |
| S8 Android ABIs | Targets line: CT evidence covers aarch64 and x86_64 only; Q E1.1-10. | 13, 331 |
| S9 Rust version vs E0.2 | "Rust version": CI toolchain 1.95.0 (E0.2, HAG-73); MSRV is only the declared floor. Q E1.1-6. | 260, 310 |
| S10 "wipes the buffer" | Now "restores the ciphertext"; wrapper wipes buffers ("Buffer wiping", rule). | 199, 205, 254 |
| S11 Argon2id data-dependent access | Caveat, passed to E0.9. | 218 |
| Note: fips205 one owner, 22-month gap | Added to the fips205 header. | 138 |
| Note: `classic-mceliece-rust` `rand 0.8` | Added to its crate notes and advisories. | 128, 235 |
| Note: `RUSTFLAGS` cfgs | Build-time section and pinned-`RUSTFLAGS` rule. | 246, 255 |
| Note: wasm32 `getrandom` switch | In "Randomness". | 76 |
| Note: RustCrypto trusted publishing (UNVERIFIED) | Not added: the red team marked it UNVERIFIED and asked for no fix. | n/a |
| Rewritten Q1, Q3; new Q-A, Q-B | E1.1-1, E1.1-3, E1.1-9 (Q-A), E1.1-10 (Q-B). Q4 note (build must fail if not 6688128) in E1.1-4; Q6 note in E1.1-6. | 282-336 |

## Owner questions

One list, E1.1-1 to E1.1-10, in the ADR (lines 278-336) and in `docs/owner-queue.md` under Open (from line 420), each with options and a recommendation, in plain language, each under 700 characters (question, options and recommendation counted). E1.1-7 (licence list) and E1.1-8 (duplicate exceptions) are split out of question 1 because each changes an E0.2 policy the owner approved on HAG-73; E1.1-7 is the step that card says is "settled with E1.1". None is decided.

## Not changed

- Pinned versions and the picks themselves: unchanged; only feature lines, the wrapper RNG row and the facts around them were added.
- `getrandom 0.4.4` is new in the table as the wrapper's single randomness source. It is a new dependency, so it is covered by E1.1-1 rather than added silently.
