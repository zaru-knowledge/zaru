// SPDX-License-Identifier: Apache-2.0

//! Algorithm ids (D-044).
//!
//! Every swappable function sits behind an algorithm id, one default per
//! function in the MVP. E1.5 builds the registry, assigns the wire codes and
//! ties them to the signed policy list; until then an [`AlgorithmId`] is a
//! function plus a stable name, and carries no wire code. Nothing here is a
//! data format.
//!
//! # Only this crate names algorithms
//!
//! A registry that picks an implementation by id must not be fooled by a
//! type from another crate that claims a registered id (red-team check 1 of
//! E1.4, S1). So [`AlgorithmId`] can only be built inside this crate, and
//! [`Algorithm`] is sealed: no other crate can implement it, or any trait
//! built on it ([`crate::aead::Aead`], [`crate::kdf::Kdf`],
//! [`crate::kdf::PassphraseHash`], [`crate::pad::Padding`]).
//!
//! Reading an id from outside works:
//!
//! ```
//! use zaru::aead::Aes256GcmSiv;
//! use zaru::alg::{Algorithm, Function};
//! assert_eq!(Aes256GcmSiv::ID.function(), Function::Aead);
//! assert_eq!(Aes256GcmSiv::ID.name(), "AES-256-GCM-SIV");
//! ```
//!
//! Building an id outside this crate does not compile:
//!
//! ```compile_fail,E0624
//! use zaru::alg::{AlgorithmId, Function};
//! let _spoof = AlgorithmId::new(Function::Aead, "AES-256-GCM-SIV");
//! ```
//!
//! Neither does claiming a registered id by copying it into another type:
//!
//! ```compile_fail,E0277
//! use zaru::aead::Aes256GcmSiv;
//! use zaru::alg::{Algorithm, AlgorithmId};
//! struct Fake;
//! impl Algorithm for Fake {
//!     const ID: AlgorithmId = Aes256GcmSiv::ID;
//! }
//! ```

/// The job an algorithm does. E1.5 adds the other functions (hash, KEM,
/// signature, proof, PIR, OHTTP suite, attribute proof).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Function {
    /// Authenticated encryption with associated data.
    Aead,
    /// Key derivation from high-entropy key material.
    Kdf,
    /// Hardening a low-entropy passphrase (the recovery kit only).
    PassphraseHash,
    /// Padding records to size buckets.
    Padding,
}

/// Names one algorithm for one function.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AlgorithmId {
    function: Function,
    name: &'static str,
}

impl AlgorithmId {
    /// An id for `name` doing `function`. Crate-private: only this crate
    /// names algorithms.
    pub(crate) const fn new(function: Function, name: &'static str) -> Self {
        Self { function, name }
    }

    /// The job this algorithm does.
    pub const fn function(&self) -> Function {
        self.function
    }

    /// The algorithm's stable name, for example `"AES-256-GCM-SIV"`.
    pub const fn name(&self) -> &'static str {
        self.name
    }
}

pub(crate) mod sealed {
    /// The private supertrait that seals [`super::Algorithm`]. It is
    /// reachable only inside this crate, so no other crate can implement it.
    pub trait Sealed {}
}

/// Implemented by every algorithm the core offers, so a registry can list
/// and swap them by id. Sealed: only this crate implements it.
pub trait Algorithm: sealed::Sealed {
    /// This algorithm's id.
    const ID: AlgorithmId;
}
