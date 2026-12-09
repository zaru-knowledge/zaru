# ADR-0079: Cryptographic library selection and pinned versions

- **Status:** Proposed. Choosing libraries and adding dependencies are owner decisions (`CLAUDE.md`, Never assume), so this record becomes Accepted only when the owner answers the questions under "Owner questions" below ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)). The Classic McEliece choice also waits on the post-quantum consultant (H4, owner answer to H4-2, card HAG-18).
- **Date:** 2026-12-09
- **Source:** task E1.1 (`docs/implementation-plan.md`). Scope set by owner answers: RSA and elliptic curves banned outright ([ADR-0046](0046-rsa-and-elliptic-curves-banned-outright.md), HAG-15); no elliptic-curve signatures anywhere and compatibility mode dropped for good ([ADR-0076](0076-no-elliptic-curve-signatures-anywhere.md), HAG-68, HAG-67); one signature scheme, SLH-DSA (HAG-67: "if SLH-DSA is quantum resistant, then let's go with SLH-DSA as one signature"); McEliece reviewed by the consultant before any KEM library is pinned (HAG-18, owner-queue H4-2).

## Context

[ADR-0031](0031-crypto-baseline-and-agility.md) says the libraries, versions and constant-time evidence are pinned here, and `CLAUDE.md` forbids hand-rolling a primitive. The primitives are fixed by D-005, D-007, D-008, D-009 and `architecture.md` (Argon2id, RFC 9106, kit passphrase only). Following the owner answers above:

- **Signatures:** only SLH-DSA-SHAKE-256s ships. ML-DSA-87 stays a registered algorithm id that is not built, so this record names a candidate crate for it and selects nothing. The plan review (`docs/research/plan-simplification.md` §5) gates the one-scheme change on the strict-channel research (ADR-0074) and on the SLH-DSA signing rate for log heads. The `decisions.md` wording for D-008 is not changed here.
- **No ES256 or JWT libraries.** No library is chosen for RSA, elliptic-curve or pairing operations.
- **Targets:** a Rust core called from Flutter through FFI (a foreign function interface) on iOS and Android first; the web SDK comes later at M4 ([ADR-0078](0078-no-web-release-until-signed-bundles.md)) and needs `wasm32-unknown-unknown`.
- **Licence:** the core is Apache-2.0 (D-022, root `LICENSE`). A dependency is compatible if it is Apache-2.0, MIT, ISC, BSD-style, CC0, 0BSD or public domain. Copyleft (GPL, LGPL) is not.

**Method.** Agents read the evidence first-hand on 2026-12-09:
- crates.io release data (`/api/v1/crates/<name>/versions`);
- the RustSec advisory database and each repo's GitHub security advisories;
- repo sources at HEAD (CI workflows, test vectors, `build.rs`, changelogs) and the published crate files;
- the audit reports that exist.

Three crates were also compiled `no_std` for `aarch64-apple-ios`, `aarch64-linux-android` and `wasm32-unknown-unknown` (`ml-kem`, `libcrux-ml-kem`, `fips203`); they compile, but nothing was run on those targets. Anything not read first-hand is marked **UNVERIFIED**. No benchmark was run (see "What E1.x must benchmark"). No request carried the project name, its domain or the owner's details.

**Terms.**
- **Constant time (CT):** run time and memory access do not depend on secrets.
- **dudect, ctgrind, cargo-checkct:** tools that test this, respectively statistically, with valgrind marking secrets as uninitialised, and by binary analysis (BINSEC).
- **KAT:** known-answer test.
- **ACVP:** NIST's test-vector format.
- **Wycheproof:** a public suite of edge-case vectors.
- **MSRV:** the minimum supported Rust version.

## Decision

Proposed by an agent; nothing here is decided until the owner answers. The proposal is to pin these exact versions (`=x.y.z` in Cargo, with `Cargo.lock` committed) when E1.2 to E1.4 add the dependencies.

### Selection table

