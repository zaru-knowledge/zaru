# Crypto red-team skill: HQC replaces Classic McEliece (HAG-18): change record

- **Branch:** `skill-hqc`, stacked on `d007-hqc-2` (PR #16), which changes D-007. Skill changes get the ★ gates (HAG-82: "Yes, treat skill changes as high-risk").

| File | Change |
|---|---|
| `SKILL.md` description | Trigger words add HQC |
| `SKILL.md` approved primitives | ML-KEM-1024 with HQC-5; HQC code before final FIPS 207 is a finding; Classic McEliece or ML-DSA built and used is a finding (registered ids only). **Before:** HQC was listed as an example of a non-approved primitive |
| `SKILL.md` E13.2 brief | Misuse of ML-KEM, HQC, … |
| `references/checklist.md` 1.3 | HQC-5 [FIPS207] once final |
| `references/checklist.md` §3 | "Classic McEliece" section replaced by "HQC": 3.1 variant and final standard, 3.2 constant-time sampling and decoding [HQC-TIMING], 3.3 implicit rejection, 3.4 key size (7,237 B key, 14,421 B ciphertext; no QR fit), 3.5 McEliece not built; fix 1 of PR #16 adds 3.6, fix 1 of PR #18 adds 3.7 and 3.8 |
| `references/checklist.md` HPKE Auth note | "Neither ML-KEM nor HQC defines them" |
| `references/formal-models.md` | KEM model names ML-KEM-1024, HQC-5 |
| `references/sources.md` | Adds [FIPS207] (not yet published), [HQC-SPEC], [HQC-TIMING] (marked UNVERIFIED in this edit); [MCE-SPEC] kept for finding McEliece code where none may be |

Sizes and standard status come from `docs/research/mceliece-h4-2.md`. Claim to verify in review: that HQC decapsulation uses implicit rejection with a constant-time re-encryption check (3.3) — stated from [HQC-SPEC] as the skill's question, not as a sourced fact.

## Fix 1: red-team RT-8 folded in (PR #16 red team 1)

`docs/reviews/d007-hqc/1-redteam.md` RT-8 lists the skill lines that still named Classic McEliece or treated HQC as off-list. Every line it names is covered:

| RT-8 line (at PR #16 tip `2ffe02d`) | Where it is fixed |
|---|---|
| `SKILL.md:47-50`, `:115` | approved list and hard rule name HQC-5; E13.2 bullet names HQC (commit `1890495`) |
| `checklist.md:19-21` (1.2), `:25` (1.3) | 1.3: HQC-5 pinned to FIPS 207 (`1890495`). 1.2: **not fixed by `1890495` or `44d241a`**; this row first claimed it was (review B-1, red team RT2-2). Fixed in PR #18 fix 1: HQC-5 approved pending the final FIPS 207, Classic McEliece registered id only. |
| `checklist.md:66-83` (§3) | rewritten as HQC 3.1–3.5 (`1890495`); this fix adds the final-FIPS-207 id pin and vector source to 3.1 (RT-3), the Reed-Muller and Reed-Solomon decoder to 3.2, the v5.0 rejection-key change to 3.3, and new 3.6 on the seed-form decapsulation key (RT-10) |
| `checklist.md:456` (16.1) | names ML-KEM and HQC (`1890495`) |
| `formal-models.md:29` | KEM is ML-KEM-1024, HQC-5 (`1890495`) |
| `sources.md:36-38` | [FIPS207], [HQC-SPEC], [HQC-TIMING] added (`1890495`); this fix records HQC spec v5.1 and its SHA-256 as read by the red team |
| (combiner, RT-4) | `checklist.md` 4.1 now asks for both public keys, fixed order and encoding, own label and the hybrid id, and says why the HQC ciphertext input is load-bearing, matching D-007 as fixed on PR #16 |

## Follow-up: checklist 11.4 matches the D-007 test-build rule (PR from main `d4aa87f`)

| Change | Where |
|---|---|
| 11.4: a single-KEM id is a finding whenever a production release can accept it; until FIPS 207 is final, a clearly marked development or beta build using ML-KEM-1024 alone is allowed and not a finding by itself; production must refuse it. Cites D-007 only (owner answer on HAG-18, "Yes, test builds only"), not the plan's agent-reading mechanics. | `.claude/skills/crypto-redteam/references/checklist.md:317` |
| Plan E1.2: the "ML-KEM half and the combiner proceed now" marker now reads "agent reading of the HAG-18 answer, pending review" | `docs/implementation-plan.md:97` |
| Owner answer on public betas (HAG-18, "Betas allowed, contained"): D-007, `CLAUDE.md`, owner-queue, plan E1.2 and checklist 11.4; see `docs/reviews/skill-11-4/2-fix-report.md`, row RT-1 | `docs/decisions.md:15`, `.claude/skills/crypto-redteam/references/checklist.md:334` |

Skill change: review and crypto red team before merge (HAG-82). Fix 1 rewrote 11.4 after review and red team 1: `docs/reviews/skill-11-4/2-fix-report.md`.
