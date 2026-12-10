# E1.4 second review: PR #9, branch `e1.4-aead-kdf-pad`, tip `e231278`

**Verdict: PASS** (code and tests). No blockers. Four should-fix items and seven nits, below.

The merge still waits on the owner. That is the PR's own condition: owner-queue entries E1.4-1 to E1.4-3. This review neither answers nor overrides them. The required check `secret scan` is red on the tip because of the test keys in the vendored vectors. That is known: an allow-list PR is pending, and this review does not judge it.

Scope: plan row E1.4, which covers `zaru::aead`, `zaru::kdf`, `zaru::pad` and `zaru::alg`. It was read against `CLAUDE.md`, ADR-0079, D-009, D-044, D-045 and E1.4-1 to E1.4-3. Line numbers refer to files at `e231278`.

## What was checked, and how

| Check | Method | Result |
|---|---|---|
| Vendored vectors are the official files | Downloaded each source again and compared SHA-256: the NIST CAVP `shakebytetestvectors.zip` (archive and the four SHAKE256 `.rsp` files), C2SP Wycheproof `testvectors_v1/aes_gcm_siv_test.json` at `e0df04e0…`, and rfc-editor `rfc8452.txt` (lines 1634 to 2302) and `rfc9106.txt` | All 9 hashes match `tests/vectors/README.md` byte for byte |
| RFC 9106 §5.3 tag in `src/kdf.rs:233-234` | Compared with `rfc9106.txt` lines 802-803 | Matches |
| Tests | `cargo test --locked --release`, cargo 1.95.0, macOS aarch64 | 28 pass (22 unit, 2 AEAD vector, 4 SHAKE vector) |
| Vector coverage | Counted the test groups in the Wycheproof file | The 256-bit key group has 69 valid and 34 invalid cases, all with 96-bit IVs, so none is skipped. RFC 8452 C.2 and C.3 give 26 cases. CAVP gives 273 ShortMsg, 100 LongMsg, 1246 VariableOut and 100 Monte checkpoints, each run through both Keccak copies (ADR-0079) |
| Only ADR-0079 pins | Compared `zaru/Cargo.toml` and `Cargo.lock` with the ADR selection table and transitive targets; ran `cargo tree -e normal --target all` | Direct pins and features match the ADR, except the three E1.4-3 lines, which are queued for the owner. `ctutils 0.4.8`, `hybrid-array 0.4.15` and `block-buffer 0.12.2` match. See S1 for `libc` |
| 14-day rule (E1.1-9) on every lock entry | crates.io API, 2026-12-10 | Every entry is at least 14 days old and not yanked, except `block-buffer 0.12.2`, the owner's named exception |
| Wiping claims | Read the pinned sources: `aes-gcm-siv 0.12.1` `src/lib.rs:230-340`, `aes 0.9.4` `src/lib.rs:419-430`, `polyval 0.7.3` `src/lib.rs:111-116`, `shake 0.1.0` `src/lib.rs:142-193`, `argon2 0.6.0` `src/lib.rs:307-328` and `Cargo.toml` features | Each claim holds; details below |
| CI on the tip | GitHub check runs | Green: rust, cargo audit, sbom, policy, tree entries, review gate. Red: secret scan (known, ignored per brief) |

## Findings by area

