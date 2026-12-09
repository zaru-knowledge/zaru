# Red-team check 1: ADR-0079 crypto library selection (E1.1)

- **Branch:** `e1.1-library-adr`, commit `f49fd7f` on `ee50556`.
- **File checked:** `docs/adr/0079-crypto-library-selection.md` (status Proposed).
- **Brief:** supply-chain and side-channel risk the ADR understates. I decide nothing; owner words come only from `tasks.json`.
- **Date:** 2026-12-09.
- **Verdict: FAIL.** There are two blockers. Both are factual gaps that change what the owner would be agreeing to in questions 1 and 3.

## Method

Everything below was read first-hand on 2026-12-09, in a scratch folder outside the repo.

- **Dependency graph.** I wrote a scratch Cargo project that pins the exact crates and features the ADR proposes, including `classic-mceliece-rust =3.1.0` with feature `mceliece6688128`. All of them resolve together; the lock file has 117 packages. I ran `cargo tree` (host, plus `--target` for `aarch64-apple-ios`, `aarch64-linux-android` and `wasm32-unknown-unknown`), `cargo tree -d` (duplicates), `cargo tree -e features` and `cargo metadata` (licences). Nothing was built.
- **Published sources.** I read the downloaded crate files: `build.rs`, `Cargo.toml` features, `unsafe` and `asm!` use, and the zeroise and RNG code. RNG means random number generator.
- **crates.io data.** I pulled crates.io API data for 24 crates: owners, publisher of recent versions, yanked versions and dates. For every locked version, I read the `yanked` flag from `index.crates.io`.
- **Advisories.** I ran a shallow clone of the RustSec advisory database (last commit 2026-12-09 09:57 +0100) and checked it against all 117 locked versions.
- **Typo-squats.** I looked up 23 crate names that look like the pins on crates.io.
- **No outside request** carried the project name, its domain or the owner's details.

**Confirmed as the ADR states:**
- No crate named p256, p384, k256, x25519, ed25519, curve25519, ecdsa, rsa, elliptic or pairing appears in the normal graph or in the lock file. The lock file covers all targets.
- No crate in the tree ships C, `.S` or `.asm` files.
- No locked version is yanked.
- Every RustSec advisory that matches a locked crate is patched at the locked version.
- `argon2` frees its memory matrix without wiping it (`argon2-0.6.0/src/block.rs:190-198`).
- `fips205` key types derive `ZeroizeOnDrop` (`src/types.rs:84-156`).
- `classic-mceliece-rust` `SecretKey` and `SharedSecret` are `ZeroizeOnDrop` (`src/lib.rs:231-313`).
- On aarch64, `libcrux-ml-kem/build.rs` turns on `simd128` unless `LIBCRUX_DISABLE_SIMD128` is set.

## Blockers

### B1. SLH-DSA does not use the pinned SHAKE stack, and the set brings duplicate crypto stacks the ADR does not mention

**Where:** ADR lines 44, 140-149, 183-186 and 192.

**What I found.**
- `fips205 0.5.0` depends on `sha3 0.10.9` → `keccak 0.1.6` (with `sha2 0.10.9`). It does not depend on the pinned `shake 0.1.0` / `keccak 0.2.2` (`cargo tree`).
- `classic-mceliece-rust 3.1.0` depends on `sha3 0.10` → `keccak 0.1.6` and `rand 0.8`.
- So the shipped binary carries **two Keccak implementations**. The one under the only signature scheme is not the one the ADR evaluates:
  - The SHAKE section describes `keccak 0.2.2`: the `--cfg keccak_backend="soft"` switch, run-time ARMv8 SHA-3 detection and the RUSTSEC-2026-0012 note. `keccak 0.1.6` has a different design: features `asm`, `simd` and `no_unroll`, with an ARMv8 asm backend in `src/armv8.rs` behind `asm`.
  - Benchmark 1 (line 192) plans to measure SLH-DSA signing "with the `keccak` software backend and with ARMv8 SHA-3 instructions". The cfg switch it relies on does not reach `fips205`.
  - The NIST CAVP SHAKE256 vectors that E1.4 adds (line 149) would test `shake`/`keccak 0.2.2`, not the Keccak inside SLH-DSA.