| Primitive | Proposed crate (pin) | Ships in MVP? | Licence | Runner-up |
|---|---|---|---|---|
| ML-KEM-1024 (FIPS 203) | `libcrux-ml-kem =0.0.13` | Yes, as half of the D-007 hybrid; pin waits on H4-2 | Apache-2.0 | `ml-kem =0.3.7` (RustCrypto) |
| Classic McEliece | Recommended set **mceliece6688128**. Crate: `classic-mceliece-rust =3.1.0` (feature `mceliece6688128`), or libmceliece (C) through our own FFI build. **No pick until H4-2** | Waits on H4-2 | MIT; libmceliece public domain / CC0 / 0BSD / MIT-0 / MIT | see below |
| SLH-DSA-SHAKE-256s (FIPS 205) | `fips205 =0.5.0` | Yes, the only signature | MIT OR Apache-2.0 | `slh-dsa =0.2.0` (RustCrypto) |
| ML-DSA-87 (FIPS 204) | **None selected** (registered id, not built). Candidate: `ml-dsa 0.1.3` | No | Apache-2.0 OR MIT | `libcrux-ml-dsa 0.0.13` |
| SHAKE256 (FIPS 202) | `shake =0.1.0` with `keccak =0.2.2` | Yes | MIT OR Apache-2.0 | `libcrux-sha3 0.0.13` |
| AES-256-GCM-SIV (RFC 8452) | `aes-gcm-siv =0.12.1` with `aes =0.9.4`, `polyval =0.7.3`; features `aes`, `zeroize` | Yes | MIT OR Apache-2.0 | none that covers every target |
| Argon2id (RFC 9106) | `argon2 =0.6.0` (pulls `blake2 0.11.0`); `default-features = false`, features `alloc`, `zeroize` | Yes (kit passphrase) | MIT OR Apache-2.0 | `rust-argon2 3.0.0` |

**No proposed crate has ever had a third-party security audit of the version pinned.** This is the main open risk; see the owner questions.

### Per primitive

**ML-KEM-1024: `libcrux-ml-kem =0.0.13`** (celabshq, formerly Cryspen; published 2026-12-09; pre-1.0; MSRV 1.88; pure Rust, `no_std`).
- **Why:**
  - It is the only candidate with machine-checked proofs (hax/F*) of correctness and panic freedom, plus a valgrind memcheck CT test in CI (`.github/workflows/libcrux-ct-test.yml`, `ctgrind-test` binaries).
  - An optional compile-time secret-independence check is available (feature `check-secret-independence`).
  - It has ACVP, NIST KAT and Wycheproof tests (`libcrux-ml-kem/tests/{acvp,nistkats,wycheproof}.rs`), against final FIPS 203.
  - 0.0.13 adds zeroisation and fixes a missing FIPS 203 §7.3 hash check in the incremental API.
  - CI builds iOS (`hpke-ios.yml`) and wasm32 (`wasm-and-no-std-checks.yml`).
  - No RustSec or GitHub advisory names this crate.
- **Caveats:**
  - **The NEON (ARM SIMD) code, which `build.rs` turns on for every aarch64 build (iOS and Android), is not verified:** `libcrux-ml-kem/proofs/verification_status.md` shows Neon arithmetic 0/13, NTT 0/7, serialize 0/12. Setting `LIBCRUX_DISABLE_SIMD128=1` forces the portable, verified path. Owner question 3.
  - The ctgrind job runs on x86 Ubuntu only. The README says binaries are not verified to be side-channel resistant.
  - Dependency advisories: `libcrux-intrinsics` RUSTSEC-2025-0133 (fixed ≥0.0.4); `libcrux-sha3` RUSTSEC-2026-0074, -0207, -0208 (fixed ≥0.0.10; stated not to affect ML-KEM, UNVERIFIED by us).
