// SPDX-License-Identifier: Apache-2.0

//! Zaru core library.
//!
//! Task E1.4 adds the symmetric layer, wrapping the crates pinned in
//! ADR-0079 (`docs/adr/0079-crypto-library-selection.md`). Nothing here
//! implements a primitive; every module is a thin, wiping wrapper.
//!
//! - [`aead`]: AES-256-GCM-SIV (RFC 8452), D-009.
//! - [`kdf`]: a key derivation function built on SHAKE256 (FIPS 202),
//!   D-005 and D-009, plus Argon2id (RFC 9106) for the recovery-kit
//!   passphrase only.
//! - [`pad`]: padding to the vault size buckets (`docs/architecture.md`,
//!   Vault, write step 2).
//! - [`alg`]: the algorithm-id trait every one of them implements, so E1.5
//!   can register them (D-044: one algorithm per job, swappable).
//!
//! Secrets live in [`zeroize::Zeroizing`] buffers and are wiped on drop.
//! The constant-time notes are in each module's documentation.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod aead;
pub mod alg;
mod error;
pub mod kdf;
pub mod pad;

pub use error::Error;
