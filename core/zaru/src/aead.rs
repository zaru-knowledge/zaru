// SPDX-License-Identifier: Apache-2.0

//! Authenticated encryption: AES-256-GCM-SIV (RFC 8452), D-009.
//!
//! Wraps `aes-gcm-siv =0.12.1` with `aes =0.9.4` and `polyval =0.7.3`
//! (ADR-0079). This module adds no cryptography; it fixes the key size,
//! holds keys and plaintext in wiping buffers, and wipes the caller's
//! buffer when decryption fails.
//!
//! # Nonces
//!
//! The caller supplies the 96-bit nonce. AES-GCM-SIV is nonce-misuse
//! resistant: a repeated nonce reveals only whether two (nonce, associated
//! data, plaintext) triples were equal, and loses no key. That is a safety
//! net, not permission to reuse nonces: RFC 8452 §9 does "not recommend
//! using a fixed nonce as a policy", says nonce misuse resistance "is not
//! intended to be coupled with intentional nonce reuse", and makes it
//! "RECOMMENDED that AES-GCM-SIV nonces be randomly generated". So a caller
//! must not use fixed, counter or derived nonces on the strength of this
//! API taking a nonce argument.
//!
//! RFC 8452 §9 bounds for random nonces, each keeping the adversary's
//! advantage at most 2^-32, per key:
//!
//! - 2^32 messages, where each plaintext is at most 8 GiB;
//! - 2^48 messages, where each plaintext is at most 32 MiB;
//! - 2^64 messages, where each plaintext is at most 128 KiB.
//!
//! The largest padded record (16 MiB, [`crate::pad`]) falls under the
//! 32 MiB line. The envelope (E1.6) owns random nonce generation, from the
//! one randomness source (ADR-0079, "Randomness"), and any per-key usage
//! limit; this wrapper keeps no per-key state and enforces neither.
//!
//! # Key commitment
//!
//! AES-256-GCM-SIV does not commit to its key: a ciphertext can be built
//! that opens validly under two different keys (the partitioning-oracle and
//! "invisible salamander" attacks). That matters most for keys derived from
//! a passphrase and for records more than one key holder opens. D-009 fixes
//! the primitive, so this wrapper does not change it. The owner chose to add
//! a key commitment to the envelope (D-049, owner-queue entry E1.4-4):
//! specified in E0.9, built in E1.6.
//!
//! # Wiping
//!
//! - [`Key256`] holds its bytes in [`Zeroizing`] and has no `Clone`,
//!   `PartialEq` or byte-printing `Debug`.
//! - Rust moves are byte copies, and wiping cannot reach the copies a move
//!   leaves behind. [`Key256::take_from`] and [`Key256::from_slice`] copy
//!   the 32 bytes through a stack temporary, and every move of a [`Key256`]
//!   (returning it from those functions or from
//!   [`crate::kdf::Kdf::derive_key`], or passing it by value) can leave an
//!   unwiped copy in a dead stack frame. The same holds for the SHAKE256
//!   hasher state moved into its reader. This is a known limit of
//!   `zeroize`; pass keys by reference to keep the number of copies low.
//! - The cipher state is built per call and dropped before return. With the
//!   `zeroize` features on `aes` and `polyval`, the AES key schedules and the
//!   POLYVAL state wipe themselves on drop; `aes-gcm-siv` wipes its derived
//!   subkey buffers.
//! - On a failed decryption, `aes-gcm-siv` restores the ciphertext in the
//!   buffer; [`Aead::open_in_place`] then zeroes the whole buffer, so no
//!   keystream-dependent bytes are left either.
//! - [`Aead::open`] returns plaintext in [`Zeroizing`]. [`Aead::seal`]
//!   allocates its output once at full size, so no reallocation leaves a
//!   plaintext copy behind.
//!
//! # Constant time
//!
//! - Tags are compared with `ctutils::CtEq` inside `aes-gcm-siv`.
//! - Software AES is fixsliced, with no table lookups; on aarch64 and x86_64
//!   the ARMv8 AES / AES-NI and PMULL / CLMUL instructions are picked at
//!   run time.
//! - The software POLYVAL is constant time only where the CPU multiply is;
//!   on wasm32 that depends on the engine (UNVERIFIED, ADR-0079). 32-bit ARM
//!   is not shipped (E1.1-10).
//! - Lengths of plaintext and associated data are public.
//! - A CT harness over this wrapper on x86_64 and aarch64 is E1.8 / E13.2
//!   work (ADR-0079, "Rules for every pinned crate"); none runs yet.

use aes_gcm_siv::aead::{AeadInOut, KeyInit};
use aes_gcm_siv::{Aes256GcmSiv as Inner, Nonce as InnerNonce, Tag as InnerTag};
use core::fmt;
use zeroize::{Zeroize, Zeroizing};

use crate::Error;
use crate::alg::{Algorithm, AlgorithmId, Function, sealed};

