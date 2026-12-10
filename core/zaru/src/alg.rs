// SPDX-License-Identifier: Apache-2.0

//! Algorithm ids (D-044).
//!
//! Every swappable function sits behind an algorithm id, one default per
//! function in the MVP. E1.5 builds the registry, assigns the wire codes and
//! ties them to the signed policy list; until then an [`AlgorithmId`] is a
//! function plus a stable name, and carries no wire code. Nothing here is a
//! data format.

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
    /// An id for `name` doing `function`.
    pub const fn new(function: Function, name: &'static str) -> Self {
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

/// Implemented by every algorithm the core offers, so a registry can list
/// and swap them by id.
pub trait Algorithm {
    /// This algorithm's id.
    const ID: AlgorithmId;
}
