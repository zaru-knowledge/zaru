# Review 1: ADR-0079 crypto library selection (E1.1)

- **Branch / commit:** `e1.1-library-adr` at f49fd7f (on main ee50556).
- **Reviewer:** independent second-review temp, 2026-12-09. Did not see the author's notes.
- **Verdict: FAIL.** Two blockers: one contradicts an owner ruling (HAG-18), one overstates the formal-verification evidence that owner questions 1 and 3 rest on. Every other checked claim held.

Owner words below come from `<local>/HarnessAgents/hive/tasks.json` (fields `a`, `chosen` and the option text), read directly.

## 1. What was checked first-hand

All downloads went to a scratch folder outside the repo. Nothing was built.

| Claim in the ADR | Checked how | Result |
|---|---|---|
| Every pinned version exists (lines 40-46) | crates.io API `/api/v1/crates/<name>` | **Holds.** `libcrux-ml-kem 0.0.13`, `ml-kem 0.3.7`, `classic-mceliece-rust 3.1.0`, `fips205 0.5.0`, `slh-dsa 0.2.0`, `ml-dsa 0.1.3`, `libcrux-ml-dsa 0.0.13`, `shake 0.1.0`, `keccak 0.2.2`, `aes-gcm-siv 0.12.1`, `aes 0.9.4`, `polyval 0.7.3`, `argon2 0.6.0`, `blake2 0.11.0` all exist, none yanked. Each is the newest release. Licences match the table. |
| fips205 runs NIST ACVP vectors for SHAKE-256s, pure, pre-hash and internal (line 105) | Downloaded the sigGen and sigVer vector files at repo HEAD 8eba125 and checked that tag v0.5.0 (9199add) holds the same files | **Holds.** sigGen: SHAKE-256s external/pure 14, external/preHash 24, internal 14 cases. sigVer: 14 each. keyGen: 10. The published crate ships only the keyGen file, as line 114 says. |
| fips205 dudect covers SHA2-128s, not SHAKE-256s, max t = +2.29 (line 112) | `dudect/README.md` at HEAD | **Holds.** |
| argon2 `impl Drop for Blocks` at `src/block.rs:191` frees without wiping (line 174) | Read `argon2-0.6.0/src/block.rs` | **Holds.** Line 191 is `impl Drop for Blocks`; `drop` calls `dealloc` only. `lib.rs` zeroises only the initial hash (line 390) and the final block hash (lines 572-573). The caller-owned-buffer workaround through `hash_password_into_with_memory` (lib.rs:307) is sound. |
| libcrux NEON is unverified; `build.rs` turns it on for every aarch64 build; `LIBCRUX_DISABLE_SIMD128=1` turns it off (line 61) | `libcrux-ml-kem-0.0.13/build.rs`; `proofs/verification_status.md` on main (last changed 2026-03-10) | **Holds** (NEON arithmetic 0/13, NTT 0/7, compress 0/7, serialize 0/12). `libcrux-sha3 0.0.13` reads the same variable. **But see blocker B2:** the portable path is not fully verified either. |
| `aes 0.9.4` needs Rust 1.89 (line 166) | crates.io `rust_version`; `aes-0.9.4/Cargo.toml`, CHANGELOG | **Holds**, but it is not forced. See should-fix S4. |
| `sha3 0.12.0` no longer has SHAKE (line 141) | `sha3-0.12.0/CHANGELOG.md:14` | **Holds.** |
| libmceliece licence (line 41) | `lib.mceliece.org/license.html` | **Holds:** `LicenseRef-PD-hp OR CC0-1.0 OR 0BSD OR MIT-0 OR MIT`. |

## 2. Plan row and owner rulings

- **Plan row E1.1** (`docs/implementation-plan.md:91`) asks for an ADR with pinned versions that records constant-time evidence, licences and versions for seven primitives. Two are rightly left unpinned: ML-DSA-87 (HAG-67) and Classic McEliece (HAG-18). The ML-KEM pin is marked as waiting (line 40). That matches the owner rulings. Line 231 does not (B1).
- **HAG-15** (chosen "Banned outright"), **HAG-68** ("No elliptic-curve signatures in Zaru at all. We must be quantum secure.") and **HAG-67 first answer** ("Drop compatibility mode for good"): met. No ES256, JWT, RSA or EC library is chosen (line 12). `aws-lc-rs` and `oqs` are rejected partly for bundling such code (line 235).
- **HAG-67 second answer** ("if SLH-DSA is quantum resistant, then let's go with SLH-DSA as one signature"): met. Only SLH-DSA ships; ML-DSA-87 gets a named candidate and no pin (lines 43, 127-138). Line 5 quotes the answer word for word, including its "if".
- **HAG-18 / H4-2** (chosen "Ask the PQ consultant first", option text "Expert opinion before any code depends on it"; queue entry: "before E1.1 pins libraries"): line 40 and question 4 honour it. Line 231 breaks it (B1).

