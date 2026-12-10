# Review 1 (second review): D-007 becomes ML-KEM-1024 + HQC-5 (PR #16, card HAG-18)

Second review by worker-zaru-pr16-review (temp), 2026-12-10, of branch `d007-hqc-2` at tip `2ffe02d` against `main` (`b22404e`). Docs only. Read: the full diff of the 13 files, `docs/research/mceliece-h4-2.md` at the tip, the change note `0-change.md`, and the HAG-18 answers in the hive tasks.json (read straight from the card, not from a dispatch). CI on `2ffe02d`: all four required checks green.

## Verdict: PASS, with should-fixes

No blocker. The swap is applied the same way in every edited doc, the HQC half is gated, McEliece stays registered and unbuilt, no other decision or non-negotiable changed, and the owner quotes are exact. Seven should-fixes: stale lines that still contradict the change, and one overstatement in the binding row. They can land in this PR or a short follow-up before the owner approves the wording.

## What was checked, and the result

| Check | Result |
|---|---|
| Owner quotes | Exact. HAG-18 question 4: "Which mature backup should sit next to ML-KEM in the key exchange?", `a` "ML-KEM + HQC", `chosen` [3], option detail "different math family; wait for its standard (expected 2027)", answered 2026-12-10T05:26:52.414Z (the docs drop the milliseconds). "Ideally, I want to only use already developed technologies that are advanced, secure, and have low probability of risk." is word for word the owner's reply to question 3 on the same card. |
| Wording approval | Still open: the card's question 5 ("Approve this wording ...") has no answer. D-007 stays marked *Agent text* (`docs/decisions.md:15`), and every restating doc says "wording pending owner approval". Correct. |
| Same text in every doc | D-007, D-041, CLAUDE.md, architecture crypto table, Sizes, channel traffic and pairing, ADR-0031/0034/0036/0007/0079, plan E1.1/E1.2, product, threat model and owner-queue H4-2 all say ML-KEM-1024 + HQC-5, SHAKE256 combiner, McEliece registered and unbuilt. ADR-0031 and ADR-0034 match `architecture.md` line for line. |
| Sizes | 7,237 B public key and 14,421 B ciphertext (`architecture.md:59`, `docs/adr/0031-crypto-baseline-and-agility.md:35`) match the research table (`docs/research/mceliece-h4-2.md:86`, pqc-hqc.org, first-hand). "~7 KB" in the pairing text agrees. |
| HQC gate | Final FIPS 207 plus the ADR-0079 checks, and a new-dependency question to the owner: `docs/decisions.md:15`, `docs/adr/0079-crypto-library-selection.md:46` and `:403`, `docs/implementation-plan.md:97`. Matches the owner's option detail ("wait for its standard"). See S-6 for the gap with the research note. |
| One key exchange | "nothing ships with only one key exchange" in D-007, plan E1.2 and `0-change.md:9`. Agrees with D-041 ("every renewal uses both families"). |
| McEliece | Registered id, not built: D-007, CLAUDE.md, ADR-0031, architecture, ADR-0079 row and consequences ("No McEliece code is written"). |
| Nothing else changed | `decisions.md` diff touches D-007 and D-041 only. CLAUDE.md diff touches only the approved-primitives line. No other non-negotiable moved. No absolute local paths in the diff. |

## Should-fix

- **S-1. owner-queue H4-2 still says "No KEM code before then."** `docs/owner-queue.md:211`: the old Status line sits under the new Answered line (`:210`) and ends "No KEM code before then." That contradicts plan E1.2 and ADR-0079 (`:403`), where the ML-KEM half and the combiner proceed now. Mark the line as superseded, or end it at the HAG-18 answer.
- **S-2. ADR-0079 Status and the ADR index still say "KEM pins wait on H4-2".** `docs/adr/0079-crypto-library-selection.md:3` and `docs/adr/README.md:118`. The Consequences (`:403`) say H4-2 is answered. Update both to the HAG-18 state.
- **S-3. Threat model R-3 still names "~1 MB keys".** `docs/threat-model.md:179`: "Sizes differ widely before it: ~1 MB keys, 0.2–1 MB proofs". After the swap the largest key is HQC-5 at about 7 KB (14 KB ciphertext). The threat model is in this change's scope (its primitives table was edited).
- **S-4. D-007 states the attack estimates as fact.** `docs/decisions.md:15`: "2026 attacks put every Classic McEliece set below level 5". The research says "if the estimates are right" (`docs/research/mceliece-h4-2.md:11`), "Not a demonstrated break" (`:69`), and the figures are heuristic. A binding row should say "estimates from 2026 research put ...". It is agent text, so this costs nothing before approval.
- **S-5. CLAUDE.md puts the McEliece clause inside the list of approved primitives.** `CLAUDE.md:19`: "ML-KEM-1024 + HQC-5 (...); Classic McEliece keeps a registered id and is not built, SLH-DSA-SHAKE-256s, AES-256-GCM-SIV, Argon2id." Read quickly, McEliece looks like an approved primitive in a comma list. Move it to its own sentence next to the ML-DSA-87 one ("ML-DSA-87 keeps a registered algorithm id and is not built").
- **S-6. The draft-versus-final gate is not recorded.** The research recommends writing the HQC half once NIST publishes the FIPS 207 *draft* and freezing parameters at the draft (`docs/research/mceliece-h4-2.md:15`, `:17`, `:153`, `:155`). The PR gates on the *final* standard, which follows the owner's option ("wait for its standard (expected 2027)") and is the stricter choice. `0-change.md` does not say the PR departs from the research here or why. Add one line, so a later reader does not "fix" it back to the draft.
- **S-7. ADR-0079 history text reads as current.** The McEliece row says "the analysis below is kept as history" (`:47`), but the section itself (`:111` "final pick to the consultant (H4)"), the shipped-graph count (`:61`, 53 crates "including ... `classic-mceliece-rust`"), the idle-crate risk (`:249`) and question E1.1-4 (`:311`) carry no marker. The crate count in particular is now wrong for the build. Add a one-line "superseded by HAG-18" note at `:111` and at `:61`.

## Nits

- **N-1.** "The ML-KEM half and the combiner proceed now" is the agent's reading: H4-2 was the gate, H4-2 is answered, and ML-KEM is in every option. The owner never chose it directly (HAG-18 question 3, where the option said so, got a question back, not a choice). Put it in the wording the owner approves, so the approval covers it.
- **N-2.** D-041's reason column still ends "Approved on HAG-79", which approved the McEliece wording. The inline marker covers this; a short "(HQC-5 wording not part of the HAG-79 approval)" would make it explicit.
- **N-3.** `0-change.md:20` cites the 2,953 B QR limit as from the research note without saying the note marks it **UNVERIFIED** (`docs/research/mceliece-h4-2.md:94`). The pairing conclusion holds either way (7 KB is more than double).
- **N-4.** ADR-0026 (`docs/adr/0026-sign-in-latency.md:27`) still accepts "~1 MB McEliece public keys". `0-change.md` lists it as history on purpose; a dated note like ADR-0007's would stop it being read as current.
- **N-5.** "HQC as in FIPS 207" names a standard whose draft is not published; NIST may name the level-5 set differently. Fine as agent text; revisit when the draft appears.

## Not in scope

The `.claude/skills/crypto-redteam/` files still name Classic McEliece; `0-change.md` defers them to their own ★ change (HAG-82). Agreed: not reviewed here.
