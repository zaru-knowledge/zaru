# core

The shared Rust core, as a Cargo workspace. Every SDK is a thin layer over it.

- `zaru/`: the `zaru` crate. E1.4 adds `aead` (AES-256-GCM-SIV), `kdf` (SHAKE256 KDF, Argon2id for the kit passphrase), `pad` (size buckets) and `alg` (algorithm ids). The stub API is E0.8; the other primitives are E1.2, E1.3 and E1.5.
- Dependencies: only the ADR-0079 pins, exact versions, default features off, `Cargo.lock` committed. `deny.toml` holds the crate-name allow-list and ban list.
- Vectors: `zaru/tests/vectors/` (provenance and hashes in `zaru/tests/VECTORS.md`).

Protected path: changes need the red-team check and a second independent review (see `CLAUDE.md`).

Licence: Apache-2.0 (D-022), see `LICENSE`.

## Toolchain

Facts as set by E0.1 (review A finding 7, red-team note N4); the `rust-version` line is from E1.4:

- `core/Cargo.toml` uses `edition = "2024"` and `resolver = "3"`, and `Cargo.lock` is lockfile version 4. Together these need Rust 1.85 or newer.
- No toolchain file is pinned: there is no `rust-toolchain.toml`. `rust-version = "1.89"` is the floor `aes 0.9.4` sets, which the owner approved (ADR-0079, E1.1-6); CI uses 1.95.0.
- E0.1 was built and tested with cargo 1.95.0 (`cargo build --locked`, `cargo test --locked`).
- The crate is named `zaru`, the crates.io name D-001 reserves. It is `publish = false`. Which crate carries the public name when E12.3 ships a Rust crate is for a later task or the owner.