## 3. Licences against the per-directory licence

The root `LICENSE` says `services/` is AGPL-3.0-only and everything else is Apache-2.0 (D-022). Every proposed crate and every runner-up is MIT, Apache-2.0 or both. So are the direct dependencies I checked: `hax-lib`, `libcrux-platform`, `-secrets`, `-traits`, `-intrinsics`, `-sha3`, `sponge-cursor`, `ctutils`, `cpufeatures`, `base64ct`, `digest`, `cipher`, `ctr`, `aead`, `universal-hash`, `zeroize`, `rand_core`, `sha2`, `sha3 0.10`, `keccak 0.1`. All of these can be used in an Apache-2.0 core, and all can be combined with AGPL-3.0 services. **No licence blocker.** Two small gaps are listed in S5.

## 4. Blockers

**B1. Line 231 lets ML-KEM code start before the consultant answers, against HAG-18.**
`0079-crypto-library-selection.md:231` says "E1.2 (`zaru::kem`) can start on ML-KEM-1024 once questions 1 and 3 are answered." The owner chose "Ask the PQ consultant first", whose option text is "Expert opinion before any code depends on it". The queue entry H4-2 (`docs/owner-queue.md:394`) says "before E1.1 pins libraries". Line 40 of the same ADR says the pin waits on H4-2. Question 1, option A ("Accept the table as proposed (McEliece excluded)", line 205) also reads as accepting the ML-KEM pin now.
*Smallest fix:* line 231: "E1.2 (`zaru::kem`) waits on the consultant's H4-2 answer and on questions 1, 3 and 4." Line 205: "A. Accept the table as proposed. The ML-KEM and McEliece pins still wait on H4-2."

**B2. The libcrux formal-verification claim is wider than the evidence, and questions 1 and 3 rest on it.**
Line 54 says libcrux has "machine-checked proofs (hax/F*) of correctness and panic freedom". Line 61 calls the portable path "verified", and question 3 option A (line 217) says "Force the verified portable path … until NEON proofs land". The crate's own `proofs/verification_status.md`, read first-hand, says otherwise. In the generic code that every path runs:
- `ind_cpa` is 0/21 panic-free and 0/21 correct;
- `sampling` is 0/5 for both;
- `matrix` is 0/5 correct;
- `serialize` is 2/20 correct;
- `ntt` and `invert_ntt` are 4/8 and 4/6.

The file calls itself "a rough guide". The README claims verification only for "the portable and AVX2 code for field arithmetic, NTT polynomial arithmetic, serialization, and the generic code for high-level algorithms". The Keccak underneath, `libcrux-sha3 0.0.13`, carries a "pre-verification" badge in its README. Portable is the more-verified path, not a verified one. As written, the owner would pick question 3 A thinking it buys a fully proven ML-KEM. It also tips question 1 against the runner-up on an overstated edge.
*Smallest fix:* line 54: "machine-checked proofs (hax/F*) for the portable and AVX2 arithmetic, NTT, serialisation and compression and for most high-level functions. `ind_cpa` (0/21), sampling (0/5) and matrix (0/5 correct) are not yet proven (`proofs/verification_status.md`, a 'rough guide', last changed 2026-03-10). `libcrux-sha3` is marked pre-verification." Line 61 and line 217: "verified" becomes "more-verified". Line 217: "until NEON proofs land" becomes "until NEON proofs land; the portable path also has unproven parts (see above)".

## 5. Should-fix