/// Length of an AES-256-GCM-SIV key in bytes.
pub const KEY_LEN: usize = 32;
/// Length of an AES-256-GCM-SIV nonce in bytes.
pub const NONCE_LEN: usize = 12;
/// Length of an AES-256-GCM-SIV tag in bytes.
pub const TAG_LEN: usize = 16;
/// The longest plaintext RFC 8452 §6 allows, in bytes (2^36).
pub const P_MAX: u64 = 1 << 36;

/// A 256-bit symmetric key, wiped on drop.
pub struct Key256(Zeroizing<[u8; KEY_LEN]>);

impl Key256 {
    /// Takes the key out of `bytes` and wipes `bytes`. The caller's buffer is
    /// wiped; stack copies made on the way, and by moving the returned key,
    /// are not (see "Wiping" in the module documentation).
    pub fn take_from(bytes: &mut [u8; KEY_LEN]) -> Self {
        let key = Self(Zeroizing::new(*bytes));
        bytes.zeroize();
        key
    }

    /// Copies the key from `bytes`, which must be exactly [`KEY_LEN`] long.
    /// The caller still owns, and must wipe, `bytes`. Stack copies are not
    /// wiped (see "Wiping" in the module documentation).
    pub fn from_slice(bytes: &[u8]) -> Result<Self, Error> {
        let arr: &[u8; KEY_LEN] = bytes.try_into().map_err(|_| Error::Length)?;
        Ok(Self(Zeroizing::new(*arr)))
    }

    /// The key bytes, for wrappers in this crate only.
    pub(crate) fn as_bytes(&self) -> &[u8; KEY_LEN] {
        &self.0
    }

    /// A zero-filled key that a KDF writes into.
    pub(crate) fn zeroed() -> Self {
        Self(Zeroizing::new([0u8; KEY_LEN]))
    }

    /// Mutable key bytes, for a KDF in this crate to write the key in place.
    pub(crate) fn as_mut_bytes(&mut self) -> &mut [u8; KEY_LEN] {
        &mut self.0
    }
}

impl fmt::Debug for Key256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key256(..)")
    }
}

/// An AEAD behind an algorithm id (D-044).
pub trait Aead: Algorithm {
    /// The key type.
    type Key;
    /// The nonce type.
    type Nonce;
    /// The tag type.
    type Tag;

    /// Encrypts `buf` in place and returns the tag.
    fn seal_in_place(
        key: &Self::Key,
        nonce: &Self::Nonce,
        aad: &[u8],
        buf: &mut [u8],
    ) -> Result<Self::Tag, Error>;

    /// Checks `tag` and decrypts `buf` in place. On failure `buf` is zeroed
    /// and [`Error::Aead`] is returned.
    fn open_in_place(
        key: &Self::Key,
        nonce: &Self::Nonce,
        aad: &[u8],
        buf: &mut [u8],
        tag: &Self::Tag,
    ) -> Result<(), Error>;

    /// Encrypts `plaintext` and returns `ciphertext ‖ tag`.
    fn seal(
        key: &Self::Key,
        nonce: &Self::Nonce,
        aad: &[u8],
        plaintext: &[u8],
    ) -> Result<Vec<u8>, Error>;

    /// Checks and decrypts `ciphertext ‖ tag`. The plaintext is wiped when
    /// the returned buffer drops.
    fn open(
        key: &Self::Key,
        nonce: &Self::Nonce,
        aad: &[u8],
        sealed: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>, Error>;
}

/// AES-256-GCM-SIV (RFC 8452), the one AEAD (D-009).
#[derive(Clone, Copy, Debug)]
pub struct Aes256GcmSiv;

impl sealed::Sealed for Aes256GcmSiv {}

impl Algorithm for Aes256GcmSiv {
    const ID: AlgorithmId = AlgorithmId::new(Function::Aead, "AES-256-GCM-SIV");
}

impl Aead for Aes256GcmSiv {
    type Key = Key256;
    type Nonce = [u8; NONCE_LEN];
    type Tag = [u8; TAG_LEN];

    fn seal_in_place(
        key: &Key256,
        nonce: &[u8; NONCE_LEN],
        aad: &[u8],
        buf: &mut [u8],
    ) -> Result<[u8; TAG_LEN], Error> {
        let cipher = Inner::new(key.as_bytes().into());
        let tag = cipher
            .encrypt_inout_detached(&InnerNonce::from(*nonce), aad, buf.into())
            .map_err(|_| Error::Aead)?;
        Ok(tag.into())
    }

    fn open_in_place(
        key: &Key256,
        nonce: &[u8; NONCE_LEN],
        aad: &[u8],
        buf: &mut [u8],
        tag: &[u8; TAG_LEN],
    ) -> Result<(), Error> {
        // RFC 8452 §6: a ciphertext is never longer than P_MAX. The library
        // checks C_MAX (P_MAX + 16), so refuse the gap here.
        if buf.len() as u64 > P_MAX {
            buf.zeroize();
            return Err(Error::Aead);
        }
        let cipher = Inner::new(key.as_bytes().into());
        let tag = InnerTag::from(*tag);
        match cipher.decrypt_inout_detached(
            &InnerNonce::from(*nonce),
            aad,
            (&mut *buf).into(),
            &tag,
        ) {
            Ok(()) => Ok(()),
            Err(_) => {
                buf.zeroize();
                Err(Error::Aead)
            }
        }
    }

