# Red-team check 1: AEAD, KDF and padding wrappers (E1.4)

- **Pull request:** #9, branch `e1.4-aead-kdf-pad`, tip `e231278`.
- **Scope:** `core/zaru/src/{aead,alg,error,kdf,pad,lib}.rs`, `core/zaru/tests/`, `core/zaru/Cargo.toml`, `core/deny.toml`, `core/Cargo.lock`, owner-queue entries E1.4-1 to E1.4-3.
- **Brief:** crypto red team. Check against RFC 8452, FIPS 202 and RFC 9106, ADR-0079 pins, wiping, constant time, misuse resistance (nonces, AEAD limits, KDF framing and domain separation), padding encoding and the tests. Try to break it.
- **Read against:** `CLAUDE.md`, D-009, D-044, D-045, ADR-0079.
- **Date:** 2026-12-10.
- **Verdict: PASS.** No blocker. I found no way to recover a key or plaintext, forge a ciphertext, make two KDF input lists collide, get a padding oracle or cause a panic through the public API. One finding can be reproduced (S1: any crate can claim the official algorithm id). It is not a break today, because nothing yet picks an implementation by id. It becomes a blocker the moment E1.5 does. Merging still waits for the owner's answers to E1.4-1 to E1.4-3, as the pull request says.

## Method

Everything below was run first-hand on the branch tip, in scratch folders outside the repo.

- `cargo test -p zaru --release`: 22 unit tests and 6 vector tests pass (2 AEAD, 4 SHAKE256).
- CI on `e231278`: every check is green except the secret scan. That red is known and out of scope (the allow-list pull request is pending).
- **Provenance of the vectors.** I downloaded each source again and compared bytes:
  - Wycheproof `aes_gcm_siv_test.json` at C2SP commit `e0df04e`: same SHA-256 (`d96e4f8c…`).
  - RFC 8452 `.txt`: same SHA-256 (`ca48ec46…`). Lines 1634 to 2302 hash to the vendored file (`62902c19…`).
  - NIST CAVP `shakebytetestvectors.zip`: same archive hash (`debfebc3…`). The four SHAKE256 `.rsp` files match the vendored ones byte for byte.
  - RFC 9106 `.txt`: same SHA-256 (`855c06f0…`). The §5.3 Argon2id tag in `kdf.rs:233-234` matches the RFC (lines 802-803).
- **Do the vectors test anything?** Each parser asserts its record count: 26 RFC cases, 202/103 Wycheproof cases, 69 valid and 34 invalid, 273/100/1246 CAVP records and 100 Monte checkpoints. So a parser that silently reads nothing fails. I re-parsed the Wycheproof file with a JSON library. All 34 invalid 256-bit cases are `ModifiedTag` with 96-bit nonces, so none is skipped by the "wrong-size nonce" branch at `aead_vectors.rs:175`. The Monte Carlo loop follows SHA3VS (128-bit message, output length from the last two bytes) and runs through both Keccak copies. I mentally applied each mutation below, and a test catches every one:
  - removing `buf.zeroize()` in `open_in_place`;
  - removing the Argon2 matrix wipe;
  - dropping `out_len` from the KDF framing;
  - dropping the zero-tail check or the smallest-bucket check in `unpad`.
- **Pins.** `cargo tree -e normal,build --target all` shows only ADR-0079 crates at the ADR versions. There is no `getrandom` and no RNG feature. `password-hash` and `phc` are in `Cargo.lock` but never compiled: they are optional and off. Feature lines match the ADR table, except the three that E1.4-3 asks about.
- **Library source read.** `aes-gcm-siv-0.12.1/src/lib.rs`:
  - it checks `P_MAX`/`A_MAX`/`C_MAX` (2^36) before touching the buffer (lines 287, 308);
  - it compares tags with `ctutils::CtEq` (line 321);
  - on failure it re-applies the keystream, which restores the ciphertext (line 326);
  - it wipes its derived subkeys under `zeroize` (lines 270-275).

  `aes-0.9.4/src/lib.rs:419` (`impl Drop` under `zeroize`) and `polyval-0.7.3/src/lib.rs:111` wipe the key schedule and the hash state. So the E1.4-3 claim holds.
- **Attack code:** a scratch crate depending on `zaru` by path (S1).

## Attacks tried that failed (confirmed safe)

