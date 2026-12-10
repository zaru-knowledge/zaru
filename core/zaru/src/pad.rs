// SPDX-License-Identifier: Apache-2.0

//! Padding records to size buckets (`docs/architecture.md`, Vault, write
//! step 2; threat model S-5). The size bucket is a stated leak; nothing
//! finer is.
//!
//! [`SizeBuckets`] pads to the smallest of 4 KiB, 64 KiB, 1 MiB and 16 MiB
//! that fits. The padded form is
//!
//! ```text
//! u32be(len(data)) ‖ data ‖ zero bytes up to the bucket size
//! ```
//!
//! and padding is applied to the plaintext before encryption, so a sealed
//! record is the bucket size plus the AEAD tag (and the envelope header of
//! E1.5). The owner approved these choices (owner queue E1.4-1, card
//! HAG-81, 2026-12-10): powers of two ("KB" is 1,024 bytes), the 4-byte
//! length prefix, and the bucket counting the padded plaintext. It is not a
//! frozen format until E0.9 and E1.8 publish it.
//!
//! # Wiping
//!
//! Padded and unpadded data are returned in [`Zeroizing`] buffers,
//! allocated once at full size.
//!
//! # Constant time
//!
//! The bucket, and so the coarse length, is public by design. Unpadding
//! runs only after the AEAD has authenticated the record, so it is no
//! padding oracle, and its timing needs no constant-time guarantee. The
//! code makes none: the length checks return early, and the compiler may
//! shorten the zero-tail fold.

use zeroize::Zeroizing;

use crate::Error;
use crate::alg::{Algorithm, AlgorithmId, Function, sealed};

/// The vault size buckets in bytes, smallest first.
pub const BUCKETS: [usize; 4] = [4 << 10, 64 << 10, 1 << 20, 16 << 20];

/// Bytes of the length prefix.
pub const PREFIX_LEN: usize = 4;

/// The largest record [`SizeBuckets`] accepts.
pub const MAX_DATA_LEN: usize = BUCKETS[BUCKETS.len() - 1] - PREFIX_LEN;

/// A padding scheme behind an algorithm id (D-044).
pub trait Padding: Algorithm {
    /// The padded length for `data_len` bytes of data.
    fn padded_len(data_len: usize) -> Result<usize, Error>;
    /// Pads `data`.
    fn pad(data: &[u8]) -> Result<Zeroizing<Vec<u8>>, Error>;
    /// Checks and removes the padding.
    fn unpad(padded: &[u8]) -> Result<Zeroizing<Vec<u8>>, Error>;
}

/// Padding to the four vault size buckets.
#[derive(Clone, Copy, Debug)]
pub struct SizeBuckets;

impl sealed::Sealed for SizeBuckets {}

impl Algorithm for SizeBuckets {
    const ID: AlgorithmId =
        AlgorithmId::new(Function::Padding, "size-buckets-4KiB-64KiB-1MiB-16MiB");
}

impl Padding for SizeBuckets {
    fn padded_len(data_len: usize) -> Result<usize, Error> {
        let need = data_len.checked_add(PREFIX_LEN).ok_or(Error::TooLarge)?;
        BUCKETS
            .iter()
            .copied()
            .find(|&b| need <= b)
            .ok_or(Error::TooLarge)
    }

    fn pad(data: &[u8]) -> Result<Zeroizing<Vec<u8>>, Error> {
        let total = Self::padded_len(data.len())?;
        let len = u32::try_from(data.len()).map_err(|_| Error::TooLarge)?;
        let mut out = Zeroizing::new(Vec::with_capacity(total));
        out.extend_from_slice(&len.to_be_bytes());
        out.extend_from_slice(data);
        out.resize(total, 0);
        Ok(out)
    }

