# ADR-0079: Cryptographic library selection and pinned versions

- **Status:** Proposed. Choosing libraries and adding dependencies are owner decisions (`CLAUDE.md`, Never assume), so this record becomes Accepted only when the owner answers questions E1.1-1 to E1.1-10 below ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)). Both KEM pins (ML-KEM and Classic McEliece) also wait on the post-quantum consultant (H4, owner answer to H4-2, card HAG-18).
- **Date:** 2026-12-09 (revised the same day after review 1 and red-team check 1, `docs/reviews/e1.1-library-adr/`).
- **Source:** task E1.1 (`docs/implementation-plan.md`). Scope set by owner answers: RSA and elliptic curves banned outright ([ADR-0046](0046-rsa-and-elliptic-curves-banned-outright.md), HAG-15); no elliptic-curve signatures anywhere and compatibility mode dropped for good ([ADR-0076](0076-no-elliptic-curve-signatures-anywhere.md), HAG-68, HAG-67); one signature scheme, SLH-DSA (HAG-67: "if SLH-DSA is quantum resistant, then let's go with SLH-DSA as one signature"); the D-007 KEM pair reviewed by the consultant before any KEM library is pinned (HAG-18, chosen "Ask the PQ consultant first", option text "Expert opinion before any code depends on it"; owner-queue H4-2: "before E1.1 pins libraries"); CI tools approved (HAG-73, card for E0.2-1, answer "Approve, and also run cargo-audit"; that card's option text says the licence allow-list is "settled with E1.1").

## Context

[ADR-0031](0031-crypto-baseline-and-agility.md) says the libraries, versions and constant-time evidence are pinned here, and `CLAUDE.md` forbids hand-rolling a primitive. The primitives are fixed by D-005, D-007, D-008, D-009 and `architecture.md` (Argon2id, RFC 9106, kit passphrase only). Following the owner answers above:

- **Signatures:** only SLH-DSA-SHAKE-256s ships. ML-DSA-87 stays a registered algorithm id that is not built, so this record names a candidate crate for it and selects nothing. The plan review (`docs/research/plan-simplification.md` §5) gates the one-scheme change on the strict-channel research (ADR-0074) and on the SLH-DSA signing rate for log heads. The `decisions.md` wording for D-008 is not changed here.
- **No ES256 or JWT libraries.** No library is chosen for RSA, elliptic-curve or pairing operations.
- **Targets:** a Rust core called from Flutter through FFI (a foreign function interface) on iOS and Android first; the web SDK comes later at M4 ([ADR-0078](0078-no-web-release-until-signed-bundles.md)) and needs `wasm32-unknown-unknown`. Which Android chip types (ABIs) ship is not settled: a default Flutter Android build makes 64-bit ARM (`arm64-v8a`), 32-bit ARM (`armeabi-v7a`) and `x86_64` libraries. **The constant-time evidence in this record covers 64-bit ARM (aarch64) and x86_64 only** (question E1.1-10).
- **Licences:** the core, circuits and SDKs are Apache-2.0; `services/` is AGPL-3.0-only (D-022, root `LICENSE`). Every crate in the proposed graph is permissive (table below), so the same allow-list works for both. Copyleft (GPL, LGPL) is not acceptable in the core. The allow-list itself is the owner's call (question E1.1-7).

**Method.** Agents read the evidence first-hand on 2026-12-09:
- crates.io release data (`/api/v1/crates/<name>/versions`), owners and publishers;
- the RustSec advisory database and each repo's GitHub security advisories;
- repo sources at HEAD (CI workflows, test vectors, `build.rs`, changelogs, `proofs/verification_status.md`) and the published crate files;
- the audit reports that exist;
- the resolved dependency graph: a scratch Cargo project (outside the repo) that pins exactly the crates and feature lines in the selection table, resolved with `cargo tree` and `cargo metadata` for `aarch64-apple-ios`, `aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android`, `wasm32-unknown-unknown` and `x86_64-unknown-linux-gnu`.

Three crates were also compiled `no_std` for `aarch64-apple-ios`, `aarch64-linux-android` and `wasm32-unknown-unknown` (`ml-kem`, `libcrux-ml-kem`, `fips203`); they compile, but nothing was run on those targets. Anything not read first-hand is marked **UNVERIFIED**. No benchmark was run (see "What E1.x must benchmark"). No request carried the project name, its domain or the owner's details.

**Terms.**
- **Constant time (CT):** run time and memory access do not depend on secrets.
- **dudect, ctgrind, cargo-checkct:** tools that test this, respectively statistically, with valgrind marking secrets as uninitialised, and by binary analysis (BINSEC).
- **KAT:** known-answer test.
- **ACVP:** NIST's test-vector format.
- **Wycheproof:** a public suite of edge-case vectors.
- **MSRV:** the minimum supported Rust version.
- **RNG:** random number generator.
- **NEON / SIMD:** the ARM vector instructions that libcrux's fast path uses.

## Decision

Proposed by an agent; nothing here is decided until the owner answers. The proposal is to pin these exact versions (`=x.y.z` in Cargo, with `Cargo.lock` committed) when E1.2 to E1.4 add the dependencies. **No KEM code (E1.2) is written before the consultant's H4-2 answer** (HAG-18).

### Selection table

Every row uses `default-features = false` and turns on only the features listed.

| Primitive | Proposed crate (pin) and exact features | Ships in MVP? | Licence | Runner-up |
|---|---|---|---|---|
| ML-KEM-1024 (FIPS 203) | `libcrux-ml-kem =0.0.13`, features `["mlkem1024"]` (no `rand`, `std`, `simd128`, `incremental`, `kyber`, `pqcp`) | Yes, as half of the D-007 hybrid; **pin waits on H4-2** | Apache-2.0 | `ml-kem =0.3.7` (RustCrypto) |
| Classic McEliece | Recommended set **mceliece6688128**. Crate: `classic-mceliece-rust =3.1.0`, features `["mceliece6688128", "zeroize"]`, or libmceliece (C) through our own FFI build. **No pick until H4-2** | Waits on H4-2 | MIT; libmceliece public domain / CC0 / 0BSD / MIT-0 / MIT | see below |
| SLH-DSA-SHAKE-256s (FIPS 205) | `fips205 =0.5.0`, features `["slh-dsa-shake-256s"]` (no `default-rng`, no other parameter set) | Yes, the only signature | MIT OR Apache-2.0 | `slh-dsa =0.2.0` (RustCrypto) |
| ML-DSA-87 (FIPS 204) | **None selected** (registered id, not built). Candidate: `ml-dsa 0.1.3` | No | Apache-2.0 OR MIT | `libcrux-ml-dsa 0.0.13` |
| SHAKE256 (FIPS 202) | `shake =0.1.0`, features `["zeroize"]` (no `alloc`), with `keccak =0.2.2` | Yes | MIT OR Apache-2.0 | `libcrux-sha3 0.0.13` |
| AES-256-GCM-SIV (RFC 8452) | `aes-gcm-siv =0.12.1`, features `["aes", "zeroize"]` (no `getrandom`, no `alloc`), with `aes =0.9.4`, `polyval =0.7.3` | Yes | MIT OR Apache-2.0 | none that covers every target |
| Argon2id (RFC 9106) | `argon2 =0.6.0`, features `["alloc", "zeroize"]` (pulls `blake2 0.11.0`) | Yes (kit passphrase) | MIT OR Apache-2.0 | `rust-argon2 3.0.0` |
| OS randomness (wrappers only) | `getrandom =0.4.4`, called only by our wrapper code (see "Randomness") | Yes | MIT OR Apache-2.0 | none |

**No proposed crate has ever had a third-party security audit of the version pinned.** This is the main open risk (question E1.1-2).

### Full dependency graph (what actually ships)

With the feature lines above, the normal graph on aarch64 iOS, aarch64 Android, x86_64 Android and x86_64 Linux is **51 crates** including the picks and `classic-mceliece-rust`; on `armv7-linux-androideabi` and `wasm32` it is 49 (no `cpufeatures`). Five of the 51 are build-time only (the `zeroize_derive` proc-macro with `syn`, `quote`, `proc-macro2`, `unicode-ident`), so **46 crates are compiled into the app** (44 on armv7 and wasm32), plus `getrandom` for the wrapper. `getrandom` is not reached by any library once their RNG features are off; it appears only because our wrapper adds it. `Cargo.lock` itself has 114 entries, because it also records dependencies behind `cfg(hax)` and other proof or test cfgs that no normal build compiles (see "Build-time code").

| Pick | Required transitive crates (version resolved 2026-12-09) |
|---|---|
| `libcrux-ml-kem 0.0.13` | `libcrux-sha3 0.0.13`, `libcrux-intrinsics 0.0.11`, `libcrux-secrets 0.0.9`, `libcrux-traits 0.0.11`, `libcrux-platform 0.0.5`, `libc 0.2.191`, `rand 0.10.5` and `rand_core 0.10.1` (through `libcrux-traits`, traits only, no OS RNG) |
| `fips205 0.5.0` | **`sha3 0.10.9` → `keccak 0.1.6`**, `sha2 0.10.9`, `digest 0.10.7`, `block-buffer 0.10.4`, `crypto-common 0.1.7`, `generic-array 0.14.7`, `typenum 1.20.1`, `cpufeatures 0.2.17`, `cfg-if 1.0.5`, `rand_core 0.6.4`, `zeroize 1.9.2` |
| `classic-mceliece-rust 3.1.0` (if chosen) | `sha3 0.10.9` → `keccak 0.1.6` (shared with `fips205`), `rand 0.8.8`, `rand_core 0.6.4`, `zeroize 1.9.2` |
| `shake 0.1.0` + `keccak 0.2.2` | `digest 0.11.3`, `block-buffer 0.12.2`, `crypto-common 0.2.2`, `hybrid-array 0.4.16`, `sponge-cursor 0.1.0`, `cpufeatures 0.3.1`, `ctutils 0.4.9`, `cmov 0.5.4`, `zeroize 1.9.2` |
| `aes-gcm-siv 0.12.1` | `aes 0.9.4`, `polyval 0.7.3`, `aead 0.6.1`, `cipher 0.5.2`, `ctr 0.10.1`, `inout 0.2.6`, `universal-hash 0.6.1`, `cpubits 0.1.1`, `ctutils 0.4.9`, `cmov 0.5.4`, `cpufeatures 0.3.1`, `crypto-common 0.2.2`, `block-buffer 0.12.2`, `zeroize 1.9.2` |
| `argon2 0.6.0` | `blake2 0.11.0`, `digest 0.11.3`, `base64ct 1.8.3`, `zeroize 1.9.2` |
| `getrandom 0.4.4` | `libc 0.2.191`, `cfg-if 1.0.5` |

**Two Keccak implementations.** `fips205` (and `classic-mceliece-rust`) use `sha3 0.10.9` → `keccak 0.1.6`, not the `shake 0.1.0` / `keccak 0.2.2` pinned for SHAKE256, and libcrux uses its own `libcrux-sha3`. So the binary carries three Keccak implementations, and **the one under the only signature scheme is `keccak 0.1.6`**. In `keccak 0.1.6` the ARMv8 SHA-3 path exists only with the off-by-default `asm` feature (`src/lib.rs:66-70`; that is the code RUSTSEC-2026-0012 was about), so SLH-DSA always runs on the software Keccak; the `--cfg keccak_backend` switch of `keccak 0.2.2` does not reach it. The runner-up `slh-dsa 0.2.0` resolves to `shake 0.1.0` / `keccak 0.2.2` (checked first-hand with `default-features = false`), so it would remove the second copy but brings `pkcs8`, `der`, `spki`, `const-oid`, `hmac`, `sha2 0.11`, `signature` and `zerocopy` (question E1.1-1).

**Duplicate crates.** The shipped graph has **7 crates in two versions each**: `keccak` 0.1.6/0.2.2, `digest` 0.10.7/0.11.3, `rand` 0.8.8/0.10.5, `rand_core` 0.6.4/0.10.1, `crypto-common` 0.1.7/0.2.2, `block-buffer` 0.10.4/0.12.2, and `cpufeatures` 0.2.17/0.3.1 (not on armv7 or wasm32). Red-team check 1 counted 8 with default features; the eighth, `getrandom` 0.2/0.4, goes away once library RNG features are off. The E0.2 policy (`core/deny.toml` on branch `e0.2-ci`, approved on HAG-73) sets `[bans] multiple-versions = "deny"`, so these 7 fail CI unless the owner allows named exceptions or the selection changes (question E1.1-8).

**Licences in the graph** (`cargo metadata`, shipped plus build-time crates, all six targets): MIT OR Apache-2.0 (most crates); Apache-2.0 only (the six `libcrux-*` crates); MIT only (`classic-mceliece-rust`, `generic-array`); `(MIT OR Apache-2.0) AND Unicode-3.0` (`unicode-ident 1.0.27`, build-time only, through `syn`). So the allow-list needs at least **Apache-2.0, MIT and Unicode-3.0** (question E1.1-7). `r-efi` (`MIT OR Apache-2.0 OR LGPL-2.1-or-later`, UEFI targets only) sits in the lock file but in no target graph above.

### Randomness

There is **one OS randomness source, owned by our wrappers**: `getrandom 0.4.4`. Every library RNG feature stays off (`fips205` `default-rng`, `libcrux-ml-kem` `rand`, `aes-gcm-siv` `getrandom`, `argon2` `getrandom`). The wrapper draws bytes from `getrandom` and passes them in, either as explicit seed bytes (libcrux `encapsulate(pk, randomness)` and `generate_key_pair(randomness)` take `[u8; N]`) or through a small adapter that implements the `rand_core 0.6` trait that `fips205` (and `classic-mceliece-rust`) expect. Seed arrays the wrapper creates are held in `Zeroizing` and wiped after use. On `wasm32-unknown-unknown`, `getrandom 0.4` needs its JavaScript backend switch; a missing switch fails at compile time, so this is M4 setup, not a silent risk.

### Per primitive

**ML-KEM-1024: `libcrux-ml-kem =0.0.13`** (celabshq, formerly Cryspen; published 2026-12-09, the day of this record, with a `-pre.1` the same day and breaking changes to the incremental API in its CHANGELOG; pre-1.0; MSRV 1.88; pure Rust, `no_std`).
- **Why:**
  - **What is formally verified, exactly.** The libcrux README claims hax/F* proofs for "the portable and AVX2 code for field arithmetic, NTT polynomial arithmetic, serialization, and the generic code for high-level algorithms". The crate's own `libcrux-ml-kem/proofs/verification_status.md` (on libcrux main, last changed 2026-03-10; the file calls itself "a rough guide") shows the generic code that every path runs is **not fully proven**: `ind_cpa` 0/21 panic-free and 0/21 correct; `sampling` 0/5 for both; `matrix` 0/5 correct; `serialize` 2/20 correct; `ntt` 4/8 and `invert_ntt` 4/6. That file is a statement about main, not about the 0.0.13 release; whether it matches 0.0.13 line for line is UNVERIFIED. The Keccak underneath, `libcrux-sha3 0.0.13`, carries a "pre-verification" badge in its README. So the portable path is **more verified** than the others, not verified end to end. It is still the only ML-KEM candidate with any machine-checked proofs.
  - A valgrind memcheck CT test runs in CI (`.github/workflows/libcrux-ct-test.yml`, `ctgrind-test` binaries), on x86 Ubuntu only.
  - An optional compile-time secret-independence check is available (feature `check-secret-independence`).
  - It has ACVP, NIST KAT and Wycheproof tests (`libcrux-ml-kem/tests/{acvp,nistkats,wycheproof}.rs`), against final FIPS 203.
  - 0.0.13 adds zeroisation of private keys, key pairs and encapsulation state, and fixes a missing FIPS 203 §7.3 hash check in the incremental API (which we do not turn on).
  - CI builds iOS (`hpke-ios.yml`) and wasm32 (`wasm-and-no-std-checks.yml`).
  - No RustSec or GitHub advisory names `libcrux-ml-kem` itself.
- **Caveats:**
  - **NEON is unproven and on by default on every aarch64 build (iOS and Android).** `verification_status.md` shows NEON arithmetic 0/13, NTT 0/7, compress 0/7, serialize 0/12. Three `build.rs` files, in `libcrux-ml-kem`, `libcrux-sha3` and `libcrux-intrinsics`, each read the build-time environment variable `LIBCRUX_DISABLE_SIMD128` and, if it is unset, add `cfg feature="simd128"` on aarch64. The same variable therefore also switches `libcrux-sha3` (the Keccak inside ML-KEM) between NEON and portable. `LIBCRUX_ENABLE_SIMD128` forces it back on. `simd128` is also a real Cargo feature of `libcrux-ml-kem` (`simd128 = ["libcrux-sha3/simd128", "libcrux-intrinsics/simd128"]`); if any crate in the graph turns it on, the environment variable cannot turn it off. Xcode, Gradle and the Flutter plugin tooling can each drop an environment variable without an error. How this is enforced is in question E1.1-3 and "Rules for every pinned crate".
  - **Shared secret not wiped.** The ML-KEM shared secret is a plain `[u8; 32]` (`pub type MlKemSharedSecret`, `src/ind_cca.rs:30`), returned by value and never zeroised. `zaru::kem` wraps every shared secret in `Zeroizing` at the call site, and a test proves the wrapper wipes it.
  - **Hand-written aarch64 assembly outside the proofs.** `libcrux-secrets 0.0.9` has `asm!` for constant-time select and swap (`src/int.rs:264-400`), gated `cfg(all(not(hax), target_arch = "aarch64"))`, so outside the hax proofs and compiled on every aarch64 build whatever the variable says. That code had RUSTSEC-2026-0212 (below). A grep (red-team check 1) finds no call to it from `libcrux-ml-kem 0.0.13/src` or `libcrux-sha3 0.0.13/src`; that it never runs for ML-KEM is UNVERIFIED by a build.
  - The README says binaries are not verified to be side-channel resistant.
  - **Maintainer change.** The project moved from Cryspen to `celabshq`; crates.io owners are now `franziskuskiefer` plus team `github:celabshq:crates`, and one account (`jschneider-bensch`) published every recent version. `libcrux-ml-kem 0.0.13`, `libcrux-sha3 0.0.13`, `-intrinsics 0.0.11`, `-secrets 0.0.9`, `-traits 0.0.11` and `-platform 0.0.5` were all published on 2026-12-09; the previous versions came out on 2026-11-19 (question E1.1-9).
  - Advisories in this stack, all patched at the pinned versions: see "Advisories".
- **Runner-up `ml-kem 0.3.7`** (RustCrypto, Apache-2.0 OR MIT):
  - README: "has never been independently audited".
  - cargo-checkct runs in CI, but on riscv32, thumbv6m/7em and x86_64 only, with no aarch64 (`ml-kem/checkct/.cargo/config.toml`).
  - Its changelog shows timing fixes from 0.3.3 to 0.3.7, the last three released on 2026-12-08 and 2026-12-09. The same "wait for it to settle" argument applies to the pick, released the same day.
- **Rejected:**
  - `fips203 0.5.0`: dudect exists but is not in CI; 0.5.0 fixed a Decompress rounding bug.
  - `aws-lc-rs 1.19.0`: C toolchain, no `wasm32-unknown-unknown` in `book/src/platform_support.md`, and it bundles RSA and elliptic-curve code we must not use.
  - `pqcrypto-mlkem 0.1.1`: RUSTSEC-2026-0161 unmaintained; RUSTSEC-2026-0585 unpatched.
  - `oqs 0.11.0`: C and cmake; bundles liboqs 0.13.0.

**Classic McEliece: no crate selected; mceliece6688128 recommended; final pick to the consultant (H4).**
- **Why no pick:** the owner chose to have the post-quantum consultant review D-007 before any KEM library is pinned (H4-2). The BSI note of 29 Sep 2026, read first-hand, says Classic McEliece "should currently no longer be used in new developments". This record does not reopen D-007.
- **Why 6688128 over 6960119:**
  - **One less rejection path:** the libmceliece API page says that for 6960119 only, `enc` and `dec` can fail on inputs that are not "narrowly decodable", because n = 6960 is not a multiple of 8 and the padding bits must be checked. For 6688128 every byte string of the right length is valid, so there is one less edge case to get right and to test.
  - **Sizes are practically equal** (`classic.mceliece.org/impl.html`, matched by a local build):

    | | public key | secret key | ciphertext |
    |---|---|---|---|
    | 6688128 | 1,044,992 B | 13,932 B | 208 B |
    | 6960119 | 1,047,319 B | 13,948 B | 194 B |

  - **Same standing:** both are in the ISO standard of June 2026 with f, pc and pcf variants (`classic.mceliece.org/iso.html`), and both are recommended by the designers for long-term security (`security.html`).
  - **Attack costs:** the BSI note does not separate the two sets. A secondary source gives slightly higher attack costs for 6688128: 2^102.4 against 2^101.6 for one attack, 2^141.3 against 2^140.5 for another. UNVERIFIED: the eprint 2026/1984 PDF could not be opened, only its abstract.
- **Crate options for the consultant and the owner:**
  - **`classic-mceliece-rust =3.1.0`** (MIT; 2025-02-21; last commit that day; two crates.io owners):
    - It is the only pure-Rust option for all four targets; the agent built it for Android and wasm32, and an iOS release binary.
    - It is a port of the NIST round-4 reference. The ISO page says the standard is compatible with that specification for the non-pc sets.
    - KATs run in CI (`kat_tests.yaml`).
    - **No CT tooling and no audit;** CT rests on a README claim.
    - One parameter set per build (`build.rs`). **If no parameter feature is set, `build.rs` quietly builds mceliece348864 (category 1) instead of failing.** If chosen, the wrapper asserts the 6688128 public-key, secret-key and ciphertext sizes at compile time, so a missing feature line fails the build.
    - It pulls `rand 0.8.8` (RUSTSEC-2026-0097, unsound, patched at 0.8.8) and `sha3 0.10.9`.
    - Measured minimum thread stack for keypair, encapsulate and decapsulate on aarch64-apple-darwin: about 167 KiB in release, about 1.5 MiB in debug. Debug overflows a 512 KiB iOS secondary thread, so run it on a dedicated thread with at least 2 MiB of stack.
  - **libmceliece (C, release 20260622):**
    - It is the designers' own vectorised code, with valgrind TIMECOP CT tests on by default and HOL Light proofs for the decoding parts (`lib.mceliece.org/security.html`, `verification.html`).
    - It is public domain, CC0, 0BSD, MIT-0 or MIT (`LicenseRef-PD-hp OR CC0-1.0 OR 0BSD OR MIT-0 OR MIT`).
    - It needs our own cross-compiled FFI build for iOS, Android and wasm ("cross-compilers aren't yet selected automatically"). The `libmceliece` crate 0.1.4 is Linux-only and links a prebuilt library, so it cannot be used.
  - **Rejected:**
    - `pqcrypto-classicmceliece 0.2.1`: RUSTSEC-2026-0167 unmaintained; PQClean archived.
    - liboqs: McEliece is Tier 3 and "may not be constant-time"; 6960119 fails its leak tests under clang -O2/-O3; disabled by default from 0.17, removal planned for 0.18.

**SLH-DSA-SHAKE-256s: `fips205 =0.5.0`** (IntegrityChain; 2026-10-23; pre-1.0; one crates.io owner and publisher, `integritychain`; 22 months between 0.4.1 and 0.5.0; MSRV 1.85).
- **Why:**
  - It is the only candidate whose tests run NIST ACVP vectors for **SHAKE-256s** specifically, across the pure, pre-hash and internal interfaces (`tests/nist_vectors/*/internalProjection.json.gz`, run in `.github/workflows/test.yml`), plus SLotH KATs for `slh-dsa-shake-256s` (`tests/sloth_kat.rs`).
  - It implements final FIPS 205: context strings, HashSLH-DSA, and hedged or deterministic signing.
  - It is `no_std`, with no `unsafe` and no heap. The README states every branch, loop bound and memory index depends on public data only.
  - Key types derive `ZeroizeOnDrop` (`src/types.rs:84-156`).
  - CI builds wasm32 and checks `aarch64-apple-ios`, `aarch64-linux-android` and `armv7-linux-androideabi`.
  - It has no advisories.
- **Caveats:**
  - No audit, found or claimed.
  - The dudect run in `dudect/README.md` (4 hours, max t = +2.29, threshold 5) covers SHA2-128s, **not SHAKE-256s**.
  - **It runs on `sha3 0.10.9` → `keccak 0.1.6` and `sha2 0.10.9`, not on the `shake`/`keccak 0.2.2` pinned for SHAKE256** (see "Full dependency graph"). The `asm` feature of `keccak 0.1.6` stays off. The SHAKE256 notes below cover `keccak 0.2.2`; for `keccak 0.1.6` E1.4 repeats the advisory, CT and vector checks, and the wrapper tests run SHAKE256 vectors through the `sha3 0.10.9` path too.
  - It uses the `rand_core 0.6` trait (fed by our wrapper, "Randomness").
  - The published crate leaves out most vector files, so we vendor them for our tests.
- **Sizes (FIPS 205):** public key 64 B, secret key 128 B, signature 29,792 B.
- **Published figures** (`benches/README.md`, i7-13700K, 2026-10-01): keygen 103 ms, **sign 1.23 s**, verify 1.73 ms. Not our measurement.
- **Runner-up `slh-dsa 0.2.0`** (RustCrypto; 2026-12-03; MSRV 1.87; README "never been independently audited"):
  - It has no HashSLH-DSA.
  - Its ACVP files contain no SHAKE-256s cases; SHAKE-256s is covered only by internal-interface KATs (`tests/known_answer_tests.rs`).
  - Its CI has no CT tooling.
  - It uses `shake 0.1.0` / `keccak 0.2.2`, so it avoids the second Keccak, but adds `pkcs8`, `der`, `spki`, `const-oid`, `hmac`, `sha2 0.11`, `signature` and `zerocopy`.
- **Rejected:**
  - `oqs 0.11.0`: ships only SPHINCS+ round 3; SLH-DSA exists only in unreleased HEAD; liboqs GHSA-4v62-6gqr-8xw7, an out-of-bounds read in SLH-DSA verify, is fixed only in liboqs 0.17.0.
  - `pqcrypto-sphincsplus 0.7.2`: pre-FIPS SPHINCS+; RUSTSEC-2026-0160 unmaintained.
  - `aws-lc-rs`: no SLH-DSA API.
  - libcrux: no SLH-DSA crate.

**ML-DSA-87: nothing selected (registered algorithm id, not built).**
- **Candidate if it is ever built: `ml-dsa 0.1.3`** (RustCrypto):
  - It is the only candidate with CT checking in CI (cargo-checkct in `.github/workflows/ml-dsa.yml`), plus ACVP and Wycheproof tests for ML-DSA-87.
  - Its past advisories are fixed: RUSTSEC-2025-0144 (Decompose timing), GHSA-h37v-hp6w-2pp8, GHSA-5x2r-hc65-25f9.
  - It has no audit.
- **Runner-up `libcrux-ml-dsa 0.0.13`:**
  - Its proofs run admit-only in CI (`mldsa-hax.yml`).
  - Advisories RUSTSEC-2026-0076, -0077, -0125 (AVX2 accepted a forged signature) and -0126 are fixed by 0.0.9.
- **Not candidates now:**
  - `fips204 0.5.0`: fixes sit unreleased in HEAD (GHSA-qm6h-6xvj-x26r, GHSA-76g4-mq38-7mcv).
  - `pqcrypto-mldsa`: unmaintained, with unpatched RUSTSEC-2026-0586 and -0657.
- Re-run the survey before any build.

**SHAKE256: `shake =0.1.0` with `keccak =0.2.2`** (RustCrypto).
- **Correction to the plan wording:** `sha3 0.12.0` no longer contains SHAKE. Its CHANGELOG says "`Shake`, `Shake128`, and `Shake256` types (moved to the `shake` crate) (#869)".
- **Scope:** this is the SHAKE256 that our own code calls (D-005 hashing, the KEM combiner, Merkle hashing). It is not the Keccak inside SLH-DSA (`keccak 0.1.6`) or inside ML-KEM (`libcrux-sha3`).
- **Why:**
  - Keccak-f has no secret-dependent tables or branches by design; `keccak/src/backends/soft.rs` has no data-dependent branch.
  - The ARMv8 SHA-3 instructions are detected at run time, and the software backend can be forced with `--cfg keccak_backend="soft"`.
  - `no_std`; CI builds wasm32 and thumbv7em.
  - Its only advisory, RUSTSEC-2026-0012, concerns the off-by-default `asm` feature on ARMv8 in the 0.1 line and is patched since 0.1.6.
- **Caveats:**
  - No audit and no CT tooling in CI.
  - `zeroize` is off by default in `shake`; the table turns it on.
  - The source of `shake/tests/data/shake256_kat.blb` is not stated (UNVERIFIED as NIST CAVP), so E1.4 adds NIST CAVP SHAKE256 vectors, including VariableOut, to our own tests, and runs them through both `shake`/`keccak 0.2.2` and `sha3 0.10.9`/`keccak 0.1.6`.
- **Runner-up `libcrux-sha3 0.0.13`:** it has ctgrind CI and CAVP vectors, but three SHAKE API bugs in 2026 (RUSTSEC-2026-0074, -0207, -0208).
- **Rejected:**
  - `tiny-keccak 2.0.2`: no release since 2020.
  - `aws-lc-rs`: no SHAKE API.

**AES-256-GCM-SIV: `aes-gcm-siv =0.12.1` with `aes =0.9.4`, `polyval =0.7.3`** (RustCrypto).
- **Why:**
  - It is the only pure-Rust option for every target.
  - It runs the RFC 8452 Appendix C.2 and C.3 vectors (`tests/aes256gcmsiv.rs`, `tests/ctr_wrap.rs`) and Wycheproof (`tests/data/wycheproof-256_{pass,fail}.blb`).
  - It enforces the RFC 8452 §6 limits (2^36 bytes) and compares tags in constant time (`ctutils::CtEq`). On a tag mismatch it re-applies the keystream, **restoring the ciphertext** in the buffer (`src/lib.rs:320-327`): plaintext is not exposed, but nothing is zeroed either.
  - Software AES is fixsliced, with no lookup tables; ARMv8 AES and PMULL are detected at run time.
  - `no_std`; CI builds wasm32.
  - No advisories against `aes-gcm-siv`, `aes` or `polyval`. Its helpers `ctutils` and `cmov` had ARM-relevant CT advisories in 2026, both patched at the pinned versions ("Advisories").
- **Caveats:**
  - README: "No security audits of this crate have ever been performed." The NCC Group review of 2020-02-13 (read first-hand) covered `aes-gcm`, the old `aes-soft`/`aesni` and `polyval`, found no vulnerability, and did not cover `aes-gcm-siv` or today's fixslice and ARMv8 backends.
  - **Buffer wiping is the wrapper's job.** `zaru::aead` holds key bytes and every plaintext buffer it owns in `Zeroizing`, and wipes the in-place buffer itself after a failed decryption and after the caller has taken a plaintext. What the crate's `zeroize` feature wipes inside the cipher state is checked in E1.4 (UNVERIFIED here). A test proves the wrapper wipes.
  - The software POLYVAL fallback (BearSSL ctmul) is constant time only where the CPU multiply is. On wasm32 that depends on the engine (UNVERIFIED). On 32-bit ARM, `cmov` and `ctutils` use the soft fallback that had RUSTSEC-2026-0003 (question E1.1-10).
  - `aes 0.9.4` declares MSRV **1.89**. It is not forced: `aes-gcm-siv 0.12.1` accepts `aes ^0.9`, and `aes 0.9.2` declares 1.85. The changes in 0.9.3 and 0.9.4 are the MSRV bump, VAES backends, a smaller software key schedule and inlining; none is a security fix (question E1.1-6).
- **Rejected:** `aws-lc-rs` has `AES_256_GCM_SIV` but needs a C toolchain, has no `wasm32-unknown-unknown`, and bundles banned public-key code.

**Argon2id: `argon2 =0.6.0`** (RustCrypto).
- **Why:**
  - It is the only maintained, pure-Rust, `no_std` candidate that builds for wasm32.
  - It runs the RFC 9106 §5.3 Argon2id vector, with secret and associated data (`tests/kat.rs`).
  - No advisories.
- **Finding:** the `zeroize` feature wipes the initial hash and the final block, but `impl Drop for Blocks` (`argon2/src/block.rs:191`) frees the memory matrix **without wiping it** (read first-hand). The wrapper must call `hash_password_into_with_memory` with a buffer it owns and zeroise that buffer itself (E1.4, with a test; question E1.1-5).
- **Caveats:**
  - No audit.
  - **Data-dependent memory access.** The second half of each Argon2id pass uses memory access that depends on the data (the Argon2d part, by design in RFC 9106). Code running on the same device can learn something through cache timing. This is inherent to Argon2id, not to the crate; it is passed to E0.9 with the parameter question.
  - Parallel lanes need the opt-in `parallel` feature (rayon); whether it gives real threads on wasm32 is UNVERIFIED.
  - Memory and time parameters are not chosen here; they are a security and UX trade-off for E0.9 and the owner.
- **Rejected:** `rust-argon2 3.0.0` (std only, no zeroise, 31 `unsafe` blocks, no RFC 9106 §5.3 vector); libsodium bindings (C toolchain; `sodiumoxide` unmaintained, RUSTSEC-2021-0137).

### Advisories

Every RustSec advisory that matches a locked crate is patched at the locked version (red-team check 1 ran the RustSec database of 2026-12-09 against the lock file). Listed so that each bump re-checks them:

| Advisory | Crate | What | Pinned version |
|---|---|---|---|
| RUSTSEC-2025-0133 | `libcrux-intrinsics` | fixed ≥0.0.4 | 0.0.11 |
| RUSTSEC-2026-0074, -0207, -0208 | `libcrux-sha3` | SHAKE API bugs; fixed ≥0.0.10; stated not to affect ML-KEM (UNVERIFIED by us) | 0.0.13 |
| RUSTSEC-2026-0212 | `libcrux-secrets` | aarch64 `asm!` CT select/swap compared unspecified high bits; fixed ≥0.0.6 | 0.0.9 |
| RUSTSEC-2026-0385 | `ctutils` | non-CT mask generation; fixed ≥0.4.4. `ctutils::CtEq` is the AES-GCM-SIV tag compare | 0.4.9 |
| RUSTSEC-2026-0003 | `cmov` | non-CT on 32-bit ARM; affects ≤0.4.3 | 0.5.4 |
| RUSTSEC-2026-0012 | `keccak` | ARMv8 `asm` feature (0.1 line); fixed ≥0.1.6; feature stays off | 0.1.6, 0.2.2 |
| RUSTSEC-2026-0097 | `rand` 0.8 | unsound; fixed at 0.8.8 (only if `classic-mceliece-rust` is chosen) | 0.8.8 |
| RUSTSEC-2026-0173 | `proc-macro-error2` | unmaintained; in the lock file only behind `cfg(hax)`, never compiled | n/a |

Two of these (RUSTSEC-2026-0212, -0003) are 2026 constant-time bugs on ARM in the helper layer phones rely on. That is why the CT harness below covers `ctutils` and `cmov` through our AEAD wrapper, on aarch64.

### Build-time code

Threat-model scope includes dependencies and CI (owner answer to E0.6-27, HAG-43, "In scope"). Code that runs on CI and developer machines at build time:
- **8 build scripts (`build.rs`):** `libcrux-ml-kem`, `libcrux-sha3`, `libcrux-intrinsics`, `classic-mceliece-rust` (if chosen), `libc`, `generic-array`, `proc-macro2`, `quote`. Adding `getrandom 0.4.4` for the wrapper adds a ninth.
- **1 proc-macro:** `zeroize_derive` (with `syn`, `quote`, `proc-macro2`, `unicode-ident`).
- **Lock-only proof and test deps:** `cfg(hax)` and `cfg(valgrind_ct_test)` bring `hax-lib`, `core-models`, `uuid`, `serde_json`, `crabgrind` → `cc` + `bindgen` + `clang-sys` (a C/clang build if that cfg were ever set) and `proc-macro-error2` into `Cargo.lock`. No normal build compiles them. `cargo deny` scans them by default unless `[graph] targets` lists the real targets.
- **`RUSTFLAGS` cfgs change security behaviour:** `--cfg eurydice` removes the `MlKemPrivateKey` zeroise `Drop` (`libcrux-ml-kem` `types.rs:142`), `--cfg hax` swaps in proof-only code, and `--cfg keccak_backend` selects the `keccak 0.2.2` backend.

### Rules for every pinned crate

- The pin is exact, `default-features = false` with the features in the table, and `Cargo.lock` is committed. Any version change is a protected-path change and repeats this record's checks: advisories, changelog, CT tooling, vectors, the dependency graph, the duplicate list and licences.
- `cargo deny` and `cargo audit` run in CI (E0.2; the owner chose to run both on HAG-73). Licence allow-list: question E1.1-7. Duplicate exceptions: question E1.1-8. `deny.toml` sets `[graph] targets` to the shipped targets, and the RUSTSEC-2026-0173 hit (lock-only) is either outside those targets or a written exception.
- **Crate-name allow-list and ban list.** Exact pins and lock checksums stop a changed version, not a wrong name. Look-alike names anyone could register today include `fips-205`, `fips205-rs`, `libcrux-mlkem`, `classic-mceliece`, `mceliece`, `shake256`, `argon2id`, `aesgcmsiv` and `keccak-rs`; `mlkem` already exists under an unrelated owner (2023), one character from `ml-kem`. So `deny.toml` `[bans] allow = [...]` lists every crate name in the reviewed lock file, and `deny = [...]` names at least `p256`, `p384`, `k256`, `x25519-dalek`, `ed25519-dalek`, `curve25519-dalek`, `ecdsa`, `rsa`, `ring`, `aws-lc-rs`, `aws-lc-sys`, `openssl`, `oqs`, `pqcrypto-*` (backing up ADR-0046).
- **NEON gate for libcrux** (if the owner picks E1.1-3 A): our own build files set `LIBCRUX_DISABLE_SIMD128=1` (`.cargo/config.toml` `[env]` and the iOS and Android build scripts), not the developer's shell. CI builds the production aarch64 targets (`aarch64-apple-ios`, `aarch64-linux-android`) through the same tool path the app uses (the Flutter plugin build, Xcode, Gradle), with `cargo build -vv`, and **fails if any `libcrux-*` rustc call carries `feature="simd128"`**, or if `LIBCRUX_ENABLE_SIMD128` is set anywhere. This catches both a dropped variable and the Cargo feature being turned on by another crate.
- **Wrapper wiping:** `zaru::kem` wraps every ML-KEM (and McEliece) shared secret and every seed it creates in `Zeroizing`; `zaru::aead` wipes key bytes and every buffer it owns, including after a failed decryption; `zaru::kdf` uses a caller-owned, zeroised Argon2 buffer. Each has a test.
- **Pinned `RUSTFLAGS`:** the release build sets `RUSTFLAGS` itself and refuses unknown `--cfg` values, so `eurydice`, `hax` or a `keccak_backend` change cannot slip in.
- **Release age:** whether a version may be pinned on its release day is question E1.1-9.
- Each wrapper in `zaru::kem`, `zaru::sig`, `zaru::aead` and `zaru::kdf` carries its own copy of the NIST or RFC vectors and Wycheproof where available, and does not rely on the upstream test suite.
- Our CI adds a CT harness (dudect or valgrind secret-poisoning) over our wrappers on x86_64 and aarch64, including the `ctutils`/`cmov` paths through `zaru::aead`, because no proposed crate runs CT tooling on aarch64 for the code paths mobile uses. 32-bit ARM and x86_64 Android depend on question E1.1-10.

### Rust version

`libcrux-ml-kem 0.0.13` declares MSRV 1.88 and `aes 0.9.4` 1.89. The CI toolchain is **Rust 1.95.0**, the version E0.2 uses and the owner approved on HAG-73. The crates' MSRV only sets the floor the workspace declares (`rust-version`); question E1.1-6 picks between `aes 0.9.4` (floor 1.89) and `aes 0.9.2` (floor 1.88, set by libcrux). The toolchain file is a protected path.

## What E1.x must benchmark (nothing measured yet)

On a mid-range Android phone, a recent iPhone, browser WASM (for M4) and the server target:

1. **SLH-DSA-SHAKE-256s signing time** on the server, and its spread. Log heads (E4.1) and the policy list are signed with it. Signing must keep up with the log-head rate, or heads are batched (plan-simplification §5, gate b). Measure single-thread and with any parallel hashing. With `fips205` this is the software `keccak 0.1.6` path (its ARMv8 `asm` path stays off, and `--cfg keccak_backend` does not reach it); if the owner picks the runner-up `slh-dsa`, measure `keccak 0.2.2` with its software backend and with ARMv8 SHA-3 instructions. The 1.23 s figure above is the crate author's desktop number.
2. SLH-DSA-SHAKE-256s verification on each client platform (every client verifies log heads), plus keygen.
3. ML-KEM-1024 keygen, encapsulate and decapsulate, with libcrux on NEON and on the portable path (`LIBCRUX_DISABLE_SIMD128=1`, which also switches `libcrux-sha3`). The cost of forcing portable feeds question E1.1-3.
4. Classic McEliece (the H4 choice) keygen, encapsulate and decapsulate, peak stack and peak heap, on each phone. Keygen time matters most; the 1 MB public key is also a transfer and storage cost.
5. The full hybrid KEM (E1.2), including the SHAKE256 combiner, end to end.
6. AES-256-GCM-SIV throughput at the vault size buckets (E1.4), with hardware AES and with the forced software backend (wasm32 has no hardware path).
7. SHAKE256 throughput for 512-bit outputs (D-005) and Merkle hashing rates.
8. Argon2id time and peak memory at the parameters E0.9 proposes, on the weakest supported phone and in WASM, including sequential lanes.
9. Binary-size growth of the iOS and Android FFI library and the WASM bundle for each crate.

## Owner questions

Copied as entries E1.1-1 to E1.1-10 in `docs/owner-queue.md` (Open). Nothing here is decided; every option stays open until the owner answers.

1. **E1.1-1. Accept these libraries?** (Stop condition 1.) Beyond the picks: the signature library brings its own older SHA-3 code; 7 libraries come in two versions; about 46 end up in the app. Both key-exchange pins still wait on the consultant (H4-2); no key-exchange code before then.
   - A. Accept the table with those facts written in.
   - B. RustCrypto runners-up for ML-KEM and SLH-DSA. For: one SHA-3 copy. Against: fewer SHAKE-256s vectors, no HashSLH-DSA, 8 other libraries, recent ML-KEM timing fixes.
   - C. Ask for changes.

   Recommendation: A, most first-hand evidence. The ML-KEM pick was also released today.
2. **E1.1-2. No proposed library has had an outside security audit.**
   - A. Add the pinned libraries to the external audit scope (H5, E10.2).
   - B. Pay for a separate audit before M3 (stop condition 6, money).
   - C. Accept the risk with our own timing tests and test vectors only.

   Recommendation: A, plus our own timing tests on phones.
3. **E1.1-3. Turn off libcrux's ARM fast path on phones?** The ARM (NEON) code has no proofs. The portable code is more proven, but not fully: key parts (`ind_cpa`, sampling, matrix) are unproven. The switch is a build setting that app build tools can drop without warning.
   - A. Use the portable code on iOS and Android, and have CI fail the build if the fast code slipped back in. Costs speed; benchmark 3 measures it.
   - B. Accept the fast code.

   Recommendation: A. Speed never overrides security (D-026).
4. **E1.1-4. Which Classic McEliece library, after the consultant's H4-2 answer?** Either way the build must fail if the parameter set is not 6688128; today one missing line quietly builds a weaker set.
   - A. `classic-mceliece-rust`: pure Rust, easy builds, but no timing tests and no release since Feb 2025.
   - B. libmceliece: the designers' C code with timing tests and partial proofs, but we must cross-build it ourselves.

   Recommendation: B, set 6688128. Timing evidence matters more than build ease. Final pick goes with the consultant.
5. **E1.1-5. argon2 does not wipe its working memory.** Our wrapper can hand it a buffer we own and wipe ourselves.
   - A. Accept this workaround, and have an agent draft a bug report for you to file upstream (outside contact, H11).
   - B. Accept the workaround, no report.
   - C. Look for another library (none found today that fits every target).

   Recommendation: A. The fix is in our code either way; the report helps upstream at no risk.
6. **E1.1-6. Minimum Rust version.** CI uses Rust 1.95.0 (approved for E0.2). This sets only the oldest version the code declares.
   - A. Pin `aes 0.9.4`; floor 1.89. Newest release, smaller key schedule.
   - B. Pin `aes 0.9.2`; floor 1.88 (set by libcrux). Same security fixes, older release.

   Recommendation: A. No security difference; newest release; CI is far above both.
7. **E1.1-7. Which licences may dependencies use?** CI allows only Apache-2.0 today; you said this is settled with E1.1. The chosen set needs Apache-2.0, MIT and Unicode-3.0 (a build-time text-table library).
   - A. Allow exactly those three; add others only when a new library needs one.
   - B. Allow a wider permissive list now: also ISC, BSD-2/3-Clause, CC0-1.0, 0BSD, MIT-0, Unlicense.

   Recommendation: A. Fails closed, and each widening gets a look. All are fine with Apache-2.0 and AGPL-3.0.
8. **E1.1-8. Allow 7 libraries in two versions?** E0.2's CI rule bans duplicate versions. The set has 7 pairs (`keccak`, `digest`, `rand`, `rand_core`, `crypto-common`, `block-buffer`, `cpufeatures`), mostly because `fips205` uses older RustCrypto parts.
   - A. Allow these 7 by name, each with a written reason; any new duplicate still fails.
   - B. Change the picks to avoid them (for example `slh-dsa`; see E1.1-1 B).
   - C. Turn the rule into a warning.

   Recommendation: A. Keeps the rule strict and the best-evidenced picks.
9. **E1.1-9. Wait before using a brand-new release?** The proposed libcrux versions came out today.
   - A. A version must be public for N days before we pin it (you pick N, for example 14), unless it fixes a security bug.
   - B. No wait; review each release as it comes.

   Recommendation: A, N = 14. A short wait lets others find a broken or hijacked release first; security fixes still go in fast.
10. **E1.1-10. Which Android chip types ship?** Flutter builds 64-bit ARM, 32-bit ARM and x86_64 (emulators) by default. Our timing evidence covers 64-bit ARM and x86_64 only; 32-bit ARM uses a fallback that had a timing bug this year.
    - A. 64-bit ARM only.
    - B. 64-bit ARM and x86_64.
    - C. All three; add 32-bit ARM timing tests.

    Recommendation: A for release builds; x86_64 only in debug builds for emulators. Fewer targets to prove.

## Consequences

- **E1.2 (`zaru::kem`) waits on the consultant's H4-2 answer** (HAG-18: "Expert opinion before any code depends on it") **and on questions E1.1-1, -3, -4, -7, -8 and -9.** No ML-KEM or McEliece code is written before then, not even the ML-KEM half.
- E1.3 (`zaru::sig`) builds SLH-DSA only (HAG-67), after E1.1-1, -7 and -8. The D-008 wording and the gates in plan-simplification §5 stay with their own tasks. ML-DSA-87 gets an algorithm id in E1.5 and no code.
- E1.4 uses `shake`, not `sha3`, for SHAKE256 in our own code; runs NIST CAVP SHAKE256 vectors through both Keccak copies; wraps Argon2id with a caller-owned, zeroised buffer; and wipes AEAD buffers in the wrapper.
- E0.2's `deny.toml` changes once the owner answers E1.1-7 and E1.1-8: licence list, duplicate exceptions, crate-name allow and ban lists, `[graph] targets`.
- Every dependency here is pre-1.0 except `aes-gcm-siv`'s ecosystem crates, and most have one or few maintainers; libcrux changed organisation this year. Exact pins, the committed lock file and re-running this survey on every bump are the controls. A security fix upstream needs a fast, reviewed bump path (E0.2).
- No pinned crate brings RSA, elliptic-curve, pairing or JWT code (checked in the resolved graph). `aws-lc-rs` and `oqs` are excluded partly because they bundle such code; the `cargo deny` ban list enforces this.
- Open risks: no audits; no CT tooling on aarch64 upstream; libcrux's portable path only partly proven; three Keccak copies; the wasm32 constant-time multiply question for POLYVAL (UNVERIFIED); 32-bit ARM CT not covered; McEliece pending; the 6688128 vs 6960119 attack-cost split (UNVERIFIED).

## Threat note

This record decides which third-party code holds every Zaru secret. An attacker gains if a pin carries a known flaw, if unproven code ships while the owner believes it proven (the NEON path, the partly proven portable path), if a KEM library is built in before the consultant clears D-007, if a hijacked or misnamed crate enters the graph, or if a secret is left in memory. The controls: exact pins with `default-features = false`, a committed lock file, the full transitive list and duplicate list re-checked on every bump, the crate-name allow and ban lists, the NEON CI gate, one wrapper-owned randomness source, wrapper-side wiping with tests, and our own vectors and CT harness on aarch64.