    fn seal(
        key: &Key256,
        nonce: &[u8; NONCE_LEN],
        aad: &[u8],
        plaintext: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let total = plaintext.len().checked_add(TAG_LEN).ok_or(Error::Length)?;
        // One allocation at full size: no reallocation can leave a copy of
        // the plaintext in freed memory. Wiped if sealing fails.
        let mut out = Zeroizing::new(Vec::with_capacity(total));
        out.extend_from_slice(plaintext);
        let tag = Self::seal_in_place(key, nonce, aad, &mut out)?;
        out.extend_from_slice(&tag);
        Ok(core::mem::take(&mut *out))
    }

    fn open(
        key: &Key256,
        nonce: &[u8; NONCE_LEN],
        aad: &[u8],
        sealed: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>, Error> {
        // RFC 8452 §6: no valid seal is longer than P_MAX plus the tag. The
        // library checks C_MAX, which allows 16 bytes more; the tag would
        // fail anyway, but refuse them before any decryption.
        if sealed.len() as u64 > P_MAX + TAG_LEN as u64 {
            return Err(Error::Aead);
        }
        let ct_len = sealed.len().checked_sub(TAG_LEN).ok_or(Error::Aead)?;
        let (ct, tag) = sealed.split_at(ct_len);
        let tag: &[u8; TAG_LEN] = tag.try_into().map_err(|_| Error::Aead)?;
        let mut out = Zeroizing::new(ct.to_vec());
        Self::open_in_place(key, nonce, aad, &mut out, tag)?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> Key256 {
        let mut k = [7u8; KEY_LEN];
        Key256::take_from(&mut k)
    }

    #[test]
    fn take_from_wipes_the_source() {
        let mut k = [0xA5u8; KEY_LEN];
        let key = Key256::take_from(&mut k);
        assert_eq!(k, [0u8; KEY_LEN]);
        assert_eq!(key.as_bytes(), &[0xA5u8; KEY_LEN]);
    }

    #[test]
    fn from_slice_checks_length() {
        assert_eq!(Key256::from_slice(&[0u8; 31]).unwrap_err(), Error::Length);
        assert_eq!(Key256::from_slice(&[0u8; 33]).unwrap_err(), Error::Length);
        assert!(Key256::from_slice(&[0u8; 32]).is_ok());
    }

    #[test]
    fn debug_hides_the_key() {
        assert_eq!(format!("{:?}", key()), "Key256(..)");
    }

    #[test]
    fn round_trip() {
        let n = [1u8; NONCE_LEN];
        let sealed = Aes256GcmSiv::seal(&key(), &n, b"aad", b"hello").unwrap();
        assert_eq!(sealed.len(), 5 + TAG_LEN);
        let pt = Aes256GcmSiv::open(&key(), &n, b"aad", &sealed).unwrap();
        assert_eq!(&pt[..], b"hello");
    }

    #[test]
    fn failed_open_in_place_zeroes_the_buffer() {
        let n = [1u8; NONCE_LEN];
        let mut buf = *b"a secret plaintext";
        let mut tag = Aes256GcmSiv::seal_in_place(&key(), &n, b"", &mut buf).unwrap();
        tag[0] ^= 1;
        let err = Aes256GcmSiv::open_in_place(&key(), &n, b"", &mut buf, &tag).unwrap_err();
        assert_eq!(err, Error::Aead);
        assert!(buf.iter().all(|&b| b == 0));
    }

    #[test]
    fn every_change_fails() {
        let n = [2u8; NONCE_LEN];
        let sealed = Aes256GcmSiv::seal(&key(), &n, b"aad", b"payload").unwrap();
        for i in 0..sealed.len() {
            let mut bad = sealed.clone();
            bad[i] ^= 0x80;
            assert_eq!(
                Aes256GcmSiv::open(&key(), &n, b"aad", &bad).unwrap_err(),
                Error::Aead
            );
        }
        assert_eq!(
            Aes256GcmSiv::open(&key(), &n, b"aaD", &sealed).unwrap_err(),
            Error::Aead
        );
        assert_eq!(
            Aes256GcmSiv::open(&key(), &[3u8; NONCE_LEN], b"aad", &sealed).unwrap_err(),
            Error::Aead
        );
        let mut other = [8u8; KEY_LEN];
        assert_eq!(
            Aes256GcmSiv::open(&Key256::take_from(&mut other), &n, b"aad", &sealed).unwrap_err(),
            Error::Aead
        );
    }

    #[test]
    fn short_input_fails_without_panic() {
        let n = [0u8; NONCE_LEN];
        for len in 0..TAG_LEN {
            assert_eq!(
                Aes256GcmSiv::open(&key(), &n, b"", &vec![0u8; len]).unwrap_err(),
                Error::Aead
            );
        }
    }

    #[test]
    fn id() {
        assert_eq!(Aes256GcmSiv::ID.function(), Function::Aead);
        assert_eq!(Aes256GcmSiv::ID.name(), "AES-256-GCM-SIV");
    }
}
