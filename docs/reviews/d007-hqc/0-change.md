# D-007: ML-KEM-1024 + HQC-5 (HAG-18): change record

- **Branch:** first `d007-hqc` (PR #13, stacked on PR #10); now `d007-hqc-2` (PR #16), one squash of #13 on top of PR #15 (which replaced #10), with `main` `b22404e` merged in after #15 landed. Docs only.
- **Owner answer, HAG-18** (2026-12-10T05:26:52Z): "Which mature backup should sit next to ML-KEM in the key exchange?" Chosen: "ML-KEM + HQC", option detail "different math family; wait for its standard (expected 2027)". Earlier on the same card: "Ideally, I want to only use already developed technologies that are advanced, secure, and have low probability of risk."
- **Research:** [mceliece-h4-2.md](../../research/mceliece-h4-2.md), option (b).

## Consequence, plainly

Nothing ships with only one key exchange. The HQC half is written only once FIPS 207 is final (expected 2027) and a library passes the ADR-0079 checks. So any release that needs key exchange (sign-in channel, vault keys, pairing) waits for final FIPS 207. The ML-KEM half and the combiner proceed now; the ML-KEM pin still waits until 2026-12-23 (E1.1-9).

Note: the owner's earlier wish for "already developed technologies" sits beside a choice whose standard is not yet final; the owner chose it with that stated in the option detail.

## What changed

| Where | Change |
|---|---|
| `docs/decisions.md` D-007 | ML-KEM-1024 + HQC-5 (FIPS 207), same SHAKE256 combiner, one hybrid id (D-044); HQC half only after final FIPS 207 and the ADR-0079 checks; nothing ships with one key exchange; Classic McEliece registered and unbuilt, like ML-DSA-87. Marked *agent text* until the owner approves the wording |
| `docs/decisions.md` D-041 | Limit names HQC-5 in place of Classic McEliece, with the pending marker |
| `CLAUDE.md` approved primitives | ML-KEM-1024 + HQC-5; McEliece registered, not built |
| `docs/architecture.md` crypto table, Sizes, channel traffic, pairing | HQC-5; sizes 7,237 B public key, 14,421 B ciphertext (research note, pqc-hqc.org); pairing reason kept: an HQC-5 key (~7 KB) still does not fit a QR code (2,953 B, research note, which marks the figure UNVERIFIED; the conclusion holds either way, as 7 KB is more than double) |
| ADR-0031, ADR-0034, ADR-0036 | Same lines as `architecture.md`, word for word (they restate it). ADR-0036 context line keeps the old size as history |
| ADR-0007 | Dated note; restated text kept |
| ADR-0079 | ML-KEM row: pin on or after 2026-12-23, H4-2 answered. New HQC-5 row: none selected, waits for final FIPS 207 and an owner library question. McEliece row: registered id, not built; analysis kept as history. Consequences and benchmark item 4 updated |
| `docs/implementation-plan.md` E1.1, E1.2 | E1.2: ML-KEM half and combiner proceed; HQC half waits; nothing ships with one key exchange |
| `docs/product.md` FIPS 140-3 | HQC not FIPS-approved until FIPS 207 is final |
| `docs/threat-model.md` primitives table | HQC-5 |
| `docs/owner-queue.md` H4-2 | Moved to "Answered" with the HAG-18 answer |

## Not changed here

- `.claude/skills/crypto-redteam/` (SKILL.md, checklist, formal-models, sources) still names Classic McEliece. The owner made skill changes ★ (HAG-82), so this needs its own ★ change.
- `docs/owner/H4-crypto-consultants.md`, `H5-external-audits.md`, `H6-counsel-brief.md`, ADR-0026 (~1 MB keys accepted) and dated research notes: history; left as written.

## Wording awaiting owner approval

- **D-007:** key exchange is ML-KEM-1024 plus HQC-5 joined as one hybrid; the HQC part is built only once its US standard is final and a library passes our checks; nothing ships with one key exchange; Classic McEliece stays registered but unbuilt.