**AEAD (`src/aead.rs`).**
- RFC 8452 behaviour comes from the crate. The P_MAX, A_MAX and C_MAX limits are enforced in `aes-gcm-siv` (`encrypt_inout_detached` and `decrypt_inout_detached`). Tags are compared with `ctutils::CtEq`.
- On failure the crate re-applies the keystream, and the wrapper then zeroes the buffer (`aead.rs:189-192`). So no unauthenticated plaintext is released (RFC 8452 §9 "MUST NOT"), and no keystream-dependent bytes remain.
- `open` returns `Zeroizing<Vec<u8>>`. `seal` allocates once (`aead.rs:202-209`), and `out` is wiped on its error path.
- Inputs shorter than the tag fail with `Error::Aead`, without a panic (`aead.rs:218`).
- E1.4-3's finding is confirmed in the source. The `aes-gcm-siv` crate's `zeroize` feature is only `dep:zeroize`, and it wipes only `mac_key`, `enc_key` and `block` (`aes-gcm-siv` `lib.rs:270-276`). The AES key schedule's `Drop` wipes only under `aes/zeroize`, and the POLYVAL state's `Drop` only under `polyval/zeroize`. The CTR core holds a reference to the cipher and a public counter block, nothing secret. The extra feature lines are therefore needed to meet ADR-0079's "`zaru::aead` wipes key bytes"; that matches the recommendation in E1.4-3.
- `Key256` has no `Clone` or `PartialEq`, and its `Debug` hides the bytes. Its byte accessors are `pub(crate)`.

**KDF (`src/kdf.rs`).**
- The framing `enc(label) ‖ enc(input_1) … ‖ u64be(out_len)` is injective. The `enc` parts form a prefix-free, uniquely decodable sequence, and the trailing field has a fixed 8 bytes. The output length is bound into the input. The tests at `kdf.rs:316-327` cover the boundary, count, label and length cases.
- The `shake 0.1.0` hasher and reader wipe their state on drop under the `zeroize` feature (`shake` `lib.rs:142-155, 186-193`).
- The Argon2id memory matrix is owned by the wrapper and wiped on success and on failure (`kdf.rs:199-212`). It is wiped once more by `Zeroizing` in `hash` (`kdf.rs:158`). `argon2 0.6.0` uses the given memory directly and wipes `initial_hash` and its final block itself. The RFC 9106 vector test checks the wipe (`kdf.rs:246`).
- The parameters have no default, which is right under ADR-0079. See S2.

**Padding (`src/pad.rs`).**
- The format is `u32be(len) ‖ data ‖ zeros`, in powers-of-two buckets. Unpadding is canonical: the length must be a bucket size, the record must use the smallest bucket that fits, and the tail must be all zeros. So each record has exactly one valid encoding.
- The edge cases are tested at every bucket boundary and at `MAX_DATA_LEN`.
- 16 MiB plus the tag is far below RFC 8452's P_MAX (2^36 bytes).

**Algorithm ids (`src/alg.rs`).** A function plus a name, with no wire code and no data format. This matches D-044 and leaves the registry to E1.5.

**Constant time.** No secret-dependent branch was added in the wrappers. The module docs state the remaining limits honestly: no CT harness yet, the wasm32 POLYVAL path is UNVERIFIED, and Argon2id is data-dependent by design.

## Blockers

None.

## Should fix

- **S1. `libc 0.2.191` is compiled into the aarch64 Android and Linux builds, and no record names it.**
  - It comes in through `cpufeatures 0.3.1`, which carries `[target.'cfg(all(target_arch = "aarch64", target_os = "android" | "linux"))'.dependencies.libc]`. `cargo tree -e normal -i libc --target all` shows it under `aes` and `zaru`.
  - It is not in ADR-0079's graph table (lines 60-69), and the PR body's list of lock entries outside the ADR names only `password-hash` and `phc`. Those two are lock-only; `libc` is shipped.
  - It passes the rules: published 2026-10-16, the newest 0.2 release, not yanked, MIT OR Apache-2.0, and on the `deny.toml` allow-list.
  - Fix: name it in the PR body and add it to the ADR-0079 table follow-up that E1.4-3 already proposes, so the owner approves a complete graph.
- **S2. `Argon2id` accepts any parameters, below any floor (D-045).**
  - `Argon2idParams` is public with public fields (`kdf.rs:116-124`). `Argon2id::hash` accepts anything `argon2` accepts, for example the 64 KiB, t = 1 used in the tests.
  - The doc comment cites D-045, but nothing enforces it, because E0.9 has not set the floor yet.
  - This is not a blocker today: no SDK exposes the type before E1.7a.
  - Fix: add a tracked follow-up, as an open item in the PR and in the plan or E0.9 notes. Once E0.9 sets the floor, a floor check goes into the type itself, for example a fallible constructor that refuses parameters below it. It must land before any binding exposes `Argon2id`.