- **S1. `fips205` brings its own, older Keccak. The SHAKE256 evidence does not cover the only signature.** `fips205 0.5.0` depends on `sha3 0.10.9` and `sha2 0.10.8`, both required. `sha3 0.10.9` uses `keccak ^0.1.4` (0.1.6 is current). `classic-mceliece-rust` uses `sha3 0.10` too, and libcrux uses `libcrux-sha3`. So the lock file would carry three Keccak implementations. The SHAKE256 section (lines 140-153) and benchmark 1 ("with the `keccak` software backend and with ARMv8 SHA-3 instructions", line 192) describe `keccak 0.2.2` only. In `keccak 0.1.x` the ARMv8 path is the off-by-default `asm` feature, the one RUSTSEC-2026-0012 is about. *Fix:* add one line under SLH-DSA caveats (after line 114): "Uses `sha3 0.10.9` → `keccak 0.1.x` and `sha2 0.10.8`, not the `shake`/`keccak 0.2.2` pinned for SHAKE256. The `asm` feature stays off; CT notes for SHAKE256 apply to 0.1.x only after E1.4 checks them." Reword benchmark 1 to match.
- **S2. List the transitive dependencies (threat-model X-2, F-27, HAG-43 "In scope").** The ADR pins direct crates only. *Fix:* add a short table of the required transitive crates per pick (for example `libcrux-intrinsics =0.0.11`, `libcrux-sha3 =0.0.13`, `libcrux-secrets`, `libcrux-platform`, `libcrux-traits`, `hax-lib`, `sha3 0.10.9`, `keccak 0.1.6`, `sha2 0.10.8`, `rand_core 0.6.4`, `ctutils`, `cpufeatures`, `sponge-cursor`), or say plainly that `Cargo.lock` from E1.2 to E1.4 is the record and gets this review's checks.
- **S3. Release age is weighed unevenly in question 1.** Line 67 counts `ml-kem`'s releases of 2026-12-08 and 2026-12-09 as a reason to wait. `libcrux-ml-kem 0.0.13`, the pick, was also published on 2026-12-09, with a `-pre.1` the same day and breaking API changes (its CHANGELOG). *Fix:* after line 52: "Published the same day as this record, with breaking changes to the incremental API; the same 'wait' argument applies." In line 206, give both sides.
- **S4. Question 6 says Rust 1.89 is "forced by `aes 0.9.4`". It is not forced.** `aes-gcm-siv 0.12.1` needs `aes ^0.9`. `aes 0.9.2` has MSRV 1.85. The only changes in 0.9.3 and 0.9.4 are the MSRV bump, VAES backends, a smaller software key schedule and inlining; none is a security fix. `libcrux-ml-kem 0.0.13` already needs 1.88. *Fix:* rewrite question 6 with options (see section 6).
- **S5. Licence wording.** Line 14 covers the Apache-2.0 core only and leaves out `services/` (AGPL-3.0-only), where log-head signing runs. Its list also differs from the CI allow-list at line 184, which adds MIT-0 and Unlicense. *Fix:* line 14: "Services under `services/` are AGPL-3.0-only (root `LICENSE`); the same permissive allow-list (line 184) works for both." Make the two lists the same.
- **S6. `docs/adr/README.md:9` still says "Next number: 0079".** *Fix:* change it to 0080.
- **S7. How `LIBCRUX_DISABLE_SIMD128` is enforced.** It is a build-time environment variable read by two `build.rs` files (`libcrux-ml-kem`, `libcrux-sha3`). One build without it silently ships NEON. *Fix:* in question 3 A or the Consequences, add: "set in `.cargo/config.toml` `[env]` and checked by a CI test that the `simd128` cfg is off on aarch64 builds".

## 6. Owner questions: plain, honest, complete?

Questions 2, 4 and 5 are plain and honest. Questions 1, 3 and 6 need the fixes above. Nothing material is missing once S1 is in. Suggested plain rewrites:

1. **Accept these libraries?** (new dependencies, stop condition 1)
   - A. Accept the table. The ML-KEM and McEliece pins still wait on the post-quantum consultant (H4-2), so no key-exchange code is written before then.
   - B. Use the RustCrypto runners-up for ML-KEM and SLH-DSA. For: one organisation behind most of the stack. Against: fewer SHAKE-256s test vectors, no HashSLH-DSA, and a run of timing fixes in `ml-kem` (the pick, `libcrux-ml-kem`, was also released today).
   - C. Ask for changes.

   Recommendation: A. It has the most first-hand evidence per primitive.
3. **Turn off libcrux's ARM fast path on phones?** The ARM (NEON) code has no proofs. The portable code is more proven, but not fully: key parts (`ind_cpa`, sampling, matrix) are not proven yet.
   - A. Use the portable code on iOS and Android, enforced by a CI check. It costs speed; benchmark 3 measures how much.
   - B. Accept the ARM code.

   Recommendation: A (D-026: speed never overrides security).
6. **Minimum Rust version.** The proposed `aes 0.9.4` needs Rust 1.89; `libcrux-ml-kem` already needs 1.88.
   - A. Pin `aes 0.9.4` and set the toolchain to 1.89. Newest release, smaller key schedule.
   - B. Pin `aes 0.9.2` (Rust 1.85) and set the toolchain to 1.88. Same security fixes, older release.

   Recommendation: the author's A. Either way the toolchain file is a protected path, set in E1.4.

## 7. Threat note

What this record controls: which third-party code holds every Zaru secret. An attacker gains if a pin carries a known flaw, if an unproven code path ships while the owner believes it proven (B2), or if a KEM library is built in before the consultant clears D-007 (B1). Exact pins, a committed lock file and re-running these checks on every bump are the right controls. They need the transitive list (S2) and the build-flag check (S7) to be complete.
