// SPDX-License-Identifier: Apache-2.0

//! Known-answer tests for `zaru::aead` from official sources, run through
//! the wrapper (ADR-0079: each wrapper carries its own copy of the vectors):
//!
//! - RFC 8452 Appendix C.2 (AEAD_AES_256_GCM_SIV) and C.3 (counter wrap),
//!   `tests/vectors/rfc8452/appendix-c2-c3.txt`, the RFC text verbatim;
//! - Wycheproof `aes_gcm_siv_test.json`, the 256-bit key group, valid and
//!   invalid cases.

mod common;

use common::{hex, vector};
use zaru::Error;
use zaru::aead::{Aead, Aes256GcmSiv, KEY_LEN, Key256, NONCE_LEN, TAG_LEN};

struct Case {
    key: Vec<u8>,
    nonce: Vec<u8>,
    aad: Vec<u8>,
    pt: Vec<u8>,
    result: Vec<u8>,
}

/// Parses the RFC 8452 appendix text: fields `Plaintext`, `AAD`, `Key`,
/// `Nonce` and `Result`, with hex continued on indented lines and page
/// breaks in between.
fn rfc8452_cases() -> Vec<Case> {
    let text = vector("rfc8452/appendix-c2-c3.txt");
    let mut all: Vec<Vec<(String, String)>> = Vec::new();
    let mut cur: Vec<(String, String)> = Vec::new();
    let mut last: Option<usize> = None;
    for raw in text.lines() {
        let line = raw.trim_end_matches(['\r', '\x0c']);
        if line.starts_with("Gueron, et al.") || line.starts_with("RFC 8452") {
            continue;
        }
        let is_field = line.starts_with("   ") && !line.starts_with("    ") && line.contains(" =");
        if is_field {
            let (name, value) = line.split_once(" =").unwrap();
            let name = name.trim().split(" (").next().unwrap().to_string();
            if name == "Plaintext" && !cur.is_empty() {
                all.push(std::mem::take(&mut cur));
            }
            cur.push((name, value.trim().to_string()));
            last = Some(cur.len() - 1);
            continue;
        }
        let t = line.trim();
        if !t.is_empty()
            && t.chars().all(|c| c.is_ascii_hexdigit())
            && line.starts_with("          ")
        {
            if let Some(i) = last {
                cur[i].1.push_str(t);
            }
        } else if !t.is_empty() {
            // A page break (blank lines and the skipped header) can split a
            // value; any other text ends it.
            last = None;
        }
    }
    if !cur.is_empty() {
        all.push(cur);
    }
    let mut cases = Vec::new();
    for c in all {
        let get = |k: &str| {
            c.iter()
                .find(|(n, _)| n == k)
                .map(|(_, v)| hex(v))
                .unwrap_or_else(|| panic!("field {k} missing"))
        };
        cases.push(Case {
            key: get("Key"),
            nonce: get("Nonce"),
            aad: get("AAD"),
            pt: get("Plaintext"),
            result: get("Result"),
        });
    }
    cases
}

fn key(bytes: &[u8]) -> Key256 {
    Key256::from_slice(bytes).unwrap()
}

#[test]
fn rfc8452_appendix_c2_c3() {
    let cases = rfc8452_cases();
    // C.2 has 24 AES-256 vectors and C.3 has 2.
    assert_eq!(cases.len(), 26);
    for (i, c) in cases.iter().enumerate() {
        assert_eq!(c.key.len(), KEY_LEN, "case {i}");
        assert_eq!(c.result.len(), c.pt.len() + TAG_LEN, "case {i}");
        let nonce: [u8; NONCE_LEN] = c.nonce.as_slice().try_into().unwrap();
        let k = key(&c.key);
        let sealed = Aes256GcmSiv::seal(&k, &nonce, &c.aad, &c.pt).unwrap();
        assert_eq!(sealed, c.result, "seal, case {i}");
        let opened = Aes256GcmSiv::open(&k, &nonce, &c.aad, &c.result).unwrap();
        assert_eq!(&opened[..], &c.pt[..], "open, case {i}");
    }
}

/// The fields of one Wycheproof test, read without a JSON library: every
/// test object in the file lists these keys with string values.
struct Wy {
    tc_id: u32,
    key: Vec<u8>,
    iv: Vec<u8>,
    aad: Vec<u8>,
    msg: Vec<u8>,
    ct: Vec<u8>,
    tag: Vec<u8>,
    valid: bool,
}

fn json_str(obj: &str, key: &str) -> String {
    let pat = format!("\"{key}\": \"");
    let start = obj.find(&pat).unwrap_or_else(|| panic!("{key} missing")) + pat.len();
    let end = obj[start..].find('"').unwrap();
    obj[start..start + end].to_string()
}

fn wycheproof_cases() -> Vec<Wy> {
    let text = vector("wycheproof/aes_gcm_siv_test.json");
    assert!(text.contains("\"algorithm\": \"AES-GCM-SIV\""));
    let mut out = Vec::new();
    for chunk in text.split("\"tcId\": ").skip(1) {
        let end = chunk.find('}').unwrap();
        let obj = &chunk[..end];
        let tc_id: u32 = obj[..obj.find(',').unwrap()].trim().parse().unwrap();
        let result = json_str(obj, "result");
        out.push(Wy {
            tc_id,
            key: hex(&json_str(obj, "key")),
            iv: hex(&json_str(obj, "iv")),
            aad: hex(&json_str(obj, "aad")),
            msg: hex(&json_str(obj, "msg")),
            ct: hex(&json_str(obj, "ct")),
            tag: hex(&json_str(obj, "tag")),
            valid: match result.as_str() {
                "valid" => true,
                "invalid" => false,
                other => panic!("tcId {tc_id}: unexpected result {other}"),
            },
        });
    }
    out
}

#[test]
fn wycheproof_aes_256_gcm_siv() {
    let all = wycheproof_cases();
    assert_eq!(all.len(), 202, "numberOfTests in the file header");
    let cases: Vec<&Wy> = all.iter().filter(|c| c.key.len() == KEY_LEN).collect();
    assert_eq!(cases.len(), 103);
    let (mut valid, mut invalid) = (0, 0);
    for c in cases {
        let k = key(&c.key);
        let mut sealed = c.ct.clone();
        sealed.extend_from_slice(&c.tag);
        // Every case in the vendored file has a 96-bit nonce. Assert it, so
        // a later file with other nonce sizes fails loudly instead of being
        // counted without being tested.
        let nonce: [u8; NONCE_LEN] =
            c.iv.as_slice()
                .try_into()
                .unwrap_or_else(|_| panic!("tcId {}: nonce is not 96 bits", c.tc_id));
        if c.valid {
            valid += 1;
            let got = Aes256GcmSiv::seal(&k, &nonce, &c.aad, &c.msg).unwrap();
            assert_eq!(got, sealed, "seal, tcId {}", c.tc_id);
            let pt = Aes256GcmSiv::open(&k, &nonce, &c.aad, &sealed).unwrap();
            assert_eq!(&pt[..], &c.msg[..], "open, tcId {}", c.tc_id);
        } else {
            invalid += 1;
            assert_eq!(
                Aes256GcmSiv::open(&k, &nonce, &c.aad, &sealed).unwrap_err(),
                Error::Aead,
                "tcId {}",
                c.tc_id
            );
        }
    }
    assert_eq!((valid, invalid), (69, 34));
}
