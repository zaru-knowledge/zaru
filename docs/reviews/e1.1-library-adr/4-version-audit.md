# Check 4: version audit of the ADR-0079 library choices (E1.1)

- **Branch:** `e1.1-version-audit`, from `agent/worker-zaru-e11-fix1` (3191d31).
- **Date:** 2026-12-09. **Scope:** the pinned graph of [ADR-0079](../../adr/0079-crypto-library-selection.md) as revised in `2-fix-report.md`. Recommendations only: the ADR and the owner queue are not edited.
- **Owner condition (card HAG-74):** all ten recommendations E1.1-1 to E1.1-10 approved, on condition that each package is the latest version, reliable, with no known vulnerability, and that each of the ten is valid and necessary.
- **"Latest"** follows rule E1.1-9 (approved, N = 14): the newest stable release published on or before **2026-11-25**, unless a newer release fixes a security bug.

## Verdict

**Not yet met as pinned.** No known vulnerability affects any pinned version, and every pick is still valid and necessary. But **11 of the 53 crates in the shipped graph are younger than 14 days**, so they break the approved E1.1-9 rule:

- the six `libcrux-*` crates (all published today, 2026-12-09);
- `getrandom 0.4.4`, `ctutils 0.4.9`, `hybrid-array 0.4.16`, `rand 0.10.5`;
- `block-buffer 0.12.2`, which is the one exception the rule allows: it fixes GHSA-5pq6-3fh2-3h7f.

A graph that meets every condition exists and was resolved and checked (section 1.3). It differs from the ADR in one direct pin, `libcrux-ml-kem 0.0.12`, and in five transitive lock entries. Two facts are new since the ADR was written, and both should be written into it: GHSA-5pq6-3fh2-3h7f (`block-buffer`, not yet in RustSec or OSV), and the `libcrux_disable_zeroization` cfg added in `libcrux-secrets 0.0.9`.

## Method (first-hand, 2026-12-09)

- **Graph.** A scratch Cargo project outside the repo pins exactly the ADR selection-table lines: `default-features = false`, the listed features, `classic-mceliece-rust` with `mceliece6688128` + `zeroize`, and `getrandom =0.4.4`. Toolchain: cargo 1.95.0. It was resolved with `cargo generate-lockfile` and `cargo tree -e normal,build --no-dedupe` for `aarch64-apple-ios`, `aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android`, `wasm32-unknown-unknown` and `x86_64-unknown-linux-gnu`, then checked with `cargo check --release` on the host, `aarch64-apple-ios`, `aarch64-linux-android` and `wasm32-unknown-unknown`.
- **Release data.** crates.io API (`/crates/<name>`, `/versions`, `/owners`) for all 102 crate names (113 name+version entries) in `Cargo.lock`.
- **Vulnerabilities.**
  - `cargo-audit 0.23.0` against a fresh clone of RustSec `advisory-db` (commit `94bf588e60c2`, 2026-12-09, 1,630 advisories).
  - OSV `querybatch`, ecosystem crates.io, for every entry in the lock file.
  - GitHub repository security advisories for every repository behind a shipped crate, read through the GitHub API.
- **Reliability.** For each repository: archived flag, last push, and a search of open issues for security, vulnerability, timing, constant-time, unsound and soundness. Also: each crate's owners, release dates and yanked flag; changelogs of every release younger than 14 days; and source diffs where a changelog was unclear.
- **Privacy.** No request carried the project name, its domain or the owner's details.

**Graph size correction.** The shipped graph is **53 crates**, 51 on armv7 and wasm32, where `cpufeatures` drops out. Of these, 52 are normal dependencies, `getrandom` included, and one, **`version_check 0.9.5`**, is a build dependency of `generic-array 0.14.7`. The ADR counts 51 + `getrandom` and leaves out `version_check`. That makes 6 build-time-only crates, not 5. `Cargo.lock` has 114 entries (113 from the registry, plus the scratch package), the same as the ADR's count.

## 1. Versions

### 1.1 Summary

| Group | Crates | Result |
|---|---|---|
| Direct picks | `fips205 0.5.0`, `shake 0.1.0`, `keccak 0.2.2`, `aes-gcm-siv 0.12.1`, `aes 0.9.4`, `polyval 0.7.3`, `argon2 0.6.0`, `classic-mceliece-rust 3.1.0` | **Latest**, and every one is at least 14 days old. Each is also the newest release of its crate, with no pre-release newer. |
| Direct, too new | `libcrux-ml-kem 0.0.13` (0 days), `getrandom 0.4.4` (2 days) | **Not allowed under E1.1-9.** The newest allowed releases are 0.0.12 (2026-11-19) and 0.4.3 (2026-06-17). |
| Transitive, too new | `libcrux-sha3 0.0.13`, `-intrinsics 0.0.11`, `-secrets 0.0.9`, `-traits 0.0.11`, `-platform 0.0.5` (all 0 days); `ctutils 0.4.9` (3 days); `hybrid-array 0.4.16` (0 days); `rand 0.10.5` (0 days) | **Not allowed.** The libcrux crates follow the ML-KEM pin. The other three take `cargo update --precise` to 0.4.8, 0.4.15 and 0.10.4. No security fix is lost (changelogs and diffs read). |
| Transitive, too new, security exception | `block-buffer 0.12.2` (2 days) | **Keep.** It fixes GHSA-5pq6-3fh2-3h7f (low; affects 0.11.0–0.12.1). |
| Transitive, older line | `keccak 0.1.6`, `sha3 0.10.9`, `sha2 0.10.9`, `digest 0.10.7`, `block-buffer 0.10.4`, `crypto-common 0.1.7`, `generic-array 0.14.7`, `cpufeatures 0.2.17`, `rand_core 0.6.4`, `rand 0.8.8`, `syn 2.0.119` | Each is the newest release of its line, held there by its parent: `fips205` and `classic-mceliece-rust` (both at their latest releases) and `zeroize_derive` (for `syn`). `generic-array` is held at exactly `=0.14.7` by `crypto-common 0.1.7`. They cannot move without changing a pick (E1.1-8). `fips205` HEAD (`8eba1259c5`, 2026-12-06) still asks for `sha3 0.10`, `sha2 0.10` and `rand_core 0.6`. |
| Everything else in the shipped graph | 23 crates | Latest, and at least 14 days old. |
| Lock-only (never compiled for any target) | 60 entries behind `cfg(hax)`, `cfg(valgrind_ct_test)` and other proof or test cfgs | Nine are younger than 14 days: `cc`, `find-msvc-tools`, `memchr`, `pin-project-lite`, `rustc-hash`, `serde`, `serde_core`, `serde_derive`, `serde_json`. They do not ship, but they sit in the committed `Cargo.lock`, which E1.1-9 should also cover (section 4, E1.1-9). |

### 1.2 libcrux 0.0.13 or 0.0.12

Under E1.1-9, `libcrux-ml-kem 0.0.13` and its five sibling crates are pinnable only from **2026-12-23**. The security exception does not cover it:

