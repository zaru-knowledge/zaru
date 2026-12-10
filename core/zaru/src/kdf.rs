// SPDX-License-Identifier: Apache-2.0

//! Key derivation: a SHAKE256 KDF (FIPS 202; D-005, D-009) and Argon2id
//! (RFC 9106) for the recovery-kit passphrase only.
//!
//! Wraps `shake =0.1.0` on `keccak =0.2.2` and `argon2 =0.6.0` (ADR-0079).
//!
//! # The SHAKE256 KDF
//!
//! [`Shake256Kdf::derive`] computes
//!
//! ```text
//! SHAKE256( enc(label) ‖ enc(input_1) ‖ … ‖ enc(input_n) ‖ u64be(out_len) )
//! ```
//!
//! where `enc(x) = u64be(len(x)) ‖ x`. The framing is injective, so no two
//! different (label, inputs) lists hash the same bytes, and the output
//! length is bound in, so a 32-byte output is not a prefix of a 64-byte
//! one. This encoding is pending the owner's answer (owner queue E1.4-2) and
//! E0.9's exact formulas; it is not a frozen format until then.
//!
//! [`shake256`] is the raw FIPS 202 function, used for the vectors and by
//! callers whose formula the spec gives byte for byte.
//!
//! # Argon2id
//!
//! [`Argon2id`] hardens a low-entropy passphrase. The parameters are not
//! chosen here: they are a security and UX trade-off for E0.9 and the owner
//! (ADR-0079), and there is no default. `argon2 0.6.0` frees its memory
//! matrix without wiping it (upstream RustCrypto/password-hashes #957), so
//! this wrapper allocates the matrix itself and wipes it before returning
//! (ADR-0079, E1.1-5).
//!
//! # Wiping
//!
//! The `shake` `zeroize` feature wipes the Keccak state of the hasher and
//! the reader on drop. Outputs are written into caller buffers; the
//! [`Shake256Kdf::derive_key`] convenience writes straight into a
//! [`Key256`]. Argon2id's matrix is wiped by this wrapper.
//!
//! # Constant time
//!
//! - Keccak-f\[1600\] has no secret-dependent branches or tables
//!   (`keccak/src/backends/soft.rs`); the ARMv8 SHA-3 instructions are picked
//!   at run time, and `--cfg keccak_backend="soft"` forces the software path.
//!   Input lengths are public.
//! - Argon2id is not constant time by design: the second half of each pass
//!   uses data-dependent memory access (the Argon2d part of RFC 9106), so
//!   code on the same device may learn something through cache timing.
//!   ADR-0079 passes this to E0.9 with the parameter question.

use argon2::{Algorithm as A2Algorithm, Argon2, Block, Params, Version};
use shake::Shake256;
use shake::digest::{ExtendableOutput, Update, XofReader};
use zeroize::{Zeroize, Zeroizing};

use crate::Error;
use crate::aead::Key256;
use crate::alg::{Algorithm, AlgorithmId, Function};

/// The raw SHAKE256 extendable-output function (FIPS 202): fills `out` with
/// SHAKE256(`input`).
pub fn shake256(input: &[u8], out: &mut [u8]) {
    let mut h = Shake256::default();
    h.update(input);
    h.finalize_xof().read(out);
}

/// A KDF over high-entropy key material, behind an algorithm id (D-044).
pub trait Kdf: Algorithm {
    /// Derives `out.len()` bytes from `inputs` under the domain `label`.
    /// `label` must not be empty and `out` must not be empty.
    fn derive(label: &[u8], inputs: &[&[u8]], out: &mut [u8]) -> Result<(), Error>;

    /// Derives a 256-bit key; see [`Kdf::derive`].
    fn derive_key(label: &[u8], inputs: &[&[u8]]) -> Result<Key256, Error> {
        let mut key = Key256::zeroed();
        Self::derive(label, inputs, key.as_mut_bytes())?;
        Ok(key)
    }
}

/// The SHAKE256 KDF, the one KDF (D-009: "KDFs are built on SHAKE256").
#[derive(Clone, Copy, Debug)]
pub struct Shake256Kdf;

impl Algorithm for Shake256Kdf {
    const ID: AlgorithmId = AlgorithmId::new(Function::Kdf, "SHAKE256-KDF");
}

fn absorb_framed(h: &mut Shake256, part: &[u8]) {
    h.update(&(part.len() as u64).to_be_bytes());
    h.update(part);
}