- **Nonce reuse.** The nonce is a `[u8; 12]`, so a wrong size cannot be passed. The wrapper has no nonce state to get wrong. A reused nonce under GCM-SIV only reveals that two equal (nonce, AAD, plaintext) triples were equal, as `aead.rs:12-14` says. Generating nonces is E1.6's job.
- **Truncated or short input.** `open` with 0 to 15 bytes returns `Error::Aead` without a panic (`aead.rs:218`, tested). I found no `unwrap`, indexing or `as` truncation on attacker data in `src/`.
- **Tampering.** Flipping any byte of ciphertext or tag, or changing the AAD, nonce or key, fails (unit test plus the 34 Wycheproof invalid cases).
- **Plaintext left behind after a failed open.** The caller's buffer is zeroed after the library restores the ciphertext (`aead.rs:189-192`, tested). `open` decrypts into a `Zeroizing` copy.
- **Plaintext left behind in `seal`.** One allocation at full capacity, so no reallocation (`aead.rs:205-208`). The buffer is wiped if sealing fails.
- **KDF input collisions.** The encoding `enc(label) ‖ enc(in_1) ‖ … ‖ u64be(out_len)` can be parsed back in only one way: after each framed part, exactly 8 bytes left means the output length, and more than 8 means another framed part. So two different (label, inputs, out_len) lists never hash the same bytes. The tests cover moving a boundary, swapping label and input, `[]` against `[b""]`, and a short output against a long one.
- **Padding oracle and length leak.** `unpad` accepts only the 4 bucket sizes. The record must use the smallest bucket that fits, and the tail must be all zeros, so each record has exactly one encoding. A length larger than the bucket is refused before slicing (`pad.rs:92`). It runs only after the AEAD has authenticated the record. The sealed size is the bucket plus 16 bytes, so the bucket is the only leak, as S-5 says.
- **Argon2 matrix left in memory.** The wrapper owns the memory, wipes it on success and on failure, and wipes `out` on failure (`kdf.rs:199-211`, tested in the RFC vector test). `alloc_blocks` uses `try_reserve_exact`, so a failed allocation is an error, not an abort.
- **Downgrade through `Error`.** There is one AEAD error for every cause, so a caller cannot tell an authentication failure from a length failure.

## Blockers

None.

## Should-fix

**S1. Any crate can claim an official algorithm id (`alg.rs:35`, `alg.rs:52`). Reproduced.** `AlgorithmId::new` is `pub const`, and `Algorithm`, `Aead`, `Kdf`, `PassphraseHash` and `Padding` are not sealed. A scratch crate outside `zaru` defined `struct Fake` with `ID = AlgorithmId::new(Function::Aead, "AES-256-GCM-SIV")` and a `seal` that returns the plaintext unchanged. `Fake::ID == Aes256GcmSiv::ID` printed `true`, and `Fake::seal` returned the plaintext bytes. Today nothing chooses an implementation by id, so nothing is harmed. Once E1.5 builds the registry and the signed policy list (D-044), a substituted type under the real name is a silent downgrade, and D-045 forbids any option below the floor. **Fix:** seal the traits (a private supertrait), and make `AlgorithmId::new` `pub(crate)`, before E1.5 relies on ids. This narrows the public API, so if the implementer is unsure it is mechanics only, ask (D-028). It must be done before E1.5 merges at the latest.

**S2. `Argon2idParams` has no floor and no ceiling (`kdf.rs:115-124`, `kdf.rs:151-160`).** The fields are public, and `Argon2id::hash` accepts anything the library accepts: m = 8·p KiB, t = 1. That is far below any floor E0.9 could set, and D-045 says no option offered may go below it. There is also no upper bound. With `memory_kib` near `u32::MAX` (4 TiB), `try_reserve_exact` can succeed on an overcommitting OS, and `resize` then touches every page, so the process is killed or the device swaps. I did not run this, on purpose: it could hang the test machine. That matters if E0.9 ever reads the parameters from a recovery kit an attacker can hand over. **Fix:** a constructor that returns `Result` and refuses values outside [floor, ceiling], with private fields. The floor and the ceiling are E0.9 and owner values. Until they exist, either keep the type `pub(crate)` or add an owner-queue entry so this is not forgotten. Picking the numbers is not mechanics.

**S3. AES-256-GCM-SIV does not commit to its key, and nothing says so (`aead.rs:1-44`).** One ciphertext can be built to open validly under two keys: the partitioning-oracle and "invisible salamander" attacks. They matter most for password-derived keys, and the kit passphrase (Argon2id, then AEAD) is exactly that, and for records that more than one key holder opens. No doc in `docs/` mentions key commitment (searched "commit", "salamander", "partitioning"). D-009 fixes the primitive, so this is not an E1.4 code fix. **Fix:** say it in the module docs, and add an owner-queue entry for E0.9/E1.6 asking whether the envelope adds key commitment (for example, a SHAKE256 commitment to the key in the header).