- **What 0.0.13 fixes.** Its fixes are all in the incremental API: the missing FIPS 203 §7.3 hash check, the coefficient-range check in `encapsulate2`, and panics that become errors. The selection table leaves the `incremental` feature off.
- **What 0.0.13 adds.** Zeroisation of private keys on drop and of intermediate values in key generation, encapsulation and decapsulation (#1667). This is hardening, with no advisory.
- **What 0.0.12 lacks.** `libcrux-ml-kem-0.0.12/src/types.rs` has no zeroising `Drop`. The ADR's `MlKemPrivateKey` zeroise `Drop` (`types.rs:142`) exists only in 0.0.13. A wrapper cannot wipe the intermediate values held inside the library.
- **Why this costs nothing today.** No ML-KEM code may be written before the consultant answers H4-2 (HAG-18, ADR Consequences), so nothing adds this dependency before 2026-12-23. **Recommendation:** keep 0.0.13 as the intended pin. Add it at E1.2 only once it is at least 14 days old (from 2026-12-23), and re-run this check then, because a newer libcrux may have shipped. If E1.2 had to start earlier, choosing 0.0.12 (no key wiping) over an exception for 0.0.13 would be a security trade-off for the owner, not for an agent.
- **New switch to block.** `libcrux-secrets 0.0.9` adds `--cfg libcrux_disable_zeroization`, which turns every libcrux zeroisation into a no-op (`src/zeroization.rs:30,93,111`). The ADR's "Pinned `RUSTFLAGS`" rule names `eurydice`, `hax` and `keccak_backend`. It should name this cfg too.

### 1.3 A graph that meets the rule, verified

This scratch variant resolves cleanly and passes `cargo check --release` on the host, `aarch64-apple-ios` and `aarch64-linux-android`: `libcrux-ml-kem =0.0.12` and `getrandom =0.4.3`, plus `cargo update --precise` for `ctutils 0.4.8`, `hybrid-array 0.4.15`, `block-buffer 0.12.1` and `rand 0.10.4`. `libcrux-ml-kem 0.0.12` brings `libcrux-sha3 0.0.12`, `-intrinsics 0.0.10`, `-secrets 0.0.8`, `-traits 0.0.10` and `-platform 0.0.4`.

- **Advisory scans.** cargo-audit and OSV find nothing in this variant except the lock-only RUSTSEC-2026-0173. But `block-buffer 0.12.1` is affected by GHSA-5pq6-3fh2-3h7f, which neither database lists yet, so the compliant graph keeps **`block-buffer 0.12.2`** under the security exception.
- **wasm32.** The `wasm32-unknown-unknown` check fails, with the pinned graph and with this one, only in `getrandom`: "The wasm32/64-unknown-unknown are not supported by default; you may need to enable the "wasm_js" crate feature". This is the M4 setup step the ADR's "Randomness" section already names. The switch is the `wasm_js` Cargo feature of `getrandom 0.4`.

### 1.4 Full table: shipped graph (53 crates)

"Required by" lists every package in `Cargo.lock` that depends on that version, lock-only packages included.

| Crate | Pinned (released) | Required by | Latest stable (released) | Latest ≥14 days old | Is it the latest? | Why not / action |
|---|---|---|---|---|---|---|
| `aead` | 0.6.1 (2026-06-17) | `aes-gcm-siv` | 0.6.1 (2026-06-17) | 0.6.1 (2026-06-17) | Yes |  |
| `aes` | 0.9.4 (2026-11-02) | direct | 0.9.4 (2026-11-02) | 0.9.4 (2026-11-02) | Yes |  |
| `aes-gcm-siv` | 0.12.1 (2026-08-21) | direct | 0.12.1 (2026-08-21) | 0.12.1 (2026-08-21) | Yes |  |
| `argon2` | 0.6.0 (2026-08-27) | direct | 0.6.0 (2026-08-27) | 0.6.0 (2026-08-27) | Yes |  |
| `base64ct` | 1.8.3 (2026-01-12) | `argon2`, `phc` | 1.8.3 (2026-01-12) | 1.8.3 (2026-01-12) | Yes |  |
| `blake2` | 0.11.0 (2026-08-26) | `argon2` | 0.11.0 (2026-08-26) | 0.11.0 (2026-08-26) | Yes |  |
| `block-buffer` | 0.10.4 (2023-03-09) | `digest` | 0.12.2 (2026-12-07) | 0.12.1 (2026-06-11) | No (older line) | Newest in its semver line; newer line 0.12.2 not accepted by digest. |
| `block-buffer` | 0.12.2 (2026-12-07) | `cipher`, `digest` | 0.12.2 (2026-12-07) | 0.12.1 (2026-06-11) | No (too new) | Keep: 0.12.2 fixes GHSA-5pq6-3fh2-3h7f (affects 0.11.0–0.12.1), so the E1.1-9 security exception applies. |
| `cfg-if` | 1.0.5 (2026-09-16) | `chacha20`, `getrandom`, `js-sys`, `keccak`, `libloading`, `sha2`, `wasm-bindgen` | 1.0.5 (2026-09-16) | 1.0.5 (2026-09-16) | Yes |  |
| `cipher` | 0.5.2 (2026-05-19) | `aes`, `aes-gcm-siv`, `ctr` | 0.5.2 (2026-05-19) | 0.5.2 (2026-05-19) | Yes |  |
| `classic-mceliece-rust` | 3.1.0 (2025-02-21) | direct | 3.1.0 (2025-02-21) | 3.1.0 (2025-02-21) | Yes |  |
| `cmov` | 0.5.4 (2026-05-28) | `ctutils` | 0.5.4 (2026-05-28) | 0.5.4 (2026-05-28) | Yes |  |
| `cpubits` | 0.1.1 (2026-04-28) | `aes`, `polyval` | 0.1.1 (2026-04-28) | 0.1.1 (2026-04-28) | Yes |  |
| `cpufeatures` | 0.2.17 (2025-01-25) | `keccak`, `sha2` | 0.3.1 (2026-08-26) | 0.3.1 (2026-08-26) | No (older line) | Newest in its semver line; newer line 0.3.1 not accepted by keccak, sha2. |
| `cpufeatures` | 0.3.1 (2026-08-26) | `aes`, `argon2`, `chacha20`, `keccak`, `polyval` | 0.3.1 (2026-08-26) | 0.3.1 (2026-08-26) | Yes |  |
| `crypto-common` | 0.1.7 (2025-11-12) | `digest` | 0.2.2 (2026-05-19) | 0.2.2 (2026-05-19) | No (older line) | Newest in its semver line; newer line 0.2.2 not accepted by digest. |
| `crypto-common` | 0.2.2 (2026-05-19) | `aead`, `cipher`, `digest`, `universal-hash` | 0.2.2 (2026-05-19) | 0.2.2 (2026-05-19) | Yes |  |
| `ctr` | 0.10.1 (2026-05-20) | `aes-gcm-siv` | 0.10.1 (2026-05-20) | 0.10.1 (2026-05-20) | Yes |  |
| `ctutils` | 0.4.9 (2026-12-06) | `aes-gcm-siv`, `digest`, `phc`, `universal-hash` | 0.4.9 (2026-12-06) | 0.4.8 (2026-11-02) | No (too new) | Released 2026-12-06 (3 days). Use 0.4.8 (still ≥0.4.4, so RUSTSEC-2026-0385 stays fixed). 0.4.9 fixes an index overflow in `CtLookup`, which no crate in this graph calls (grep). |
| `digest` | 0.10.7 (2023-05-19) | `sha2`, `sha3` | 0.11.3 (2026-05-03) | 0.11.3 (2026-05-03) | No (older line) | Newest in its semver line; newer line 0.11.3 not accepted by sha2, sha3. |
| `digest` | 0.11.3 (2026-05-03) | `blake2`, `shake` | 0.11.3 (2026-05-03) | 0.11.3 (2026-05-03) | Yes |  |
| `fips205` | 0.5.0 (2026-10-23) | direct | 0.5.0 (2026-10-23) | 0.5.0 (2026-10-23) | Yes |  |
| `generic-array` | 0.14.7 (2023-03-28) | `block-buffer`, `crypto-common` | 1.4.5 (2026-08-13) | 1.4.5 (2026-08-13) | No (older line) | Exact `=0.14.7` required by `crypto-common 0.1.7`; 0.14.8/0.14.9 not allowed. Newer line 1.x not accepted by the 0.10 RustCrypto stack. |
| `getrandom` | 0.4.4 (2026-12-07) | direct | 0.4.4 (2026-12-07) | 0.4.3 (2026-06-17) | No (too new) | Released 2026-12-07 (2 days). Use 0.4.3. 0.4.4 changes nothing on iOS, Android or wasm32 that is a security fix (CHANGELOG: NuttX/QNX support, macOS RNG call, wasi_p1 errors). |
| `hybrid-array` | 0.4.16 (2026-12-09) | `block-buffer`, `crypto-common`, `inout` | 0.4.16 (2026-12-09) | 0.4.15 (2026-09-08) | No (too new) | Released today. Use 0.4.15. 0.4.16 adds LMS sizes and a `const fn`; no fix. |
| `inout` | 0.2.6 (2026-11-07) | `aead`, `cipher` | 0.2.6 (2026-11-07) | 0.2.6 (2026-11-07) | Yes |  |
| `keccak` | 0.1.6 (2026-02-13) | `sha3` | 0.2.2 (2026-08-21) | 0.2.2 (2026-08-21) | No (older line) | Newest in its semver line; newer line 0.2.2 not accepted by sha3. |
| `keccak` | 0.2.2 (2026-08-21) | direct | 0.2.2 (2026-08-21) | 0.2.2 (2026-08-21) | Yes |  |
| `libc` | 0.2.191 (2026-10-16) | `clang-sys`, `cpufeatures`, `getrandom`, `libcrux-platform` | 0.2.191 (2026-10-16) | 0.2.191 (2026-10-16) | Yes |  |
| `libcrux-intrinsics` | 0.0.11 (2026-12-09) | `libcrux-ml-kem`, `libcrux-sha3` | 0.0.11 (2026-12-09) | 0.0.10 (2026-11-19) | No (too new) | Follows `libcrux-ml-kem`: 0.0.12 resolves to 0.0.10. |
| `libcrux-ml-kem` | 0.0.13 (2026-12-09) | direct | 0.0.13 (2026-12-09) | 0.0.12 (2026-11-19) | No (too new) | Too new (0 days). Eligible 2026-12-23. 0.0.12 lacks private-key zeroisation; see E1.1-9 below. |
| `libcrux-platform` | 0.0.5 (2026-12-09) | `libcrux-ml-kem` | 0.0.5 (2026-12-09) | 0.0.4 (2026-10-07) | No (too new) | Follows `libcrux-ml-kem`: 0.0.12 resolves to 0.0.4. |
| `libcrux-secrets` | 0.0.9 (2026-12-09) | `libcrux-intrinsics`, `libcrux-ml-kem`, `libcrux-sha3`, `libcrux-traits` | 0.0.9 (2026-12-09) | 0.0.8 (2026-11-19) | No (too new) | Follows `libcrux-ml-kem`: 0.0.12 resolves to 0.0.8. 0.0.9 adds the zeroisation code and a new `--cfg libcrux_disable_zeroization` switch. |
| `libcrux-sha3` | 0.0.13 (2026-12-09) | `libcrux-ml-kem` | 0.0.13 (2026-12-09) | 0.0.12 (2026-11-19) | No (too new) | Follows the `libcrux-ml-kem` choice: 0.0.12 resolves to `libcrux-sha3 0.0.12` (2026-11-19). |
| `libcrux-traits` | 0.0.11 (2026-12-09) | `libcrux-ml-kem`, `libcrux-sha3` | 0.0.11 (2026-12-09) | 0.0.10 (2026-11-19) | No (too new) | Follows `libcrux-ml-kem`: 0.0.12 resolves to 0.0.10. |
| `polyval` | 0.7.3 (2026-07-17) | direct | 0.7.3 (2026-07-17) | 0.7.3 (2026-07-17) | Yes |  |
| `proc-macro2` | 1.0.107 (2026-07-19) | `bindgen`, `hax-lib-macros`, `hax-lib-macros-types`, `prettyplease`, `proc-macro-error-attr2`, `proc-macro-error2`, `quote`, `serde_derive`, `syn`, `wasm-bindgen-macro-support`, `zeroize_derive` | 1.0.107 (2026-07-19) | 1.0.107 (2026-07-19) | Yes |  |
| `quote` | 1.0.47 (2026-07-19) | `bindgen`, `hax-lib-macros`, `hax-lib-macros-types`, `proc-macro-error-attr2`, `proc-macro-error2`, `serde_derive`, `syn`, `wasm-bindgen-macro`, `wasm-bindgen-macro-support`, `zeroize_derive` | 1.0.47 (2026-07-19) | 1.0.47 (2026-07-19) | Yes |  |
| `rand` | 0.10.5 (2026-12-09) | `core-models`, `libcrux-traits` | 0.10.5 (2026-12-09) | 0.10.4 (2026-11-15) | No (too new) | Released today. Use 0.10.4 (still ≥0.10.1, RUSTSEC-2026-0097 fixed). 0.10.5 fixes `WeightedIndex` and `sample_weighted` panics; only the traits are used here. |
| `rand` | 0.8.8 (2026-08-25) | `classic-mceliece-rust` | 0.10.5 (2026-12-09) | 0.10.4 (2026-11-15) | No (older line) | Newest in its semver line; newer line 0.10.5 not accepted by classic-mceliece-rust. |
| `rand_core` | 0.10.1 (2026-04-13) | `chacha20`, `getrandom`, `rand` | 0.10.1 (2026-04-13) | 0.10.1 (2026-04-13) | Yes |  |
| `rand_core` | 0.6.4 (2022-09-15) | `fips205`, `rand` | 0.10.1 (2026-04-13) | 0.10.1 (2026-04-13) | No (older line) | Newest in its semver line; newer line 0.10.1 not accepted by fips205, rand. |
| `sha2` | 0.10.9 (2025-04-30) | `fips205` | 0.11.3 (2026-11-30) | 0.11.1 (2026-10-12) | No (older line) | Newest in its semver line; newer line 0.11.3 not accepted by fips205. |
| `sha3` | 0.10.9 (2026-04-19) | `classic-mceliece-rust`, `fips205` | 0.12.0 (2026-05-15) | 0.12.0 (2026-05-15) | No (older line) | Newest in its semver line; newer line 0.12.0 not accepted by classic-mceliece-rust, fips205. |
| `shake` | 0.1.0 (2026-05-15) | direct | 0.1.0 (2026-05-15) | 0.1.0 (2026-05-15) | Yes |  |
| `sponge-cursor` | 0.1.0 (2026-05-08) | `shake` | 0.1.0 (2026-05-08) | 0.1.0 (2026-05-08) | Yes |  |
| `syn` | 2.0.119 (2026-07-15) | `hax-lib-macros`, `proc-macro-error2`, `zeroize_derive` | 3.0.10 (2026-11-09) | 3.0.10 (2026-11-09) | No (older line) | Newest in its semver line; newer line 3.0.10 not accepted by hax-lib-macros, proc-macro-error2, zeroize_derive. |
| `typenum` | 1.20.1 (2026-05-29) | `crypto-common`, `generic-array`, `hybrid-array` | 1.20.1 (2026-05-29) | 1.20.1 (2026-05-29) | Yes |  |
| `unicode-ident` | 1.0.27 (2026-10-12) | `proc-macro2`, `syn`, `wasm-bindgen-shared` | 1.0.27 (2026-10-12) | 1.0.27 (2026-10-12) | Yes |  |
| `universal-hash` | 0.6.1 (2026-02-27) | `polyval` | 0.6.1 (2026-02-27) | 0.6.1 (2026-02-27) | Yes |  |
| `version_check` | 0.9.5 (2024-07-25) | `generic-array` | 0.9.5 (2024-07-25) | 0.9.5 (2024-07-25) | Yes |  |
| `zeroize` | 1.9.2 (2026-11-17) | `aes-gcm-siv`, `argon2`, `block-buffer`, `classic-mceliece-rust`, `digest`, `fips205`, `sha3`, `sponge-cursor` | 1.9.2 (2026-11-17) | 1.9.2 (2026-11-17) | Yes |  |
| `zeroize_derive` | 1.5.0 (2026-06-12) | `zeroize` | 1.5.0 (2026-06-12) | 1.5.0 (2026-06-12) | Yes |  |

### 1.5 Full table: lock-only entries (60, never compiled for any shipped target)

These come in through `cfg(hax)` (`hax-lib*`, `core-models`, `serde*`, `uuid`, `proc-macro-error*`), `cfg(valgrind_ct_test)` (`crabgrind` → `cc`, `bindgen`, `clang-sys`, `libloading`, `regex*`, `nom` …) and wasm or UEFI cfgs that the selected features never turn on (`wasm-bindgen*`, `js-sys`, `r-efi`). No yanked version is in the lock file. Some crates have yanked intermediate releases, which is why the "≥14 days" column skips back: `pin-project-lite` 0.2.7–0.2.18 and `serde` 1.0.229 are yanked on crates.io.

| Crate | Pinned (released) | Required by | Latest stable (released) | Latest ≥14 days old | Is it the latest? | Why not / action |
|---|---|---|---|---|---|---|
| `aho-corasick` | 1.1.5 (2026-08-03) | `regex`, `regex-automata` | 1.1.5 (2026-08-03) | 1.1.5 (2026-08-03) | Yes |  |
| `autocfg` | 1.5.1 (2026-05-22) | `num-traits` | 1.5.1 (2026-05-22) | 1.5.1 (2026-05-22) | Yes |  |
| `bindgen` | 0.73.2 (2026-09-08) | `crabgrind` | 0.73.2 (2026-09-08) | 0.73.2 (2026-09-08) | Yes |  |
| `bitflags` | 2.13.2 (2026-09-10) | `bindgen` | 2.13.2 (2026-09-10) | 2.13.2 (2026-09-10) | Yes |  |
| `bumpalo` | 3.20.4 (2026-11-13) | `wasm-bindgen-macro-support` | 3.20.4 (2026-11-13) | 3.20.4 (2026-11-13) | Yes |  |
| `cc` | 1.13.0 (2026-12-04) | `crabgrind` | 1.13.0 (2026-12-04) | 1.11.3 (2026-11-20) | No (too new) | Released 2026-12-04 (5 days). Newest ≥14 days: 1.11.3. Lock to it with `cargo update --precise`, no security fix in between. |
| `cexpr` | 0.6.0 (2021-10-11) | `bindgen` | 0.6.0 (2021-10-11) | 0.6.0 (2021-10-11) | Yes |  |
| `chacha20` | 0.10.2 (2026-08-27) | `rand` | 0.10.2 (2026-08-27) | 0.10.2 (2026-08-27) | Yes |  |
| `clang-sys` | 1.9.1 (2026-07-29) | `bindgen` | 1.9.1 (2026-07-29) | 1.9.1 (2026-07-29) | Yes |  |
| `core-models` | 0.0.7 (2026-07-15) | `libcrux-intrinsics` | 0.0.7 (2026-07-15) | 0.0.7 (2026-07-15) | Yes |  |
| `crabgrind` | 0.4.0 (2026-10-01) | `libcrux-secrets` | 0.6.0 (2026-11-12) | 0.6.0 (2026-11-12) | No (older line) | Newest in its semver line; newer line 0.6.0 not accepted by libcrux-secrets. |
| `find-msvc-tools` | 0.1.17 (2026-12-04) | `cc` | 0.1.17 (2026-12-04) | 0.1.15 (2026-10-19) | No (too new) | Released 2026-12-04 (5 days). Newest ≥14 days: 0.1.15. Lock to it with `cargo update --precise`, no security fix in between. |
| `futures-core` | 0.3.34 (2026-08-11) | `futures-util` | 0.3.34 (2026-08-11) | 0.3.34 (2026-08-11) | Yes |  |
| `futures-task` | 0.3.34 (2026-08-11) | `futures-util` | 0.3.34 (2026-08-11) | 0.3.34 (2026-08-11) | Yes |  |
| `futures-util` | 0.3.34 (2026-08-11) | `js-sys` | 0.3.34 (2026-08-11) | 0.3.34 (2026-08-11) | Yes |  |
| `glob` | 0.3.4 (2026-07-21) | `clang-sys` | 0.3.4 (2026-07-21) | 0.3.4 (2026-07-21) | Yes |  |
| `hax-lib` | 0.3.7 (2026-05-20) | `core-models` | 0.5.0 (2026-11-09) | 0.5.0 (2026-11-09) | No (older line) | Newest in its semver line; newer line 0.5.0 not accepted by core-models. |
| `hax-lib` | 0.4.2 (2026-10-01) | `libcrux-intrinsics`, `libcrux-ml-kem`, `libcrux-secrets`, `libcrux-sha3` | 0.5.0 (2026-11-09) | 0.5.0 (2026-11-09) | No (older line) | Newest in its semver line; newer line 0.5.0 not accepted by libcrux-intrinsics, libcrux-ml-kem, libcrux-secrets, libcrux-sha3. |
| `hax-lib-macros` | 0.3.7 (2026-05-20) | `hax-lib` | 0.5.0 (2026-11-09) | 0.5.0 (2026-11-09) | No (older line) | Newest in its semver line; newer line 0.5.0 not accepted by hax-lib. |
| `hax-lib-macros` | 0.4.2 (2026-10-01) | `hax-lib` | 0.5.0 (2026-11-09) | 0.5.0 (2026-11-09) | No (older line) | Newest in its semver line; newer line 0.5.0 not accepted by hax-lib. |
| `hax-lib-macros-types` | 0.3.7 (2026-05-20) | `hax-lib-macros` | 0.5.0 (2026-11-09) | 0.5.0 (2026-11-09) | No (older line) | Newest in its semver line; newer line 0.5.0 not accepted by hax-lib-macros. |
| `hax-lib-macros-types` | 0.4.2 (2026-10-01) | `hax-lib-macros` | 0.5.0 (2026-11-09) | 0.5.0 (2026-11-09) | No (older line) | Newest in its semver line; newer line 0.5.0 not accepted by hax-lib-macros. |
| `itoa` | 1.0.19 (2026-11-09) | `serde_json` | 1.0.19 (2026-11-09) | 1.0.19 (2026-11-09) | Yes |  |
| `js-sys` | 0.3.107 (2026-10-30) | `uuid` | 0.3.107 (2026-10-30) | 0.3.107 (2026-10-30) | Yes |  |
| `libloading` | 0.8.9 (2025-09-21) | `clang-sys` | 0.9.1 (2026-11-13) | 0.9.1 (2026-11-13) | No (older line) | Newest in its semver line; newer line 0.9.1 not accepted by clang-sys. |
| `log` | 0.4.35 (2026-10-30) | `bindgen` | 0.4.35 (2026-10-30) | 0.4.35 (2026-10-30) | Yes |  |
| `memchr` | 2.8.4 (2026-12-06) | `aho-corasick`, `nom`, `regex`, `regex-automata`, `serde_json` | 2.8.4 (2026-12-06) | 2.8.3 (2026-07-08) | No (too new) | Released 2026-12-06 (3 days). Newest ≥14 days: 2.8.3. Lock to it with `cargo update --precise`, no security fix in between. |
| `minimal-lexical` | 0.2.1 (2021-10-04) | `nom` | 0.2.1 (2021-10-04) | 0.2.1 (2021-10-04) | Yes |  |
| `nom` | 7.1.3 (2023-01-15) | `cexpr` | 8.0.0 (2025-01-26) | 8.0.0 (2025-01-26) | No (older line) | Newest in its semver line; newer line 8.0.0 not accepted by cexpr. |
| `num-bigint` | 0.4.8 (2026-07-05) | `hax-lib` | 0.5.1 (2026-07-05) | 0.5.1 (2026-07-05) | No (older line) | Newest in its semver line; newer line 0.5.1 not accepted by hax-lib. |
| `num-integer` | 0.1.47 (2026-08-12) | `num-bigint` | 0.1.47 (2026-08-12) | 0.1.47 (2026-08-12) | Yes |  |
| `num-traits` | 0.2.19 (2024-05-03) | `hax-lib`, `num-bigint`, `num-integer` | 0.2.19 (2024-05-03) | 0.2.19 (2024-05-03) | Yes |  |
| `password-hash` | 0.6.1 (2026-04-08) | `argon2` | 0.6.1 (2026-04-08) | 0.6.1 (2026-04-08) | Yes |  |
| `pastey` | 0.2.3 (2026-05-20) | `core-models` | 0.2.3 (2026-05-20) | 0.2.3 (2026-05-20) | Yes |  |
| `phc` | 0.6.1 (2026-03-09) | `password-hash` | 0.6.1 (2026-03-09) | 0.6.1 (2026-03-09) | Yes |  |
| `pin-project-lite` | 0.2.19 (2026-12-02) | `futures-util` | 0.2.19 (2026-12-02) | 0.2.6 (2021-03-04) | No (too new) | Released 2026-12-02 (7 days). Newest ≥14 days: 0.2.6. Lock to it with `cargo update --precise`, no security fix in between. |
| `pkg-config` | 0.3.34 (2026-08-14) | `crabgrind` | 0.3.34 (2026-08-14) | 0.3.34 (2026-08-14) | Yes |  |
| `prettyplease` | 0.3.0 (2026-07-18) | `bindgen` | 0.3.0 (2026-07-18) | 0.3.0 (2026-07-18) | Yes |  |
| `proc-macro-error-attr2` | 2.0.0 (2024-09-05) | `proc-macro-error2` | 2.0.0 (2024-09-05) | 2.0.0 (2024-09-05) | Yes |  |
| `proc-macro-error2` | 2.0.1 (2024-09-06) | `hax-lib-macros` | 2.0.1 (2024-09-06) | 2.0.1 (2024-09-06) | Yes |  |
| `r-efi` | 7.2.0 (2026-11-13) | `getrandom` | 7.2.0 (2026-11-13) | 7.2.0 (2026-11-13) | Yes |  |
| `regex` | 1.13.2 (2026-11-18) | `bindgen` | 1.13.2 (2026-11-18) | 1.13.2 (2026-11-18) | Yes |  |
| `regex-automata` | 0.4.19 (2026-11-18) | `regex` | 0.4.19 (2026-11-18) | 0.4.19 (2026-11-18) | Yes |  |
| `regex-syntax` | 0.8.12 (2026-11-18) | `regex`, `regex-automata` | 0.8.12 (2026-11-18) | 0.8.12 (2026-11-18) | Yes |  |
| `rustc-hash` | 2.1.4 (2026-12-04) | `bindgen` | 2.1.4 (2026-12-04) | 2.1.3 (2026-07-02) | No (too new) | Released 2026-12-04 (5 days). Newest ≥14 days: 2.1.3. Lock to it with `cargo update --precise`, no security fix in between. |
| `rustversion` | 1.0.23 (2026-07-07) | `crabgrind`, `wasm-bindgen` | 1.0.23 (2026-07-07) | 1.0.23 (2026-07-07) | Yes |  |
| `serde` | 1.0.230 (2026-12-08) | `hax-lib-macros-types`, `serde_json` | 1.0.230 (2026-12-08) | 1.0.228 (2025-09-27) | No (too new) | Released 2026-12-08 (1 days). Newest ≥14 days: 1.0.228. Lock to it with `cargo update --precise`, no security fix in between. |
| `serde_core` | 1.0.230 (2026-12-08) | `serde`, `serde_json` | 1.0.230 (2026-12-08) | 1.0.228 (2025-09-27) | No (too new) | Released 2026-12-08 (1 days). Newest ≥14 days: 1.0.228. Lock to it with `cargo update --precise`, no security fix in between. |
| `serde_derive` | 1.0.230 (2026-12-08) | `serde`, `serde_core` | 1.0.230 (2026-12-08) | 1.0.228 (2025-09-27) | No (too new) | Released 2026-12-08 (1 days). Newest ≥14 days: 1.0.228. Lock to it with `cargo update --precise`, no security fix in between. |
| `serde_json` | 1.0.157 (2026-12-07) | `hax-lib-macros-types` | 1.0.157 (2026-12-07) | 1.0.154 (2026-10-11) | No (too new) | Released 2026-12-07 (2 days). Newest ≥14 days: 1.0.154. Lock to it with `cargo update --precise`, no security fix in between. |
| `shlex` | 2.0.1 (2026-05-17) | `bindgen`, `cc` | 2.0.1 (2026-05-17) | 2.0.1 (2026-05-17) | Yes |  |
| `slab` | 0.4.12 (2026-01-31) | `futures-util` | 0.4.12 (2026-01-31) | 0.4.12 (2026-01-31) | Yes |  |
| `syn` | 3.0.10 (2026-11-09) | `bindgen`, `prettyplease`, `serde_derive`, `wasm-bindgen-macro-support` | 3.0.10 (2026-11-09) | 3.0.10 (2026-11-09) | Yes |  |
| `uuid` | 1.29.3 (2026-11-17) | `hax-lib-macros-types` | 1.29.3 (2026-11-17) | 1.29.3 (2026-11-17) | Yes |  |
| `wasm-bindgen` | 0.2.130 (2026-10-30) | `js-sys`, `uuid` | 0.2.130 (2026-10-30) | 0.2.130 (2026-10-30) | Yes |  |
| `wasm-bindgen-macro` | 0.2.130 (2026-10-30) | `wasm-bindgen` | 0.2.130 (2026-10-30) | 0.2.130 (2026-10-30) | Yes |  |
| `wasm-bindgen-macro-support` | 0.2.130 (2026-10-30) | `wasm-bindgen-macro` | 0.2.130 (2026-10-30) | 0.2.130 (2026-10-30) | Yes |  |
| `wasm-bindgen-shared` | 0.2.130 (2026-10-30) | `wasm-bindgen`, `wasm-bindgen-macro-support` | 0.2.130 (2026-10-30) | 0.2.130 (2026-10-30) | Yes |  |
| `windows-link` | 0.2.1 (2025-10-06) | `libloading` | 0.101.0 (2026-11-30) | 0.100.0 (2026-09-03) | No (older line) | Newest in its semver line; newer line 0.101.0 not accepted by libloading. |
| `zmij` | 1.0.23 (2026-07-13) | `serde_json` | 1.0.23 (2026-07-13) | 1.0.23 (2026-07-13) | Yes |  |

## 2. Known vulnerabilities

| Source | Run | Result for the pinned graph |
|---|---|---|
| **cargo-audit 0.23.0** (RustSec) | `cargo audit --db <advisory-db 94bf588e60c2, 2026-12-09> --no-fetch` on the 114-entry `Cargo.lock` | **0 vulnerabilities.** 1 warning: RUSTSEC-2026-0173, `proc-macro-error2 2.0.1` unmaintained, lock-only (`cfg(hax)`), never compiled. cargo-audit's own yanked check could not reach the crates.io index from the sandbox. Yanked status was read from the crates.io API instead: none of the 113 entries is yanked. |
| **OSV** | `POST /v1/querybatch`, 113 queries (every name and version in the lock file) | **1 hit:** `proc-macro-error2 2.0.1` → RUSTSEC-2026-0173 (same as above). Nothing else. |
| **GitHub repository advisories** | `GET /repos/<repo>/security-advisories` for all 27 repositories behind shipped crates (plus rust-random/rand_core) | **1 advisory affects a crate family in the graph, and the pinned version is already fixed:** GHSA-5pq6-3fh2-3h7f (RustCrypto/utils, low, published 2026-12-07). `block-buffer` ≥0.11.0, ≤0.12.1: the safe `<Eager as Sealed>::get_pos` can read an uninitialised byte when another crate calls it on a block it never initialised. Fixed in `block-buffer 0.12.2`, which is pinned. `block-buffer 0.10.4` is outside the range. **This advisory is in neither RustSec nor OSV yet**, so a CI that runs only cargo-audit would not catch a downgrade to 0.12.1. Others read and found not to affect pinned versions: GHSA-qwgh-2vcv-g2f7 (`block-buffer` <0.12.1), GHSA-2943-gp7x-qg39 (`inout` ≤0.2.5), GHSA-3rjw-m598-pq24 and GHSA-2gqc-6j2q-83qp (`cmov`), GHSA-3wc7-wpgp-g7qq (`sha2 =0.11.2` only), GHSA-435g-fcv3-8j26 (libcrux ECDH/Ed25519, not in graph). |

Every advisory in the ADR's "Advisories" table was re-checked against RustSec: each is patched at the pinned version. One wording slip: RUSTSEC-2026-0074 is patched from `libcrux-sha3 0.0.8`, not 0.0.10. Only -0207 and -0208 need 0.0.10. The pin satisfies all three either way.

**Recommendation.** Add GHSA-5pq6-3fh2-3h7f to the ADR's Advisories table. In E0.2, also scan GitHub advisories, not only RustSec. OSV did not have this GHSA either on 2026-12-09.

## 3. Reliability (shipped graph)

No shipped crate is yanked, and none has a RustSec "unmaintained" advisory. Points to weigh:

- **Single owner on crates.io.** `fips205` (`integritychain`, the only signature library; 0 open issues, last push 2026-12-06), plus `typenum`, `libc`, `cfg-if`, the dtolnay build-time crates and `version_check`. Every RustCrypto crate has a person plus a GitHub team. libcrux has `franziskuskiefer` plus team `github:celabshq:crates`, and `jschneider-bensch` published every libcrux release.
- **Archived repository.** `rust-lang/cfg-if` is archived (read-only). The crate is a `macro_rules!` macro with no `unsafe`, and 1.0.5 came out on 2026-09-16. It is reached through `sha2`, `keccak` and `getrandom`. Low risk, but there will be no upstream fixes.
- **Stale releases.** `classic-mceliece-rust 3.1.0` (2025-02-21): the repository was pushed 2026-12-01, but there has been no release for 21 months. `version_check 0.9.5` (2024-07-25) is build-time only.
- **Open issues that matter.**
  - RustCrypto/password-hashes #957 (opened 2026-11-25 by a third party, open) reports exactly the ADR's `argon2` finding: blocks freed without wiping, even with `zeroize`.
  - #940 (open) asks about an independent audit of `argon2 0.6.0`. No audit exists.
  - libcrux #1643 asks about the erasure guarantees of the incremental API, which is not used here.
  - libcrux #1442 asks for constant-time testing with valgrind.
- Publishing: most RustCrypto releases since 2026 show no `published_by` user on crates.io, which fits trusted publishing from CI (UNVERIFIED, as in red-team check 1).

| Crate (pinned) | crates.io owners (count) | Newest release of crate | Repo | Yanked? | Unmaintained? | Open security issues / advisories |
|---|---|---|---|---|---|---|
| `aead` 0.6.1 | 2: newpavlov,github:rustcrypto:traits | 2026-06-17 | RustCrypto/traits | no | no | none open security issue |
| `aes` 0.9.4 | 2: newpavlov,github:rustcrypto:block-ciphers | 2026-11-02 | RustCrypto/block-ciphers | no | no | none open (#548 is a feature idea) |
| `aes-gcm-siv` 0.12.1 | 2: tarcieri,github:rustcrypto:aeads | 2026-08-21 | RustCrypto/AEADs | no | no | none open; repo GHSAs only for other crates (aes-gcm, ascon-aead) |
| `argon2` 0.6.0 | 2: newpavlov,github:rustcrypto:kdfs | 2026-08-27 | RustCrypto/password-hashes | no | no | #957 open: argon2 0.6.0 frees memory blocks without wiping (same as ADR finding, E1.1-5); #940 open: audit-scope question |
| `base64ct` 1.8.3 | 2: tarcieri,github:rustcrypto:formats | 2026-01-12 | RustCrypto/formats | no | no | none for base64ct (GHSA-hx59-ghm8-pvc8 is x509-cert) |
| `blake2` 0.11.0 | 2: newpavlov,github:rustcrypto:hashes | 2026-08-26 | RustCrypto/hashes | no | no | none open; GHSA-3wc7-wpgp-g7qq affects only sha2 =0.11.2 (not 0.10.9) |
| `block-buffer` 0.10.4 | 2: newpavlov,github:rustcrypto:utils | 2026-12-07 | RustCrypto/utils | no | no | GHSA-5pq6-3fh2-3h7f and GHSA-qwgh-2vcv-g2f7 affect ≥0.11.0 only; 0.10.4 not affected |
| `block-buffer` 0.12.2 | 2: newpavlov,github:rustcrypto:utils | 2026-12-07 | RustCrypto/utils | no | no | GHSA-5pq6-3fh2-3h7f (low) affects 0.11.0–0.12.1; **fixed in 0.12.2**; not yet in RustSec or OSV |
| `cfg-if` 1.0.5 | 1: rust-lang-owner | 2026-09-16 | rust-lang/cfg-if | no | no | **repo archived** (read-only); crate 1.0.5 released 2026-09-16; macro-only, no unsafe |
| `cipher` 0.5.2 | 2: newpavlov,github:rustcrypto:traits | 2026-05-19 | RustCrypto/traits | no | no | none open security issue |
| `classic-mceliece-rust` 3.1.0 | 2: Colfenor,meisterluk | 2025-02-21 | Colfenor/classic-mceliece-rust | no | no | none; 4 open issues, none security; last push 2026-12-01, last release 2025-02-21 |
| `cmov` 0.5.4 | 2: tarcieri,github:rustcrypto:utils | 2026-05-28 | RustCrypto/utils | no | no | GHSA-2gqc-6j2q-83qp / RUSTSEC-2026-0003 (≤0.4.3) and GHSA-3rjw-m598-pq24 (<0.5.4); both fixed at 0.5.4 |
| `cpubits` 0.1.1 | 2: tarcieri,github:rustcrypto:utils | 2026-04-28 | RustCrypto/utils | no | no | none |
| `cpufeatures` 0.2.17 | 2: tarcieri,github:rustcrypto:utils | 2026-08-26 | RustCrypto/utils | no | no | none |
| `cpufeatures` 0.3.1 | 2: tarcieri,github:rustcrypto:utils | 2026-08-26 | RustCrypto/utils | no | no | none |
| `crypto-common` 0.1.7 | 2: newpavlov,github:rustcrypto:traits | 2026-05-19 | RustCrypto/traits | no | no | none open security issue |
| `crypto-common` 0.2.2 | 2: newpavlov,github:rustcrypto:traits | 2026-05-19 | RustCrypto/traits | no | no | none open security issue |
| `ctr` 0.10.1 | 2: newpavlov,github:rustcrypto:stream-ciphers | 2026-05-20 | RustCrypto/block-modes | no | no | none |
| `ctutils` 0.4.9 | 2: tarcieri,github:rustcrypto:utils | 2026-12-06 | RustCrypto/utils | no | no | none |
| `digest` 0.10.7 | 2: newpavlov,github:rustcrypto:traits | 2026-05-03 | RustCrypto/traits | no | no | none open security issue |
| `digest` 0.11.3 | 2: newpavlov,github:rustcrypto:traits | 2026-05-03 | RustCrypto/traits | no | no | none open security issue |
| `fips205` 0.5.0 | 1: integritychain | 2026-10-23 | integritychain/fips205 | no | no | 0 open issues, no GHSA |
| `generic-array` 0.14.7 | 2: fizyk20,novacrazy | 2026-08-13 | fizyk20/generic-array | no | no | #170 open: unsound Clone, in the 1.x line only (not 0.14.7) |
| `getrandom` 0.4.4 | 2: dhardy,github:rust-random:maintainers | 2026-12-07 | rust-random/getrandom | no | no | none |
| `hybrid-array` 0.4.16 | 2: tarcieri,github:rustcrypto:utils | 2026-12-09 | RustCrypto/hybrid-array | no | no | none |
| `inout` 0.2.6 | 2: newpavlov,github:rustcrypto:utils | 2026-11-07 | RustCrypto/utils | no | no | GHSA-2943-gp7x-qg39 (low) affects ≤0.2.5; fixed in 0.2.6 |
| `keccak` 0.1.6 | 2: newpavlov,github:rustcrypto:hashes | 2026-08-21 | RustCrypto/sponges | no | no | none |
| `keccak` 0.2.2 | 2: newpavlov,github:rustcrypto:hashes | 2026-08-21 | RustCrypto/sponges | no | no | none |
| `libc` 0.2.191 | 1: rust-lang-owner | 2026-10-16 | rust-lang/libc | no | no | #5187 and others: soundness of union PartialEq / CMSG helpers; not in the getrandom path |
| `libcrux-intrinsics` 0.0.11 | 2: franziskuskiefer,github:celabshq:crates | 2026-12-09 | celabshq/libcrux | no | no | none against ML-KEM; GHSA-435g-fcv3-8j26 is ecdh/ed25519/psq. Open: #1442 CT testing, #1643 incremental-API erasure question, #1630 AES/PMULL detection on aarch64 (not used by ML-KEM) |
| `libcrux-ml-kem` 0.0.13 | 2: franziskuskiefer,github:celabshq:crates | 2026-12-09 | celabshq/libcrux | no | no | none against ML-KEM; GHSA-435g-fcv3-8j26 is ecdh/ed25519/psq. Open: #1442 CT testing, #1643 incremental-API erasure question, #1630 AES/PMULL detection on aarch64 (not used by ML-KEM) |
| `libcrux-platform` 0.0.5 | 2: franziskuskiefer,github:celabshq:crates | 2026-12-09 | celabshq/libcrux | no | no | none against ML-KEM; GHSA-435g-fcv3-8j26 is ecdh/ed25519/psq. Open: #1442 CT testing, #1643 incremental-API erasure question, #1630 AES/PMULL detection on aarch64 (not used by ML-KEM) |
| `libcrux-secrets` 0.0.9 | 3: franziskuskiefer,keks,github:celabshq:crates | 2026-12-09 | celabshq/libcrux | no | no | none against ML-KEM; GHSA-435g-fcv3-8j26 is ecdh/ed25519/psq. Open: #1442 CT testing, #1643 incremental-API erasure question, #1630 AES/PMULL detection on aarch64 (not used by ML-KEM) |
| `libcrux-sha3` 0.0.13 | 2: franziskuskiefer,github:celabshq:crates | 2026-12-09 | celabshq/libcrux | no | no | none against ML-KEM; GHSA-435g-fcv3-8j26 is ecdh/ed25519/psq. Open: #1442 CT testing, #1643 incremental-API erasure question, #1630 AES/PMULL detection on aarch64 (not used by ML-KEM) |
| `libcrux-traits` 0.0.11 | 2: franziskuskiefer,github:celabshq:crates | 2026-12-09 | celabshq/libcrux | no | no | none against ML-KEM; GHSA-435g-fcv3-8j26 is ecdh/ed25519/psq. Open: #1442 CT testing, #1643 incremental-API erasure question, #1630 AES/PMULL detection on aarch64 (not used by ML-KEM) |
| `polyval` 0.7.3 | 2: tarcieri,github:rustcrypto:macs | 2026-07-17 | RustCrypto/universal-hashes | no | no | none |
| `proc-macro2` 1.0.107 | 1: dtolnay | 2026-07-19 | dtolnay/proc-macro2 | no | no | none |
| `quote` 1.0.47 | 1: dtolnay | 2026-07-19 | dtolnay/quote | no | no | none |
| `rand` 0.10.5 | 2: dhardy,github:rust-random:maintainers | 2026-12-09 | rust-random/rand | no | no | none open; RUSTSEC-2026-0097 fixed at 0.8.8 / 0.10.1 |
| `rand` 0.8.8 | 2: dhardy,github:rust-random:maintainers | 2026-12-09 | rust-random/rand | no | no | none open; RUSTSEC-2026-0097 fixed at 0.8.8 / 0.10.1 |
| `rand_core` 0.10.1 | 2: dhardy,github:rust-random:maintainers | 2026-04-13 | rust-random/rand (source now in rust-random/rand_core) | no | no | none; no GHSA in rust-random/rand_core |
| `rand_core` 0.6.4 | 2: dhardy,github:rust-random:maintainers | 2026-04-13 | rust-random/rand | no | no | none open; RUSTSEC-2021-0023 fixed since 0.6.2 |
| `sha2` 0.10.9 | 3: tarcieri,newpavlov,github:rustcrypto:hashes | 2026-11-30 | RustCrypto/hashes | no | no | none open; GHSA-3wc7-wpgp-g7qq affects only sha2 =0.11.2 (not 0.10.9) |
| `sha3` 0.10.9 | 2: newpavlov,github:rustcrypto:hashes | 2026-05-15 | RustCrypto/hashes | no | no | none open; GHSA-3wc7-wpgp-g7qq affects only sha2 =0.11.2 (not 0.10.9) |
| `shake` 0.1.0 | 2: newpavlov,github:rustcrypto:hashes | 2026-05-15 | RustCrypto/XOFs | no | no | none |
| `sponge-cursor` 0.1.0 | 2: newpavlov,github:rustcrypto:utils | 2026-05-08 | RustCrypto/utils | no | no | none |
| `syn` 2.0.119 | 1: dtolnay | 2026-11-09 | dtolnay/syn | no | no | none |
| `typenum` 1.20.1 | 1: paholg | 2026-05-29 | paholg/typenum | no | no | none |
| `unicode-ident` 1.0.27 | 1: dtolnay | 2026-10-12 | dtolnay/unicode-ident | no | no | none |
| `universal-hash` 0.6.1 | 3: tarcieri,newpavlov,github:rustcrypto:traits | 2026-02-27 | RustCrypto/traits | no | no | none open security issue |
| `version_check` 0.9.5 | 1: SergioBenitez | 2024-07-25 | SergioBenitez/version_check | no | no | none; last release 2024-07-25 |
| `zeroize` 1.9.2 | 2: tarcieri,github:rustcrypto:utils | 2026-11-17 | RustCrypto/utils | no | no | none; open design issues #1269, #1046 (no vulnerability) |
| `zeroize_derive` 1.5.0 | 2: tarcieri,github:rustcrypto:utils | 2026-06-12 | RustCrypto/utils | no | no | none |

## 4. The ten recommendations: still valid and necessary?

| # | Approved recommendation | Valid? | Necessary? | Evidence (first-hand, 2026-12-09) | Change recommended |
|---|---|---|---|---|---|
| E1.1-1 | A: accept the selection table | **Yes, with changes** | Yes | Every pick is the newest release of its crate, with no advisory. Each covers a primitive required by D-005 to D-009 or architecture.md, and `getrandom` is the single OS randomness source. The runners-up are not an escape route: `ml-kem 0.3.7` (released today) and `slh-dsa 0.2.0` (2026-12-03) also fail the 14-day rule. | Pin `libcrux-ml-kem 0.0.13` only from 2026-12-23 (section 1.2). Use `getrandom 0.4.3` until 0.4.4 is 14 days old (2026-12-21). Lock `ctutils 0.4.8`, `hybrid-array 0.4.15` and `rand 0.10.4`; keep `block-buffer 0.12.2`. Correct the count to 53 crates (`version_check`). |
| E1.1-2 | A: add the pinned libraries to the external audit scope | Yes | Yes | No audit exists for any pinned version. The `argon2` audit-scope issue #940 is open upstream. | None. |
| E1.1-3 | A: portable libcrux on phones, CI fails if NEON slips in | Yes | Yes | The `LIBCRUX_DISABLE_SIMD128` check is still in `build.rs` of `libcrux-ml-kem`, `-sha3` and `-intrinsics`, in both 0.0.12 and 0.0.13. | Add `libcrux_disable_zeroization` to the refused `--cfg` list in "Pinned `RUSTFLAGS`" (new in `libcrux-secrets 0.0.9`). |
| E1.1-4 | B: libmceliece, set 6688128, final pick with the consultant | Yes | Yes | libmceliece 20260622 is still the newest release (lib.mceliece.org download page). The alternative, `classic-mceliece-rust 3.1.0`, has had no release for 21 months and has no CT tooling. | None. It still waits on H4-2. |
| E1.1-5 | A: wrapper-owned buffer, plus a drafted upstream report | Workaround: yes. Report: **no longer needed** | Workaround: yes | `argon2 0.6.0` is still the newest release. A third party filed the same bug upstream on 2026-11-25 (RustCrypto/password-hashes #957, open). | Keep the wrapper fix and its test. Do not draft a new report: track #957 instead. Outside contact stays the owner's (H11), so whether to comment there is the owner's call. |
| E1.1-6 | A: `aes 0.9.4`, MSRV floor 1.89 | Yes | Yes | `aes 0.9.4` (2026-11-02, 37 days old) is the newest release, so it matches the owner's "latest" condition. | None. Once 0.0.13 is pinned, libcrux keeps declaring 1.88, so the floor stays 1.89. |
| E1.1-7 | A: allow Apache-2.0, MIT and Unicode-3.0 only | Yes | Yes | The licences in the shipped graph are unchanged in the compliant graph. `version_check` declares the old-style `MIT/Apache-2.0`, which means the same two licences. | When `deny.toml` is written, confirm that cargo-deny reads `MIT/Apache-2.0` as `MIT OR Apache-2.0`, or add a clarification for `version_check`. |
| E1.1-8 | A: allow the 7 duplicate pairs by name | Yes | Yes | `cargo tree -d` shows exactly the 7 pairs: `keccak`, `digest`, `rand`, `rand_core`, `crypto-common`, `block-buffer`, `cpufeatures`. `fips205` HEAD still needs `sha3`/`sha2` 0.10 and `rand_core` 0.6, so the duplicates cannot be removed without changing the pick. | None. |
| E1.1-9 | A: wait 14 days for a new release unless it fixes a security bug | Yes | Yes | The rule applies now: 11 shipped crates are younger than 14 days (section 1.1). | Apply it to **every** `Cargo.lock` entry, the 9 lock-only ones too, when E1.2 to E1.4 commit the lock. Accept GitHub advisories as well as RustSec when deciding whether a release "fixes a security bug": the `block-buffer 0.12.2` case would otherwise be missed. Add a CI check that compares each lock entry's crates.io publish date with the commit date. |
| E1.1-10 | A: 64-bit ARM only for release; x86_64 in debug builds | Yes | Yes | Unchanged: the CT evidence covers aarch64 and x86_64, and armv7 uses the soft `cmov`/`ctutils` path. | None. |

## Changes recommended to ADR-0079 (for the owner or the ADR author; not made here)

1. **Pins.** Use `libcrux-ml-kem =0.0.13` (and siblings) only from 2026-12-23, after re-checking. Use `getrandom =0.4.3` now, or 0.4.4 from 2026-12-21. Write lock targets `ctutils 0.4.8`, `hybrid-array 0.4.15`, `rand 0.10.4` and `block-buffer 0.12.2` (security exception).
2. **Advisories.** Add GHSA-5pq6-3fh2-3h7f. Correct the patched-from version of RUSTSEC-2026-0074 to 0.0.8.
3. **Build-time code.** Refuse `--cfg libcrux_disable_zeroization`. Count `version_check` (6 build-time crates, 53 total).
4. **E1.1-5.** Replace the drafted report with tracking RustCrypto/password-hashes #957.
5. **E1.1-9 / E0.2.** The age check covers the whole lock file, and E0.2 also scans GitHub advisories.

None of these changes a primitive, a binding decision or a guarantee.