impl Kdf for Shake256Kdf {
    fn derive(label: &[u8], inputs: &[&[u8]], out: &mut [u8]) -> Result<(), Error> {
        if label.is_empty() || out.is_empty() {
            return Err(Error::Length);
        }
        let mut h = Shake256::default();
        absorb_framed(&mut h, label);
        for part in inputs {
            absorb_framed(&mut h, part);
        }
        h.update(&(out.len() as u64).to_be_bytes());
        h.finalize_xof().read(out);
        Ok(())
    }
}

/// Argon2id cost parameters. No default: E0.9 and the owner set the values
/// (ADR-0079), and every value offered must meet the floor E0.9 sets
/// (D-045).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Argon2idParams {
    /// Memory in KiB (the RFC 9106 `m`).
    pub memory_kib: u32,
    /// Passes over memory (the RFC 9106 `t`).
    pub passes: u32,
    /// Lanes (the RFC 9106 `p`). They run one after another: the `argon2`
    /// `parallel` feature is off.
    pub lanes: u32,
}

/// Hardens a low-entropy passphrase, behind an algorithm id (D-044).
pub trait PassphraseHash: Algorithm {
    /// Cost parameters.
    type Params;

    /// Fills `out` from `passphrase` and `salt` under `params`.
    fn hash(
        passphrase: &[u8],
        salt: &[u8],
        params: &Self::Params,
        out: &mut [u8],
    ) -> Result<(), Error>;
}

/// Argon2id, version 0x13 (RFC 9106), the kit passphrase hash only.
#[derive(Clone, Copy, Debug)]
pub struct Argon2id;

impl Algorithm for Argon2id {
    const ID: AlgorithmId = AlgorithmId::new(Function::PassphraseHash, "Argon2id");
}

impl PassphraseHash for Argon2id {
    type Params = Argon2idParams;

    fn hash(
        passphrase: &[u8],
        salt: &[u8],
        params: &Argon2idParams,
        out: &mut [u8],
    ) -> Result<(), Error> {
        let (ctx, blocks) = argon2id_context(b"", b"", params, out.len())?;
        let mut memory = Zeroizing::new(alloc_blocks(blocks)?);
        argon2id_into(&ctx, passphrase, salt, out, &mut memory)
    }
}

/// Builds the Argon2id context and returns the number of 1 KiB blocks the
/// caller must provide.
fn argon2id_context<'k>(
    secret: &'k [u8],
    associated_data: &[u8],
    p: &Argon2idParams,
    out_len: usize,
) -> Result<(Argon2<'k>, usize), Error> {
    let mut b = argon2::ParamsBuilder::new();
    b.m_cost(p.memory_kib)
        .t_cost(p.passes)
        .p_cost(p.lanes)
        .output_len(out_len);
    if !associated_data.is_empty() {
        b.data(argon2::AssociatedData::new(associated_data).map_err(|_| Error::Params)?);
    }
    let params: Params = b.build().map_err(|_| Error::Params)?;
    let blocks = params.block_count();
    let ctx = if secret.is_empty() {
        Argon2::new(A2Algorithm::Argon2id, Version::V0x13, params)
    } else {
        Argon2::new_with_secret(secret, A2Algorithm::Argon2id, Version::V0x13, params)
            .map_err(|_| Error::Params)?
    };
    Ok((ctx, blocks))
}

fn alloc_blocks(n: usize) -> Result<Vec<Block>, Error> {
    let mut v = Vec::new();
    v.try_reserve_exact(n).map_err(|_| Error::Params)?;
    v.resize(n, Block::new());
    Ok(v)
}

