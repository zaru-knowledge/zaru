# Fix report 1: PR #16 (D-007 becomes ML-KEM-1024 + HQC-5, card HAG-18)

Fixes for `1-review.md` (second review, PASS with should-fixes) and `1-redteam.md` (crypto red team 1, BLOCKED), both merged into `d007-hqc-2` first. Line numbers are at this fix commit. D-007 stays marked *agent text*: its wording still waits for the owner (RT-1).

## Red team

| Finding | Fix | Where |
|---|---|---|
| RT-1 D-007 text not approved | Not fixed here, by instruction: waits for the owner's answer to the HAG-18 wording question. The row keeps its *agent text* marker; the new sentences below are agent text too and are listed for that approval. | `docs/decisions.md:15` |
| RT-2 nothing enforces one-KEM refusal before FIPS 207 | Not fixed here, by instruction: an owner question on whether test builds may use ML-KEM alone is pending. Nothing added about test builds. | — |
| RT-3 hybrid id must pin the final FIPS 207 | D-007: "The hybrid id pins the parameter set of the final FIPS 207; any pre-final HQC version is a different id." E1.2 restates it; E1.5 says the id is defined only against the final FIPS 207. Skill 3.1 checks it (PR #18). | `docs/decisions.md:15`; `docs/implementation-plan.md:97`, `:100` |
| RT-4 combiner underspecified | D-007 records the requirements without choosing the construction: "The combiner binds both public keys, both ciphertexts and both shared secrets, in a fixed order and encoding, with its own label and the hybrid id; E0.9 chooses the construction." E0.9's scope names the combiner construction; E1.2 restates the requirements. | `docs/decisions.md:15`; `docs/implementation-plan.md:88`, `:97` |
| RT-5 sizes from a pre-standard spec | Cite "HQC specification v5.1, Table 9; provisional until FIPS 207 is final". ADR-0031 and `architecture.md` stay word for word the same. | `docs/architecture.md:59`; `docs/adr/0031-crypto-baseline-and-agility.md:35` |
| RT-6 leftover McEliece lines | R-3 sizes now HQC-5 (~7 KB keys, ~14 KB ciphertexts). ADR-0026 dated note. ADR-0079 Status dated note and wiping line names HQC. Plan E1.1 says McEliece is registered and not built. H5 audit scope and H6 counsel brief name HQC-5; H5's audit gap gets a dated note. ADR index row for ADR-0007 gets a dated note. Research note: dated note that D-007 gates on the final FIPS 207, and its two draft-gate lines are marked superseded. | `docs/threat-model.md:179`; `docs/adr/0026-sign-in-latency.md:27`; `docs/adr/0079-crypto-library-selection.md:3`, `:266`; `docs/implementation-plan.md:96`; `docs/owner/H5-external-audits.md:31`, `:43`; `docs/owner/H6-counsel-brief.md:41`; `docs/adr/README.md:25`; `docs/research/mceliece-h4-2.md:19`, `:155`, `:157` |
| RT-6 / S-6 draft versus final gate | Recorded in D-007's reason: "The gate is the final FIPS 207, following the chosen option "wait for its standard (expected 2027)", not the FIPS 207 draft the research note proposed." | `docs/decisions.md:15`; `docs/research/mceliece-h4-2.md:19` |
| RT-7 FIPS-mode sentence | Now: no FIPS mode before FIPS 207 is final; any FIPS mode keeps both families (D-007, D-041); whether the hybrid is approved as built is checked against NIST SP 800-227 then. The "separate approved-only suite" and "trade-off against D-007" wording is gone. | `docs/product.md:112` |
| RT-8 skill still on McEliece | Folded into PR #18 (`skill-hqc`). Every line RT-8 lists is covered; see `docs/reviews/skill-hqc/0-change.md`, "Fix 1". | PR #18 |
| RT-9 CLAUDE.md list | Classic McEliece moved out of the list into the ML-DSA-87 sentence: "ML-DSA-87 and Classic McEliece keep registered algorithm ids and are not built." | `CLAUDE.md:19` |
| RT-10 stored HQC key form | Left to E1.2's design and red team, as the finding says. The skill now checks it (PR #18, checklist 3.6). | PR #18 |

## Review

| Finding | Fix | Where |
|---|---|---|
| S-1 owner-queue "No KEM code before then" | Marked superseded by the HAG-18 answer, with what proceeds and what waits. | `docs/owner-queue.md:211` |
| S-2 ADR-0079 Status and index | Status gets a dated note (accepted text unchanged); the index cell now gives the HAG-18 state. | `docs/adr/0079-crypto-library-selection.md:3`; `docs/adr/README.md:118` |
| S-3 R-3 "~1 MB keys" | As RT-6. | `docs/threat-model.md:179` |
| S-4 attack estimates as fact | "estimates from 2026 research put every Classic McEliece set below level 5". | `docs/decisions.md:15` |
| S-5 McEliece inside the primitive list | As RT-9. | `CLAUDE.md:19` |
| S-6 draft-versus-final gate | As RT-6 / S-6 above. | `docs/decisions.md:15` |
| S-7 ADR-0079 history text | Dated notes at the crate count (`:61`), the McEliece section (`:111`), the idle-crate risk (`:249`) and E1.1-4 (`:311`). | `docs/adr/0079-crypto-library-selection.md` |
| N-1 "ML-KEM half proceeds now" is the agent's reading | Marked in E1.2 as "agent reading of the HAG-18 answer, listed for owner approval". | `docs/implementation-plan.md:97` |
| N-2 D-041 approval scope | Reason column adds "(HQC-5 wording not part of the HAG-79 approval)". | `docs/decisions.md:49` |
| N-3 QR limit UNVERIFIED | `0-change.md` now says the research note marks 2,953 B UNVERIFIED and that the conclusion holds either way. | `docs/reviews/d007-hqc/0-change.md:20` |
| N-4 ADR-0026 | As RT-6. | `docs/adr/0026-sign-in-latency.md:27` |
| N-5 FIPS 207 naming | No change: D-007 no longer says "HQC as in FIPS 207"; it pins "the parameter set of the final FIPS 207". Revisit if NIST names the set differently. | `docs/decisions.md:15` |

## Wording for the owner's approval (HAG-18)

All of D-007's new text is agent text, now including the id pin (RT-3), the combiner requirements (RT-4) and the gate note. Plan E1.2's "the ML-KEM half and the combiner proceed now" is listed with it (N-1).