    fn unpad(padded: &[u8]) -> Result<Zeroizing<Vec<u8>>, Error> {
        if !BUCKETS.contains(&padded.len()) {
            return Err(Error::Padding);
        }
        let (prefix, rest) = padded.split_at(PREFIX_LEN);
        let prefix: [u8; PREFIX_LEN] = prefix.try_into().map_err(|_| Error::Padding)?;
        let len = usize::try_from(u32::from_be_bytes(prefix)).map_err(|_| Error::Padding)?;
        if len > rest.len() {
            return Err(Error::Padding);
        }
        let (data, tail) = rest.split_at(len);
        // The record must use the smallest bucket that fits, and the tail
        // must be all zero: one encoding per record.
        if Self::padded_len(len)? != padded.len() {
            return Err(Error::Padding);
        }
        if tail.iter().fold(0u8, |acc, &b| acc | b) != 0 {
            return Err(Error::Padding);
        }
        let mut out = Zeroizing::new(Vec::with_capacity(len));
        out.extend_from_slice(data);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bucket_edges() {
        let cases = [
            (0, 4096),
            (4092, 4096),
            (4093, 65536),
            (65532, 65536),
            (65533, 1 << 20),
            ((1 << 20) - 4, 1 << 20),
            ((1 << 20) - 3, 16 << 20),
            (MAX_DATA_LEN, 16 << 20),
        ];
        for (n, want) in cases {
            assert_eq!(SizeBuckets::padded_len(n).unwrap(), want, "len {n}");
        }
        assert_eq!(
            SizeBuckets::padded_len(MAX_DATA_LEN + 1),
            Err(Error::TooLarge)
        );
        assert_eq!(SizeBuckets::padded_len(usize::MAX), Err(Error::TooLarge));
    }

    #[test]
    fn round_trip_at_edges() {
        for n in [
            0usize,
            1,
            4092,
            4093,
            65532,
            65533,
            (1 << 20) - 4,
            (1 << 20) - 3,
        ] {
            let data: Vec<u8> = (0..n).map(|i| (i % 251) as u8 + 1).collect();
            let p = SizeBuckets::pad(&data).unwrap();
            assert_eq!(p.len(), SizeBuckets::padded_len(n).unwrap());
            assert_eq!(&p[..4], &(n as u32).to_be_bytes());
            assert_eq!(&SizeBuckets::unpad(&p).unwrap()[..], &data[..]);
        }
    }

    #[test]
    fn largest_record() {
        let data = vec![0xFFu8; MAX_DATA_LEN];
        let p = SizeBuckets::pad(&data).unwrap();
        assert_eq!(p.len(), 16 << 20);
        assert_eq!(SizeBuckets::unpad(&p).unwrap().len(), MAX_DATA_LEN);
        assert_eq!(
            SizeBuckets::pad(&vec![0u8; MAX_DATA_LEN + 1]).unwrap_err(),
            Error::TooLarge
        );
    }

    #[test]
    fn unpad_rejects_malformed() {
        let good = SizeBuckets::pad(b"abc").unwrap();
        // Not a bucket size.
        assert_eq!(
            SizeBuckets::unpad(&good[..4095]).unwrap_err(),
            Error::Padding
        );
        assert_eq!(SizeBuckets::unpad(&[]).unwrap_err(), Error::Padding);
        // Non-zero tail byte.
        let mut bad = good.clone();
        bad[4095] = 1;
        assert_eq!(SizeBuckets::unpad(&bad).unwrap_err(), Error::Padding);
        // Length larger than the bucket.
        let mut bad = good.clone();
        bad[..4].copy_from_slice(&5000u32.to_be_bytes());
        assert_eq!(SizeBuckets::unpad(&bad).unwrap_err(), Error::Padding);
        // A short record in a bigger bucket than needed.
        let mut big = vec![0u8; 65536];
        big[..4].copy_from_slice(&3u32.to_be_bytes());
        assert_eq!(SizeBuckets::unpad(&big).unwrap_err(), Error::Padding);
    }

    #[test]
    fn id() {
        assert_eq!(SizeBuckets::ID.function(), Function::Padding);
    }
}