/// Runs Argon2id in `memory` and wipes `memory` before returning, on success
/// and on failure. On failure `out` is wiped too.
fn argon2id_into(
    ctx: &Argon2<'_>,
    passphrase: &[u8],
    salt: &[u8],
    out: &mut [u8],
    memory: &mut [Block],
) -> Result<(), Error> {
    let r = ctx.hash_password_into_with_memory(passphrase, salt, out, &mut *memory);
    memory.iter_mut().for_each(Zeroize::zeroize);
    r.map_err(|_| {
        out.zeroize();
        Error::Params
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        let s: String = s.split_whitespace().collect();
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    /// RFC 9106 §5.3, the Argon2id test vector, copied from the RFC text.
    #[test]
    fn rfc9106_argon2id_vector() {
        let pwd = [0x01u8; 32];
        let salt = [0x02u8; 16];
        let secret = [0x03u8; 8];
        let ad = [0x04u8; 12];
        let want = hex("0d 64 0d f5 8d 78 76 6c 08 c0 37 a3 4a 8b 53 c9 d0
             1e f0 45 2d 75 b6 5e b5 25 20 e9 6b 01 e6 59");
        let p = Argon2idParams {
            memory_kib: 32,
            passes: 3,
            lanes: 4,
        };
        let (ctx, n) = argon2id_context(&secret, &ad, &p, 32).unwrap();
        let mut mem = alloc_blocks(n).unwrap();
        let mut out = [0u8; 32];
        argon2id_into(&ctx, &pwd, &salt, &mut out, &mut mem).unwrap();
        assert_eq!(out.to_vec(), want);
        // The wrapper wiped the memory matrix (ADR-0079, E1.1-5).
        assert!(mem.iter().all(|b| b.as_ref().iter().all(|&w| w == 0)));
    }

    #[test]
    fn argon2id_public_api_is_deterministic_and_salted() {
        let p = Argon2idParams {
            memory_kib: 64,
            passes: 1,
            lanes: 1,
        };
        let mut a = [0u8; 32];
        let mut b = [0u8; 32];
        let mut c = [0u8; 32];
        Argon2id::hash(b"passphrase", b"saltsalt", &p, &mut a).unwrap();
        Argon2id::hash(b"passphrase", b"saltsalt", &p, &mut b).unwrap();
        Argon2id::hash(b"passphrase", b"saltsal2", &p, &mut c).unwrap();
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn argon2id_refuses_bad_params() {
        let mut out = [0u8; 32];
        let bad = Argon2idParams {
            memory_kib: 1,
            passes: 1,
            lanes: 1,
        };
        assert_eq!(
            Argon2id::hash(b"p", b"saltsalt", &bad, &mut out),
            Err(Error::Params)
        );
        let ok = Argon2idParams {
            memory_kib: 64,
            passes: 1,
            lanes: 1,
        };
        assert_eq!(
            Argon2id::hash(b"p", b"short", &ok, &mut out),
            Err(Error::Params)
        );
    }

    #[test]
    fn shake256_empty_input() {
        // FIPS 202 / CAVP SHAKE256ShortMsg, Len = 0, first 32 bytes.
        let mut out = [0u8; 32];
        shake256(b"", &mut out);
        assert_eq!(
            out.to_vec(),
            hex("46b9dd2b0ba88d13233b3feb743eeb243fcd52ea62b81b82b50c27646ed5762f")
        );
    }

    #[test]
    fn kdf_matches_its_definition() {
        let mut want = [0u8; 40];
        let mut msg = Vec::new();
        for part in [&b"label"[..], b"ikm", b""] {
            msg.extend_from_slice(&(part.len() as u64).to_be_bytes());
            msg.extend_from_slice(part);
        }
        msg.extend_from_slice(&40u64.to_be_bytes());
        shake256(&msg, &mut want);
        let mut got = [0u8; 40];
        Shake256Kdf::derive(b"label", &[b"ikm", b""], &mut got).unwrap();
        assert_eq!(got, want);
    }

    #[test]
    fn kdf_separates_framing_label_and_length() {
        let d = |l: &[u8], i: &[&[u8]], n: usize| {
            let mut o = vec![0u8; n];
            Shake256Kdf::derive(l, i, &mut o).unwrap();
            o
        };
        assert_ne!(d(b"a", &[b"bc"], 32), d(b"a", &[b"b", b"c"], 32));
        assert_ne!(d(b"a", &[b"bc"], 32), d(b"ab", &[b"c"], 32));
        assert_ne!(d(b"x", &[b"k"], 32), d(b"y", &[b"k"], 32));
        assert_ne!(d(b"x", &[b"k"], 32)[..], d(b"x", &[b"k"], 64)[..32]);
        assert_ne!(d(b"x", &[], 32), d(b"x", &[b""], 32));
    }

    #[test]
    fn kdf_refuses_empty_label_or_output() {
        assert_eq!(
            Shake256Kdf::derive(b"", &[b"k"], &mut [0u8; 32]),
            Err(Error::Length)
        );
        assert_eq!(
            Shake256Kdf::derive(b"l", &[b"k"], &mut []),
            Err(Error::Length)
        );
    }

    #[test]
    fn derive_key_equals_derive() {
        let mut want = [0u8; 32];
        Shake256Kdf::derive(b"l", &[b"k"], &mut want).unwrap();
        let key = Shake256Kdf::derive_key(b"l", &[b"k"]).unwrap();
        assert_eq!(key.as_bytes(), &want);
    }

    #[test]
    fn ids() {
        assert_eq!(Shake256Kdf::ID.function(), Function::Kdf);
        assert_eq!(Argon2id::ID.function(), Function::PassphraseHash);
    }
}