- **Runner-up `ml-kem 0.3.7`** (RustCrypto, Apache-2.0 OR MIT):
  - README: "has never been independently audited".
  - cargo-checkct runs in CI, but on riscv32, thumbv6m/7em and x86_64 only, with no aarch64 (`ml-kem/checkct/.cargo/config.toml`).
  - Its changelog shows timing fixes from 0.3.3 to 0.3.7, the last three released on 2026-12-08 and 2026-12-09. That argues for waiting, not for rejecting it.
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
  - **`classic-mceliece-rust =3.1.0`** (MIT; 2025-02-21; last commit that day):
    - It is the only pure-Rust option for all four targets; the agent built it for Android and wasm32, and an iOS release binary.
    - It is a port of the NIST round-4 reference. The ISO page says the standard is compatible with that specification for the non-pc sets.
    - KATs run in CI (`kat_tests.yaml`).
    - **No CT tooling and no audit;** CT rests on a README claim.
    - One parameter set per build (`build.rs`).
    - Measured minimum thread stack for keypair, encapsulate and decapsulate on aarch64-apple-darwin: about 167 KiB in release, about 1.5 MiB in debug. Debug overflows a 512 KiB iOS secondary thread, so run it on a dedicated thread with at least 2 MiB of stack.
  - **libmceliece (C, release 20260622):**
    - It is the designers' own vectorised code, with valgrind TIMECOP CT tests on by default and HOL Light proofs for the decoding parts (`lib.mceliece.org/security.html`, `verification.html`).
    - It is public domain, CC0, 0BSD, MIT-0 or MIT.
    - It needs our own cross-compiled FFI build for iOS, Android and wasm ("cross-compilers aren't yet selected automatically"). The `libmceliece` crate 0.1.4 is Linux-only and links a prebuilt library, so it cannot be used.
  - **Rejected:**
    - `pqcrypto-classicmceliece 0.2.1`: RUSTSEC-2026-0167 unmaintained; PQClean archived.
    - liboqs: McEliece is Tier 3 and "may not be constant-time"; 6960119 fails its leak tests under clang -O2/-O3; disabled by default from 0.17, removal planned for 0.18.

**SLH-DSA-SHAKE-256s: `fips205 =0.5.0`** (IntegrityChain; 2026-10-23; pre-1.0; one maintainer; MSRV 1.85).
- **Why:**
  - It is the only candidate whose tests run NIST ACVP vectors for **SHAKE-256s** specifically, across the pure, pre-hash and internal interfaces (`tests/nist_vectors/*/internalProjection.json.gz`, run in `.github/workflows/test.yml`), plus SLotH KATs for `slh-dsa-shake-256s` (`tests/sloth_kat.rs`).
  - It implements final FIPS 205: context strings, HashSLH-DSA, and hedged or deterministic signing.
  - It is `no_std`, with no `unsafe` and no heap. The README states every branch, loop bound and memory index depends on public data only.
  - CI builds wasm32 and checks `aarch64-apple-ios`, `aarch64-linux-android` and `armv7-linux-androideabi`.
  - It has no advisories.
- **Caveats:**
  - No audit, found or claimed.
  - The dudect run in `dudect/README.md` (4 hours, max t = +2.29, threshold 5) covers SHA2-128s, **not SHAKE-256s**.
  - It uses `rand_core 0.6`.
  - The published crate leaves out most vector files, so we vendor them for our tests.
- **Sizes (FIPS 205):** public key 64 B, secret key 128 B, signature 29,792 B.
- **Published figures** (`benches/README.md`, i7-13700K, 2026-10-01): keygen 103 ms, **sign 1.23 s**, verify 1.73 ms. Not our measurement.
- **Runner-up `slh-dsa 0.2.0`** (RustCrypto; 2026-12-03; README "never been independently audited"):
  - It has no HashSLH-DSA.
  - Its ACVP files contain no SHAKE-256s cases; SHAKE-256s is covered only by internal-interface KATs (`tests/known_answer_tests.rs`).
  - Its CI has no CT tooling.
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
- **Why:**
  - Keccak-f has no secret-dependent tables or branches by design; `keccak/src/backends/soft.rs` has no data-dependent branch.
  - The ARMv8 SHA-3 instructions are detected at run time, and the software backend can be forced with `--cfg keccak_backend="soft"`.
  - `no_std`; CI builds wasm32 and thumbv7em.
  - Its only advisory, RUSTSEC-2026-0012, concerns an off-by-default `asm` feature on ARMv8 and is patched since 0.1.6.
- **Caveats:**
  - No audit and no CT tooling in CI.
  - The source of `shake/tests/data/shake256_kat.blb` is not stated (UNVERIFIED as NIST CAVP), so E1.4 adds NIST CAVP SHAKE256 vectors, including VariableOut, to our own tests.
- **Runner-up `libcrux-sha3 0.0.13`:** it has ctgrind CI and CAVP vectors, but three SHAKE API bugs in 2026 (RUSTSEC-2026-0074, -0207, -0208).
- **Rejected:**
  - `tiny-keccak 2.0.2`: no release since 2020.
  - `aws-lc-rs`: no SHAKE API.