**S4. The doc comment on `Key256::take_from` claims more than it delivers (`aead.rs:65-66`).** "The only copy left is inside the returned key" is not true in Rust. `Zeroizing::new(*bytes)` copies the array into a temporary, and every move of `Key256` (out of `take_from`, `from_slice` and `derive_key` at `kdf.rs:76-80`) is a `memcpy` that leaves an unwiped copy in a dead stack frame. This is a known `zeroize` limit, not a library bug. **Fix:** either reword the comment to "the caller's buffer is wiped; stack copies made by moves are not", or hold the bytes on the heap (`Box<Zeroizing<[u8; 32]>>`), so a move copies only a pointer. The same applies to the `Shake256` hasher state moved into the reader at `kdf.rs:63-67` and `kdf.rs:101-107`.

**S5. Owner question E1.4-2 should also cover domain separation (`kdf.rs:91-110`).** The framing is injective within the KDF. But nothing separates a KDF call from a raw `shake256` call (`kdf.rs:63`) or from other SHAKE256 uses (the KEM combiner, Merkle hashing). Labels are free-form bytes with no registry, so two call sites that pick the same label and inputs get the same key. That includes the same key for two different algorithm ids, because `derive_key` does not bind the target algorithm. **Fix:** add to E1.4-2, or as a sub-question, a fixed KDF prefix (for example, `Self::ID`'s name and a version) and a label registry in E0.9. Optionally bind the target `AlgorithmId` in `derive_key`. This changes a data format, so it needs the owner (D-028).

## Nits

- **N1. `error.rs:30`:** the `Display` text for `Error::Aead` says "authenticated decryption failed", but `seal_in_place` also returns `Error::Aead` when the plaintext or AAD is longer than 2^36. Make the text neutral, for example "AEAD operation failed".
- **N2. `aead.rs:212-224`:** `aes-gcm-siv` checks the detached ciphertext against `C_MAX = 2^36 + 16`, which already counts the tag, so it decrypts up to 16 bytes more than any valid seal can produce. The tag still fails, so nothing is gained. A wrapper check of `sealed.len() <= P_MAX + TAG_LEN` would match RFC 8452 §6 exactly.
- **N3. `aead.rs:10-16`:** state the per-key usage limits from RFC 8452 §9 for random nonces, so E1.6 has a number to enforce or cite.
- **N4. `kdf.rs:97-100`:** `derive` accepts an empty `inputs` list, so `derive_key(label, &[])` returns a "key" that is a public constant. Consider refusing an empty list in `derive_key` (the test at `kdf.rs:326` would change).
- **N5. `kdf.rs:131-137`:** `PassphraseHash::hash` writes only into `&mut [u8]`. A `hash_key -> Key256` like `derive_key` would spare callers an unwiped copy when the output is a key.
- **N6. `aead_vectors.rs:174-182`:** the "wrong-size nonce" branch never runs with the vendored file (every invalid case has a 96-bit nonce). Assert that, so a future file with other nonce sizes cannot be counted as invalid cases without being tested.
- **N7. Tests:** there is no test that pads, seals, opens and unpads one record at every bucket size. It would pin the "bucket + 16" size claim in `pad.rs:14-15`.
- **N8. ADR-0079 benchmark item 6** (AES-256-GCM-SIV throughput at the bucket sizes, hardware and forced software) names E1.4, and the branch has no benchmark. Either add one or say in the pull request that it moves to the device benchmark task.
- **N9. Regression app (D-025):** the `zaru` crate has no Dart binding yet, so no SDK API changed. Say so explicitly in the pull request, so the CLAUDE.md rule reads as checked, not skipped.

## Threat note

An attacker who controls ciphertexts, AAD, padded records or KDF inputs gets nothing from these wrappers as written: the AEAD and the padding fail closed with one error, there is no panic path, and the KDF framing does not collide. What remains are API-surface risks for later tasks: an id can be spoofed once a registry exists (S1), Argon2 parameters are unbounded (S2), the AEAD does not commit to its key (S3), and domain separation across SHAKE256 uses is not designed yet (S5). Each needs fixing, or an owner answer, before the task that first depends on it.
