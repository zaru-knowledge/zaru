// SPDX-License-Identifier: Apache-2.0

//! The one error type of the core.

use core::fmt;

/// What went wrong. The variants say which check failed and nothing about
/// secret data: an authentication failure, in particular, never says why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// A ciphertext, tag, nonce or associated data failed authentication,
    /// or a plaintext, associated data or ciphertext was outside the
    /// RFC 8452 length limits (on sealing as well as opening). One error for every
    /// cause, so a caller cannot learn which check failed.
    Aead,
    /// An input or output has a length the function does not accept.
    Length,
    /// The data is larger than the largest size bucket.
    TooLarge,
    /// A padded record is not well formed.
    Padding,
    /// Argon2id parameters the library refuses, or memory for them could
    /// not be allocated.
    Params,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Error::Aead => "AEAD operation failed",
            Error::Length => "invalid length",
            Error::TooLarge => "data larger than the largest size bucket",
            Error::Padding => "malformed padding",
            Error::Params => "invalid passphrase-hashing parameters",
        })
    }
}

impl std::error::Error for Error {}
