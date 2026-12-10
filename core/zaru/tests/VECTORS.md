# Test vectors

Official vectors, vendored verbatim so the tests do not rely on any upstream
test suite (ADR-0079, "Rules for every pinned crate"). Fetched 2026-12-10.
Do not edit these files; replace them only from the source, and update the
hashes here.

| File | Source | SHA-256 of the file |
|---|---|---|
| `vectors/nist-cavp/shake256shortmsg.rsp` | NIST CAVP, `shakebytetestvectors.zip` (FIPS 202) | `a21dd9180a0f0139fa8d4056919f8194ddaca2f36dc5aafa70723682099d64f5` |
| `vectors/nist-cavp/shake256longmsg.rsp` | same | `f7881838fa013853993bf7e0814de0ab53ee93a4dbc2b7bce5bed7cc81e6985f` |
| `vectors/nist-cavp/shake256variableout.rsp` | same | `90fb72336900b22284477b76d0868fc2822ae42a114079c6c8a7fbda12eb52ca` |
| `vectors/nist-cavp/shake256monte.rsp` | same | `95e5929344f4309e70f16e42620bd393d7a69b3f2577231ff5adcda1b395c6c8` |
| `vectors/wycheproof/aes_gcm_siv_test.json` | C2SP/wycheproof, `testvectors_v1/aes_gcm_siv_test.json` at commit `e0df04e0c033f2d25c5051dd06230336c7822358` (Apache-2.0) | `d96e4f8c0db1a5e3b395907120f9d417d599507e7a08a1f60babff09ae276a8d` |
| `vectors/rfc8452/appendix-c2-c3.txt` | RFC 8452 text, Appendix C.2 and C.3 (lines 1634 to 2302 of the rfc-editor.org `.txt`) | `62902c19b76d1ae93fcfe652734cd68d30f55d0e00a94e4ce6dc98bbd9beff25` |

- The CAVP archive was downloaded from
  `https://csrc.nist.gov/CSRC/media/Projects/Cryptographic-Algorithm-Validation-Program/documents/sha3/shakebytetestvectors.zip`
  (archive SHA-256 `debfebc3157b3ceea002b84ca38476420389a3bf7e97dc5f53ea4689a16de4c7`).
  The files keep their CRLF line ends. Their names are lower-cased from
  NIST's (`SHAKE256ShortMsg.rsp` and so on) to meet the vector-name rule of
  the secret check; the contents are unchanged.
- The RFC 9106 §5.3 Argon2id vector is short and sits in `src/kdf.rs`, copied
  from the RFC text (rfc-editor.org `rfc9106.txt`, SHA-256
  `855c06f060379e34285e83a217e9069b5c72e161a1e54df9af5cd88dbb231f31`).
- RFC 8452's text is SHA-256
  `ca48ec466b401ce5d68d6d1628127a1800adcc16f2573646aaa3d7df284d3c17`.

Which test reads which file: `tests/shake_vectors.rs` (CAVP, through both
Keccak copies), `tests/aead_vectors.rs` (RFC 8452 and Wycheproof).
