# Crypto red-team skill: HQC replaces Classic McEliece (HAG-18): change record

- **Branch:** `skill-hqc`, stacked on `d007-hqc-2` (PR #16), which changes D-007. Skill changes get the ★ gates (HAG-82: "Yes, treat skill changes as high-risk").

| File | Change |
|---|---|
| `SKILL.md` description | Trigger words add HQC |
| `SKILL.md` approved primitives | ML-KEM-1024 with HQC-5; HQC code before final FIPS 207 is a finding; Classic McEliece or ML-DSA built and used is a finding (registered ids only). **Before:** HQC was listed as an example of a non-approved primitive |
| `SKILL.md` E13.2 brief | Misuse of ML-KEM, HQC, … |
| `references/checklist.md` 1.3 | HQC-5 [FIPS207] once final |
| `references/checklist.md` §3 | "Classic McEliece" section replaced by "HQC": 3.1 variant and final standard, 3.2 constant-time sampling and decoding [HQC-TIMING], 3.3 implicit rejection, 3.4 key size (7,237 B key, 14,421 B ciphertext; no QR fit), 3.5 McEliece not built |
| `references/checklist.md` HPKE Auth note | "Neither ML-KEM nor HQC defines them" |
| `references/formal-models.md` | KEM model names ML-KEM-1024, HQC-5 |
| `references/sources.md` | Adds [FIPS207] (not yet published), [HQC-SPEC], [HQC-TIMING] (marked UNVERIFIED in this edit); [MCE-SPEC] kept for finding McEliece code where none may be |

Sizes and standard status come from `docs/research/mceliece-h4-2.md`. Claim to verify in review: that HQC decapsulation uses implicit rejection with a constant-time re-encryption check (3.3) — stated from [HQC-SPEC] as the skill's question, not as a sourced fact.