- `cargo tree -d` lists **8 duplicated crates**:

  | Crate | Versions |
  |---|---|
  | `keccak` | 0.1.6, 0.2.2 |
  | `digest` | 0.10.7, 0.11.3 |
  | `rand` | 0.8.8, 0.10.5 |
  | `rand_core` | 0.6.4, 0.10.1 |
  | `getrandom` | 0.2.17, 0.4.4 |
  | `cpufeatures` | 0.2.17, 0.3.1 |
  | `crypto-common` | 0.1.7, 0.2.2 |
  | `block-buffer` | 0.10.4, 0.12.2 |

  The CI config proposed on branch `e0.2-ci` (`core/deny.toml`) sets `[bans] multiple-versions = "deny"`. It also sets `[licenses] allow = ["Apache-2.0"]`, which the ADR plans to widen. So the ADR's rule "`cargo deny` runs in CI" (line 184) fails on the first dependency PR unless every duplicate gets a written exception.
- **Three RNG stacks reach the code:**
  - `fips205` `default-rng`: `rand_core 0.6` → `getrandom 0.2`;
  - `libcrux-ml-kem` `rand`: `rand 0.10`, with `SysRng` in `src/mlkem768.rs:779-789`;
  - `aes-gcm-siv` default `getrandom`: `crypto-common` → `getrandom 0.4`.

  The ADR says nothing about where randomness comes from.

**Why it blocks.** Option 1A is "accept the table as proposed". That table claims one SHAKE256 implementation with stated properties. In fact the signature scheme runs on a second, unevaluated one. The owner cannot weigh 1A against 1B without knowing this. The RustCrypto runner-up `slh-dsa` may share `keccak 0.2`; that is UNVERIFIED, because I did not resolve its tree.

**Smallest fix.**
- Add an `fips205` dependency row: `sha3 0.10.9` / `keccak 0.1.6` / `sha2 0.10.9`, with the advisory, CT and vector checks for `keccak 0.1.6` (no ARMv8 asm unless `asm` is enabled).
- Reword benchmark 1 and the E1.4 vector plan so they cover the Keccak that SLH-DSA actually uses.
- List the 8 duplicates, and say whether E0.2's `multiple-versions = "deny"` gets exceptions or the selection changes.
- Add one line on randomness: the wrappers take one OS RNG (`getrandom`) and pass it in. Library default RNG features stay off.

### B2. Owner question 3, option A ("force the verified portable path") gives an assurance the build cannot guarantee

**Where:** ADR lines 61, 194 and 216-220.

**What I found.**
- `LIBCRUX_DISABLE_SIMD128` is an **environment variable read at build time**. Three crates read it separately: `libcrux-ml-kem`, `libcrux-sha3` and `libcrux-intrinsics` (each `build.rs`).
- Mobile builds run under Xcode, Gradle and the Flutter plugin tooling. Each of those can drop the variable without any error, and the build then falls back to NEON.
- Each `build.rs` only adds `cfg feature="simd128"`; it never removes it. `simd128` is also a real Cargo feature of `libcrux-ml-kem` (`simd128 = ["libcrux-sha3/simd128", "libcrux-intrinsics/simd128"]`). If any crate in the graph turns that feature on (a future libcrux crate, say), the variable cannot turn it off.
- `LIBCRUX_ENABLE_SIMD128` forces SIMD back on.
- The variable also switches `libcrux-sha3` (Keccak inside ML-KEM) to its NEON path. The ADR's caveat cites only the ML-KEM arithmetic, NTT and serialize proof counts.
- Separately, `libcrux-secrets 0.0.9` has hand-written aarch64 `asm!` for constant-time select and swap (`src/int.rs:264-400`). It is gated `cfg(all(not(hax), target_arch = "aarch64"))`, so it sits outside the hax proofs. It is used on every aarch64 build, whatever the variable says.
  - That exact code had **RUSTSEC-2026-0212** (2026-05-26): a `cmp` on unspecified high bits could make CT select/swap return wrong results on aarch64. It is patched ≥0.0.6; 0.0.9 is locked.
  - A grep finds no call to `libcrux_secrets` `Select`/`Swap` from `libcrux-ml-kem 0.0.13/src` or `libcrux-sha3 0.0.13/src`, so its reach into ML-KEM looks nil. That is UNVERIFIED by a build.

**Why it blocks.** Option A as written lets the owner believe one setting makes ML-KEM on phones run only verified code. Nothing in the ADR checks that the setting actually took effect.

**Smallest fix.**
- In question 3A, add a gate: CI builds the production aarch64 targets through the same tool path as the app, and fails if any `libcrux-*` rustc call carries `feature="simd128"` (visible in `cargo build -vv`). Our build files set the variable themselves rather than relying on the shell.
- State that the variable also covers `libcrux-sha3`.
- Name RUSTSEC-2026-0212 in line 63.

## Should-fix

