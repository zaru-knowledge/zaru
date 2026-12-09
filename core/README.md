# core

The shared Rust core, as a Cargo workspace. Every SDK is a thin layer over it.

- `zaru/`: the `zaru` crate. Empty until E0.8 (stub API) and E1.x (primitives).

Protected path: changes need the red-team check and a second independent review (see `CLAUDE.md`).

Licence: Apache-2.0 (D-022), see `LICENSE`.

## Toolchain

Facts as set by E0.1 (review A finding 7, red-team note N4):

- `core/Cargo.toml` uses `edition = "2024"` and `resolver = "3"`, and `Cargo.lock` is lockfile version 4. Together these need Rust 1.85 or newer.
- No toolchain is pinned: there is no `rust-toolchain.toml` and no `rust-version` field. Whether and how to pin one is not decided here.
- E0.1 was built and tested with cargo 1.95.0 (`cargo build --locked`, `cargo test --locked`).
- The crate is named `zaru`, the crates.io name D-001 reserves. It is `publish = false`. Which crate carries the public name when E12.3 ships a Rust crate is for a later task or the owner.