**AES-256-GCM-SIV: `aes-gcm-siv =0.12.1` with `aes =0.9.4`, `polyval =0.7.3`** (RustCrypto).
- **Why:**
  - It is the only pure-Rust option for every target.
  - It runs the RFC 8452 Appendix C.2 and C.3 vectors (`tests/aes256gcmsiv.rs`, `tests/ctr_wrap.rs`) and Wycheproof (`tests/data/wycheproof-256_{pass,fail}.blb`).
  - It enforces the RFC 8452 §6 limits (2^36 bytes), wipes the buffer on tag failure, and compares tags in constant time (`ctutils::CtEq`).
  - Software AES is fixsliced, with no lookup tables; ARMv8 AES and PMULL are detected at run time.
  - `no_std`; CI builds wasm32.
  - No advisories.
- **Caveats:**
  - README: "No security audits of this crate have ever been performed." The NCC Group review of 2020-02-13 (read first-hand) covered `aes-gcm`, the old `aes-soft`/`aesni` and `polyval`, found no vulnerability, and did not cover `aes-gcm-siv` or today's fixslice and ARMv8 backends.
  - The software POLYVAL fallback (BearSSL ctmul) is constant time only where the CPU multiply is. On wasm32 that depends on the engine (UNVERIFIED).
  - `aes 0.9.4` needs **Rust 1.89**. Owner question 6.
- **Rejected:** `aws-lc-rs` has `AES_256_GCM_SIV` but needs a C toolchain, has no `wasm32-unknown-unknown`, and bundles banned public-key code.

**Argon2id: `argon2 =0.6.0`** (RustCrypto).
- **Why:**
  - It is the only maintained, pure-Rust, `no_std` candidate that builds for wasm32.
  - It runs the RFC 9106 §5.3 Argon2id vector, with secret and associated data (`tests/kat.rs`).
  - No advisories.
- **Finding:** the `zeroize` feature wipes the initial hash and the final block, but `impl Drop for Blocks` (`argon2/src/block.rs:191`) frees the memory matrix **without wiping it** (read first-hand). The wrapper must call `hash_password_into_with_memory` with a buffer it owns and zeroise that buffer itself (E1.4, with a test).
- **Caveats:**
  - No audit.
  - Parallel lanes need the opt-in `parallel` feature (rayon); whether it gives real threads on wasm32 is UNVERIFIED.
  - Memory and time parameters are not chosen here; they are a security and UX trade-off for E0.9 and the owner.
- **Rejected:** `rust-argon2 3.0.0` (std only, no zeroise, 31 `unsafe` blocks, no RFC 9106 §5.3 vector); libsodium bindings (C toolchain; `sodiumoxide` unmaintained, RUSTSEC-2021-0137).

### Rules for every pinned crate

- The pin is exact, and `Cargo.lock` is committed. Any version change is a protected-path change and repeats this record's checks: advisories, changelog, CT tooling and vectors.
- `cargo audit` (RustSec) and `cargo deny` run in CI, with a licence allow-list of Apache-2.0, MIT, ISC, BSD-2/3-Clause, CC0-1.0, 0BSD, MIT-0 and Unlicense or public domain. Wiring these is for E0.2/E1.x; whether `cargo deny` itself is acceptable is part of owner question 1.
- Each wrapper in `zaru::kem`, `zaru::sig`, `zaru::aead` and `zaru::kdf` carries its own copy of the NIST or RFC vectors and Wycheproof where available, and does not rely on the upstream test suite.
- Our CI adds a CT harness (dudect or valgrind secret-poisoning) over our wrappers on x86_64 and aarch64, because no proposed crate runs CT tooling on aarch64 for the code paths mobile uses.

## What E1.x must benchmark (nothing measured yet)

On a mid-range Android phone, a recent iPhone, browser WASM (for M4) and the server target:

1. **SLH-DSA-SHAKE-256s signing time** on the server, and its spread. Log heads (E4.1) and the policy list are signed with it. Signing must keep up with the log-head rate, or heads are batched (plan-simplification §5, gate b). Measure single-thread and with any parallel hashing, both with the `keccak` software backend and with ARMv8 SHA-3 instructions. The 1.23 s figure above is the crate author's desktop number.
2. SLH-DSA-SHAKE-256s verification on each client platform (every client verifies log heads), plus keygen.
3. ML-KEM-1024 keygen, encapsulate and decapsulate, with libcrux on NEON and on the portable path (`LIBCRUX_DISABLE_SIMD128=1`). The cost of forcing portable feeds owner question 3.
4. Classic McEliece (the H4 choice) keygen, encapsulate and decapsulate, peak stack and peak heap, on each phone. Keygen time matters most; the 1 MB public key is also a transfer and storage cost.
5. The full hybrid KEM (E1.2), including the SHAKE256 combiner, end to end.
6. AES-256-GCM-SIV throughput at the vault size buckets (E1.4), with hardware AES and with the forced software backend (wasm32 has no hardware path).
7. SHAKE256 throughput for 512-bit outputs (D-005) and Merkle hashing rates.
8. Argon2id time and peak memory at the parameters E0.9 proposes, on the weakest supported phone and in WASM, including sequential lanes.
9. Binary-size growth of the iOS and Android FFI library and the WASM bundle for each crate.

## Owner questions (to raise as cards and in `docs/owner-queue.md`)

1. **Accept these libraries and dependencies?** (stop condition 1, new dependencies.) Options:
   - A. Accept the table as proposed (McEliece excluded).
   - B. Accept with the RustCrypto runners-up for ML-KEM and SLH-DSA. Their pro is the organisation behind them; their con is weaker SHAKE-256s vector coverage and a fresh run of ML-KEM timing fixes.
   - C. Ask for changes.

   Recommendation: A. It has the strongest first-hand evidence per primitive.
2. **No proposed crate has been audited.** Options:
   - A. Add the pinned crates to the external audit scope (H5, E10.2).
   - B. Fund a separate audit before M3 (stop condition 6).
   - C. Accept the risk with our own CT harness and vectors only.

   Recommendation: A, plus the CT harness above.
3. **libcrux NEON path unverified.** Options:
   - A. Force the verified portable path on iOS and Android (`LIBCRUX_DISABLE_SIMD128=1`) until NEON proofs land. Costs speed; benchmark 3 measures how much.
   - B. Accept NEON.

   Recommendation: A, since speed never overrides security (D-026).
4. **Classic McEliece**, after the consultant's H4-2 answer:
   - A. `classic-mceliece-rust`: pure Rust and easy builds, but no CT evidence and stale.
   - B. libmceliece: the designers' code with CT tests and proofs, but needs our own FFI cross-build.

   Parameter set: 6688128 recommended (reasons above). Recommendation: B, because CT evidence matters more than build ease. Final pick goes with the consultant.
5. **argon2 memory not wiped.** Accept the caller-owned-buffer workaround (recommended). Separately, should an upstream issue be drafted for the owner to file (outside contact, H11)?
6. **Rust 1.89 minimum,** forced by `aes 0.9.4`. Set the toolchain file (a protected path) to at least 1.89 in E1.4. Recommended.

## Consequences

- E1.2 (`zaru::kem`) can start on ML-KEM-1024 once questions 1 and 3 are answered. The McEliece half and the hybrid wait on H4-2 and question 4.
- E1.3 (`zaru::sig`) builds SLH-DSA only (HAG-67). The D-008 wording and the gates in plan-simplification §5 stay with their own tasks. ML-DSA-87 gets an algorithm id in E1.5 and no code.
- E1.4 uses `shake`, not `sha3`, for SHAKE256; wraps Argon2id with a caller-owned, zeroised buffer; and adds NIST CAVP SHAKE256 vectors.
- Every dependency here is pre-1.0 except `aes-gcm-siv`'s ecosystem crates, and most have one or few maintainers. Pinning exactly, committing the lock file and re-running this survey on every bump are the controls. A security fix upstream needs a fast, reviewed bump path (E0.2).
- No pinned crate brings RSA, elliptic-curve, pairing or JWT code. `aws-lc-rs` and `oqs` are excluded partly because they bundle such code. A `cargo deny` ban list can enforce this (E0.2).
- Open risks: no audits; no CT tooling on aarch64 upstream; the wasm32 constant-time multiply question for POLYVAL (UNVERIFIED); McEliece pending; the 6688128 vs 6960119 attack-cost split (UNVERIFIED).