| # | Where (ADR line) | Finding | Smallest fix |
|---|---|---|---|
| S1 | 34, 40-46, 183 | Feature sets are pinned for `aes-gcm-siv` and `argon2` only. The defaults elsewhere pull in more than the MVP needs. **`libcrux-ml-kem`** default: ML-KEM-512 and -768, `rand`, `std` (the `kyber`, `incremental` and `pqcp` features exist; `incremental` had the §7.3 bug the ADR cites). **`fips205`** default: all 12 parameter sets, the SHA2 ones included, plus `default-rng`. **`shake`**: `zeroize` is off by default. **`classic-mceliece-rust`**: if no parameter feature is set, `build.rs` quietly builds **mceliece348864** (category 1) instead of failing. | Give each row its exact feature line, with `default-features = false`: `libcrux-ml-kem` = `mlkem1024` only, `fips205` = `slh-dsa-shake-256s` only, `shake` + `zeroize`. For McEliece, add "wrapper asserts the 6688128 key and ciphertext sizes at build time". |
| S2 | 52 | `libcrux-ml-kem 0.0.13`, `libcrux-sha3 0.0.13`, `-intrinsics 0.0.11`, `-secrets 0.0.9`, `-traits 0.0.11` and `-platform 0.0.5` were all published **2026-12-09, the day of this ADR**, with `-pre.1` builds the same day. The previous versions came out on 2026-11-19. One account (`jschneider-bensch`) published every recent libcrux version. The project moved from Cryspen to `celabshq`; crates.io owners are now `franziskuskiefer` plus team `github:celabshq:crates`. That is a maintainer and organisation change, and the ADR mentions it only as "formerly Cryspen". | Record the same-day release and the org move as risks. Add a rule such as "no pin younger than N days unless it is a security fix". The value of N is the owner's call. |
| S3 | 63, 159 | Advisories in the tree that the ADR does not list (all patched at the locked versions): **RUSTSEC-2026-0212** (`libcrux-secrets`, aarch64 CT select); **RUSTSEC-2026-0385** (`ctutils` < 0.4.4, non-CT mask generation; `ctutils::CtEq` is the AES-GCM-SIV tag compare the ADR cites); **RUSTSEC-2026-0003** (`cmov` ≤ 0.4.3, non-CT on 32-bit ARM). Two of the three are ARM constant-time bugs in 2026 in the helper layer mobile relies on. | List them. They strengthen the case for the aarch64 CT harness on line 186; extend that harness to cover `ctutils`/`cmov` through our AEAD wrapper. |
| S4 | 183-186, 235 | Typo-squat exposure. Exact `=` pins and the lock checksum stop a changed version, not a wrong name. Unregistered look-alikes anyone could claim today: `fips-205`, `fips205-rs`, `libcrux-mlkem`, `classic-mceliece`, `mceliece`, `shake256`, `shake-256`, `argon2id`, `argon-2`, `aesgcmsiv`, `keccak-rs`. **`mlkem`** already exists under an unrelated owner (`quantumsafetech`, 0.0.1, 2023), one character from the runner-up `ml-kem`. E0.2's `[sources]` limits the registry, not the names. | Add a rule: `cargo deny` `[bans] allow = [...]` lists every crate name in the reviewed lock, and `deny = [p256, p384, k256, x25519-dalek, ed25519-dalek, curve25519-dalek, ecdsa, rsa, ring, aws-lc-rs, openssl, ...]` backs up line 235. |
| S5 | 22, 183 | Build-time code is not mentioned. Owner answer E0.6-27 put dependencies and CI in scope. **9 `build.rs`** run on CI and developer machines: `libcrux-ml-kem`, `-sha3`, `-intrinsics`, `classic-mceliece-rust`, `getrandom 0.4`, `libc`, `generic-array`, `proc-macro2`, `quote`. **One proc-macro**: `zeroize_derive` (with `syn`, `quote`, `proc-macro2`). The lock file also carries `cfg(hax)` and `cfg(valgrind_ct_test)` deps: `crabgrind` → `cc` + `bindgen` + `clang-sys` (a C/clang build if that cfg is ever set), `hax-lib`, `uuid`, `serde_json`, and **`proc-macro-error2`, RUSTSEC-2026-0173 unmaintained**. `cargo deny` scans these by default and will report the unmaintained one. | List the build scripts and the proc-macro as build-time code. Set `[graph] targets` in `deny.toml` to the real targets, or record a reviewed exception for RUSTSEC-2026-0173. |
| S6 | 57 | "0.0.13 adds zeroisation" covers private keys, key pairs and encapsulation state (`Drop` in `types.rs:144`, `ind_cca.rs:516`, `mlkem.rs:192,297`). The **shared secret is a plain `[u8; 32]`** (`pub type MlKemSharedSecret`, `src/ind_cca.rs:30`), returned by value and never wiped. | State it. `zaru::kem` wraps every shared secret in `Zeroizing` at the call site, and a test proves it. |
| S7 | 184 | The licence allow-list misses **Unicode-3.0**: `unicode-ident 1.0.27` is `(MIT OR Apache-2.0) AND Unicode-3.0` (build-time, via `syn`). Also `r-efi` (UEFI only) is `MIT OR Apache-2.0 OR LGPL-2.1-or-later`, which the OR satisfies. | Add Unicode-3.0 to the list put to the owner in question 1, or name the exception. |
| S8 | 13 | Targets list only aarch64 iOS and Android plus wasm32. A standard Flutter Android build also produces `armeabi-v7a` and `x86_64` libraries (and x86_64 emulators). On 32-bit ARM, `cmov` and `ctutils` use the soft fallback that had RUSTSEC-2026-0003, and nothing in the ADR covers CT there. The docs do not say which Android ABIs ship. | Ask the owner (Q-B below). Until then, say the CT evidence covers aarch64 only. |
| S9 | 227 | Question 6 asks for "at least 1.89". The open E0.2 question (HAG card "approve the CI tools") proposes Rust `1.95.0`. | Align: "MSRV floor 1.89 (`aes 0.9.4`); the CI toolchain is whatever E0.2-1 settles". |
| S10 | 159 | "wipes the buffer on tag failure" is inaccurate. On a tag mismatch, `aes-gcm-siv` re-applies the keystream, putting the ciphertext back (`src/lib.rs:320-327`). Plaintext is not exposed; it is not zeroed either. | Reword: "restores the ciphertext on tag failure". |
| S11 | 169-178 | Argon2id's second half uses memory access that depends on the data (the Argon2d part, by design in RFC 9106). That allows cache-timing leakage to code running on the same device. It is inherent to the primitive, not to the crate. | One line under Caveats, passed to E0.9 with the parameter question. |

