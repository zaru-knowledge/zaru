// SPDX-License-Identifier: Apache-2.0

//! A record through the whole symmetric layer: pad, seal, open, unpad, at
//! every size bucket (red-team check 1 of E1.4, N7). Pins the claim in
//! `zaru::pad` that a sealed record is the bucket size plus the tag.
//!
//! Also holds the AES-256-GCM-SIV throughput measurement at the bucket
//! sizes that ADR-0079 benchmark item 6 names (N8). It is `#[ignore]`d and
//! prints timings; it asserts nothing about speed. Run it with
//!
//! ```text
//! cargo test --release --test record_round_trip -- --ignored --nocapture
//! ```
//!
//! for the hardware path, and with
//! `RUSTFLAGS='--cfg aes_backend="soft" --cfg polyval_backend="soft"'`
//! added for the forced software path.

use std::time::Instant;
use zaru::aead::{Aead, Aes256GcmSiv, KEY_LEN, Key256, NONCE_LEN, TAG_LEN};
use zaru::pad::{BUCKETS, MAX_DATA_LEN, PREFIX_LEN, Padding, SizeBuckets};

fn key() -> Key256 {
    let mut k = [0x5Au8; KEY_LEN];
    Key256::take_from(&mut k)
}

#[test]
fn pad_seal_open_unpad_at_every_bucket() {
    let key = key();
    let nonce = [9u8; NONCE_LEN];
    let mut prev = 0usize;
    for &bucket in BUCKETS.iter() {
        // The smallest and the largest record that use this bucket.
        let lens = [
            prev.saturating_sub(PREFIX_LEN) + usize::from(prev > 0),
            bucket - PREFIX_LEN,
        ];
        for len in lens {
            let data: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
            let padded = SizeBuckets::pad(&data).unwrap();
            assert_eq!(padded.len(), bucket, "len {len}");
            let sealed = Aes256GcmSiv::seal(&key, &nonce, b"record", &padded).unwrap();
            assert_eq!(sealed.len(), bucket + TAG_LEN, "len {len}");
            let opened = Aes256GcmSiv::open(&key, &nonce, b"record", &sealed).unwrap();
            let unpadded = SizeBuckets::unpad(&opened).unwrap();
            assert_eq!(&unpadded[..], &data[..], "len {len}");
        }
        prev = bucket;
    }
    assert_eq!(prev - PREFIX_LEN, MAX_DATA_LEN);
}

#[test]
#[ignore = "measurement, not a check: run by hand with --release (ADR-0079 benchmark item 6)"]
fn aead_throughput_at_bucket_sizes() {
    let key = key();
    let nonce = [1u8; NONCE_LEN];
    for &bucket in BUCKETS.iter() {
        let data = vec![0xC3u8; bucket];
        let rounds = (64usize << 20) / bucket;
        let start = Instant::now();
        let mut sealed = Vec::new();
        for _ in 0..rounds {
            sealed = Aes256GcmSiv::seal(&key, &nonce, b"", &data).unwrap();
        }
        let seal_s = start.elapsed().as_secs_f64();
        let start = Instant::now();
        for _ in 0..rounds {
            let _ = Aes256GcmSiv::open(&key, &nonce, b"", &sealed).unwrap();
        }
        let open_s = start.elapsed().as_secs_f64();
        let mib = (rounds * bucket) as f64 / f64::from(1u32 << 20);
        println!(
            "bucket {bucket:>8} B: seal {:>8.1} MiB/s, open {:>8.1} MiB/s",
            mib / seal_s,
            mib / open_s
        );
    }
}