- **S3. The nonce section in `aead.rs:10-16` leaves out RFC 8452 §9's recommendation and usage bounds.**
  - The RFC says nonces are "RECOMMENDED … randomly generated", gives per-key message and size bounds for a 2^-32 advantage, and advises against a fixed-nonce policy.
  - Fix: state these in the module doc, and state that E1.6 (the envelope) owns random nonce generation and any per-key limits. Then the caller-supplied nonce is not read as permission to use counters or fixed values.
- **S4. The doc does not state how the KDF is separated from the public raw `shake256`.**
  - `kdf::shake256` (`kdf.rs:63`) is public, and `architecture.md` writes raw formulas such as `SHAKE256("addr" ‖ …)`.
  - A raw input that happens to equal a KDF frame would give the KDF output. A frame starts with `u64be(len(label))`, so with 7 zero bytes for any label under 256 bytes, while the raw formulas begin with ASCII tags. So no collision is known today, but nothing records the rule.
  - Fix: one sentence in the `kdf.rs` module doc, and a note in E1.4-2 for the owner and E0.9: every raw SHAKE256 input in the spec must be unable to equal a KDF frame, for example by never starting with a zero byte.

## Nits

- **N1. `pad.rs:28-31` claims more than the code guarantees.** It says the zero-tail check "reads every byte and does not stop at the first non-zero one". The `fold` at `pad.rs:101` is not guaranteed constant time, because the compiler may change it, and the length checks before it return early. That is harmless, since unpadding runs only after authentication. Reword the doc to that reason, or drop the claim.
- **N2. Dead branch at `tests/aead_vectors.rs:174-175`.** Every Wycheproof case uses a 96-bit IV. Assert that the nonce converts, so that a later file with other IV sizes fails loudly instead of being skipped in silence.
- **N3. The `argon2` `alloc` feature does nothing here.** It is `alloc = ["password-hash?/alloc"]`, and `password-hash` is off. ADR-0079 pins it, so leave it. Mention it in the ADR follow-up so no one relies on it.
- **N4. `Key256::take_from` (`aead.rs:67-71`) and `from_slice` (`aead.rs:75-78`) copy through `*bytes`.** The copy can leave a stack temporary that is not wiped. This is a known limit of `Zeroizing` in Rust. Mention it in the "Wiping" section; no code change is needed.
- **N5. The id name and the doc use different units.** The `SizeBuckets` name `"size-buckets-4K-64K-1M-16M"` (`pad.rs:62`) uses K and M, while the doc says KiB and MiB. Align the name with whatever E1.4-1 decides, before E1.5 assigns wire codes.
- **N6. The salt length is not enforced beyond the library minimum.** `argon2` refuses salts under 8 bytes. RFC 9106 §3.1 says "16 bytes is RECOMMENDED for password hashing". Pass this to E0.9 with the parameter question (S2) rather than hard-coding it now.
- **N7. The PR body's integrator note is stale, and the branch is behind `main`.** The note says `.github/gitleaks.toml` exists only on an unmerged branch, but secure CI merged in `b9f8e79`. The branch is based on `e4178f6`, so it must merge `origin/main` before it can pass the local hooks and the required `secret scan` check, once the allow-list entry for `core/zaru/tests/vectors/` lands. This review branch sits on the tip without that merge: with it, the local pre-push hook refuses the vector test keys, as expected until the allow-list lands.

## Threat note (reviewer)

An attacker who controls ciphertexts, associated data, nonces or padded records gets no forgery from these wrappers. A failed open leaves no plaintext or keystream behind. A record has one valid padded encoding, and the size bucket is the only length leak. The remaining risks are those ADR-0079 already lists: no audits, no aarch64 CT tooling yet, the UNVERIFIED wasm32 POLYVAL path, and Argon2id's data-dependent access. Added to them are the floor gap (S2), which is only open until E0.9, and the unrecorded `libc` (S1).