## Smaller notes (no fix needed for this ADR)

- **`fips205`:** one crates.io owner and one publisher (`integritychain`). There was a 22-month gap between 0.4.1 (2024-12-23) and 0.5.0 (2026-10-23). The ADR already says "one maintainer"; the risk is account takeover, which the exact pin plus the reviewed-bump rule covers.
- **`classic-mceliece-rust`:** two owners, last release 2025-02-21, pulls `rand 0.8` (RUSTSEC-2026-0097 unsound, patched at 0.8.8). This fits the ADR's "stale".
- **Recent RustCrypto versions** show no `published_by` on crates.io, which is consistent with trusted publishing from GitHub Actions. The trust root for those crates is then the GitHub repos and workflows, not personal accounts. The ADR could say this when it describes the controls (UNVERIFIED: the API field alone does not prove trusted publishing).
- **Build cfg flags:** `RUSTFLAGS` cfg flags change security behaviour. `--cfg eurydice` removes the `MlKemPrivateKey` zeroise `Drop` (`types.rs:142`), and `--cfg keccak_backend` selects the Keccak backend. Our build should pin `RUSTFLAGS` and refuse unknown cfgs.
- **wasm32:** both `getrandom 0.2` and `0.4` need their own JavaScript backend switch on `wasm32-unknown-unknown`. A missing switch fails at compile time rather than silently, so this matters only for M4 setup.

## Owner questions, rewritten plainly

The ADR's six questions stand. These rewrites carry the facts above. Q1 and Q3 change.

1. **Accept these libraries?** They come with more than the table shows:
   - the SLH-DSA library brings its own, older SHA-3 code, separate from the SHAKE library in the table;
   - the set brings 8 libraries in two versions each;
   - it needs one more permissive licence (Unicode-3.0).

   A: accept, with those additions written in. B: accept the RustCrypto alternatives, which may avoid the second SHA-3 copy (not checked). C: ask for changes.
2. **No library here has had an outside security audit.** Unchanged.
3. **Phones run unproven fast code for ML-KEM unless the build switches it off.** The switch is a build setting that the app's build tools can drop without warning. A: switch it off **and** have CI fail the build if the fast code slipped back in. B: accept the fast code.
4. **Classic McEliece.** Unchanged. Add: whichever library is chosen, the build must fail if the parameter set is not 6688128; today one missing line quietly builds a weaker set.
5. **argon2 memory is not wiped.** Unchanged.
6. **Rust version.** At least 1.89; the exact CI version is settled by the open E0.2 question.

New questions this check raises:

- **Q-A (stop condition 1):** may a library go into the build on the day it is released, or must new versions wait a set number of days unless they fix a security bug? The libcrux versions proposed came out today.
- **Q-B (stop condition 1):** which Android chip types ship? Flutter builds 64-bit ARM, 32-bit ARM and x86_64 by default. The constant-time evidence here covers 64-bit ARM only.
