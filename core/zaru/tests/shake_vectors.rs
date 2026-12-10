// SPDX-License-Identifier: Apache-2.0

//! FIPS 202 SHAKE256 known-answer tests: the NIST CAVP byte-oriented files
//! `SHAKE256ShortMsg.rsp`, `SHAKE256LongMsg.rsp`, `SHAKE256VariableOut.rsp`
//! and `SHAKE256Monte.rsp` (`tests/vectors/nist-cavp/`, verbatim).
//!
//! ADR-0079 has every file run through both Keccak copies in the graph:
//! - `zaru::kdf::shake256`, on `shake 0.1.0` / `keccak 0.2.2` (our code);
//! - `sha3 0.10.9` / `keccak 0.1.6`, the Keccak under SLH-DSA (`fips205`).

mod common;

use common::{hex, vector};
use sha3::digest::{ExtendableOutput as _, Update as _, XofReader as _};

type Xof = fn(&[u8], &mut [u8]);

fn via_zaru(input: &[u8], out: &mut [u8]) {
    zaru::kdf::shake256(input, out);
}

fn via_sha3_0_10(input: &[u8], out: &mut [u8]) {
    let mut h = sha3::Shake256::default();
    h.update(input);
    h.finalize_xof().read(out);
}

const BOTH: [(&str, Xof); 2] = [
    ("zaru/keccak 0.2.2", via_zaru),
    ("sha3 0.10/keccak 0.1.6", via_sha3_0_10),
];

/// `Key = value` records of a CAVP `.rsp` file, one map per blank-line
/// separated block, with the current `[Outputlen = n]` header (if any)
/// added as `HeaderOutputlen`.
fn records(file: &str) -> Vec<Vec<(String, String)>> {
    let text = vector(file);
    let mut out = Vec::new();
    let mut cur: Vec<(String, String)> = Vec::new();
    let mut header_len: Option<String> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('#') {
            continue;
        }
        if line.is_empty() {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            continue;
        }
        if let Some(h) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            if let Some((k, v)) = h.split_once(" = ")
                && k == "Outputlen"
            {
                header_len = Some(v.to_string());
            }
            continue;
        }
        let (k, v) = line
            .split_once(" = ")
            .unwrap_or_else(|| panic!("{file}: {line}"));
        if cur.is_empty()
            && let Some(h) = &header_len
        {
            cur.push(("HeaderOutputlen".into(), h.clone()));
        }
        cur.push((k.to_string(), v.to_string()));
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn get<'a>(r: &'a [(String, String)], k: &str) -> Option<&'a str> {
    r.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str())
}

/// ShortMsg and LongMsg: `Len` (bits), `Msg`, `Output`, under a fixed
/// `[Outputlen = 256]` header.
fn msg_file(file: &str, want_count: usize) {
    let recs: Vec<_> = records(file)
        .into_iter()
        .filter(|r| get(r, "Msg").is_some())
        .collect();
    assert_eq!(recs.len(), want_count, "{file}: record count");
    for (name, xof) in BOTH {
        for r in &recs {
            let len_bits: usize = get(r, "Len").unwrap().parse().unwrap();
            assert_eq!(len_bits % 8, 0, "byte-oriented file");
            let msg = hex(get(r, "Msg").unwrap());
            let msg = &msg[..len_bits / 8]; // Len = 0 is written as Msg = 00
            let want = hex(get(r, "Output").unwrap());
            let out_bits: usize = get(r, "HeaderOutputlen").unwrap().parse().unwrap();
            assert_eq!(want.len() * 8, out_bits);
            let mut got = vec![0u8; want.len()];
            xof(msg, &mut got);
            assert_eq!(got, want, "{file} via {name}, Len = {len_bits}");
        }
    }
}

#[test]
fn cavp_shake256_short_msg() {
    msg_file("nist-cavp/SHAKE256ShortMsg.rsp", 273);
}

#[test]
fn cavp_shake256_long_msg() {
    msg_file("nist-cavp/SHAKE256LongMsg.rsp", 100);
}

#[test]
fn cavp_shake256_variable_out() {
    let recs: Vec<_> = records("nist-cavp/SHAKE256VariableOut.rsp")
        .into_iter()
        .filter(|r| get(r, "Msg").is_some())
        .collect();
    assert_eq!(recs.len(), 1246);
    for (name, xof) in BOTH {
        for r in &recs {
            let out_bits: usize = get(r, "Outputlen").unwrap().parse().unwrap();
            assert_eq!(out_bits % 8, 0);
            let msg = hex(get(r, "Msg").unwrap());
            let want = hex(get(r, "Output").unwrap());
            assert_eq!(want.len() * 8, out_bits);
            let mut got = vec![0u8; want.len()];
            xof(&msg, &mut got);
            assert_eq!(
                got,
                want,
                "VariableOut via {name}, COUNT = {}",
                get(r, "COUNT").unwrap()
            );
        }
    }
}

/// The SHA3VS Monte Carlo test for SHAKE, byte-oriented: 100 checkpoints
/// of 1000 chained calls, where each output length comes from the last two
/// bytes of the previous output.
#[test]
fn cavp_shake256_monte() {
    let text = vector("nist-cavp/SHAKE256Monte.rsp");
    let field = |k: &str| -> usize {
        let pat = format!("[{k} = ");
        let s = text.find(&pat).unwrap() + pat.len();
        text[s..s + text[s..].find(']').unwrap()]
            .trim()
            .parse()
            .unwrap()
    };
    let min_bytes = field("Minimum Output Length (bits)") / 8;
    let max_bytes = field("Maximum Output Length (bits)") / 8;
    let recs = records("nist-cavp/SHAKE256Monte.rsp");
    let seed = hex(get(
        recs.iter().find(|r| get(r, "Msg").is_some()).unwrap(),
        "Msg",
    )
    .unwrap());
    let checkpoints: Vec<_> = recs.iter().filter(|r| get(r, "COUNT").is_some()).collect();
    assert_eq!(checkpoints.len(), 100);
    let range = max_bytes - min_bytes + 1;
    for (name, xof) in BOTH {
        let mut out_len = max_bytes;
        let mut output = seed.clone();
        for cp in &checkpoints {
            for _ in 0..1000 {
                let mut msg = [0u8; 16];
                let n = output.len().min(16);
                msg[..n].copy_from_slice(&output[..n]);
                let mut next = vec![0u8; out_len];
                xof(&msg, &mut next);
                output = next;
                let r = u16::from_be_bytes([output[output.len() - 2], output[output.len() - 1]]);
                out_len = min_bytes + (r as usize % range);
            }
            assert_eq!(
                output,
                hex(get(cp, "Output").unwrap()),
                "Monte via {name}, COUNT = {}",
                get(cp, "COUNT").unwrap()
            );
        }
    }
}
