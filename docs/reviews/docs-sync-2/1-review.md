# Docs sync 2: second review (correctness and faithfulness to the owner)

- **Branch reviewed:** `docs-sync-2`, tip `fb940e8`, five commits on `main` `453d641`.
- **Source of truth:** the `q`, `a`, `chosen` and option text of hive cards HAG-51 to HAG-77 in the hive `tasks.json`, read by script.
- **Verdict: PASS.** No blockers. Three should-fix items and four nits below; none changes what an owner answer says or weakens a rule.

## What was checked, and how

1. **HAG-77 DS-1 to DS-6, ported from docs sync 1.** `git patch-id --stable` of `894c993` equals that of `4e6f4d1`, and that of `0fd3d81` equals that of `5975688`: the two commits carry the same diff. `git diff 5975688 0fd3d81` touches only review files (`docs/reviews/…`), so every doc changed by those answers is byte-identical to the docs sync 1 tip. Each of the six answers was read against the card: DS-1 to DS-6 match `a` and `chosen` word for word in `decisions.md` (D-012, D-034, D-040), `architecture.md:84`, `:135`, `:176`, `:205`, and the plan rows E3.7, E3.8, E4.3 and E4.5.
2. **Owner quotes.** Every double-quoted string the branch adds outside `docs/reviews/` (45 strings) was looked up in the card fields. Every owner quote matches. The strings that do not match are not owner quotes: architecture text ("a valid user, within quota"), a limit label ("by the app"), and pre-existing owner-queue prose re-added by the commit-id fix.
3. **`CLAUDE.md`, `docs/product.md`, `docs/threat-model.md`.**
   - ES256 is gone: nothing describes it as allowed.
   - ML-DSA-87 is off the primitive list.
   - SLH-DSA is the only signature, for witnesses too.
   - Strict is the only mode.
   - Compatibility rows in the threat model are struck through and marked superseded, not deleted (AS-15, S-8, S-11, B-5, the size-bound signature row, the section 8 row, section 6.7, the third non-goal).
   - Everything resting on a proposed row says *(proposed D-0xx)*.
   - "Approved" appears only for D-029 and D-030, which the owner approved on HAG-51 ("D-029; D-030; D-031; D-032", `chosen` [0, 1, 2, 3]).
   - The product.md developer-choice table matches the cards: HAG-64 "Unlisted by default, listed on request" and "Record only"; HAG-63 `chosen` [0, 2]; DS-3; HAG-70 "Ceiling 24 hours, default 15 minutes"; HAG-65 "Fresh key per session + vault + optional in-person secret". It also matches proposed D-037, D-040, D-041, D-042 and D-046.
4. **ADR-0030 to ADR-0037.** A script compared each Decision section, line by line with link targets ignored, with its `architecture.md` section. ADR-0031 and ADR-0033 to ADR-0037 match exactly. ADR-0030 and ADR-0032 differ by three framing lines, all present before this branch (see nit N3). All eight stay **Proposed**. `docs/adr/README.md` titles match.
5. **`CLAUDE.md` line 39 (pull requests only).** True today: the GitHub rules API, read through the broker, shows a ruleset on `main` with `pull_request`, `non_fast_forward` and `deletion` rules.
6. **Citations `edb7400` → `c53b4a0`.** `docs/reviews/sha256-conversion.md:54` maps SHA-1 `edb7400…` to `c53b4a0…` ("chore: initial commit of planning docs"). `c53b4a0` is an ancestor of the tip. No `edb7400` is left outside `docs/reviews/`, apart from the explanatory note.
7. **Agent-instruction safety (`CLAUDE.md`).** Nothing weakens the review policy, the protected-path rules, the stop conditions or the security floor:
   - the light-review and protected-path bullets are unchanged;
   - the one removed allowance (the compat ES256 token) is a tightening;
   - the four new lines (security floor, strict only, nothing identifying committed, pull requests only) add constraints.
8. **Hygiene.**
   - No absolute local paths in the changed files.
   - `tools/spdx_headers.py` passes.
   - Every relative link in the changed files resolves.

## Blockers

None.

## Should fix

- **S1. `docs/threat-model.md:661` is stale on this branch.** It says "Until `CLAUDE.md` is changed to say so, treat this document as a record of the docs at commit `c53b4a0`…". This branch makes that change (`CLAUDE.md:9`). Reword: the rank is now in `CLAUDE.md`, and the document records the docs at `c53b4a0` plus the answers in sections 1a and 9.
- **S2. `CLAUDE.md:18` states "compatibility mode and its ES256 token are dropped for good (PLAN-3)" with no proposed marker.** Binding D-012 still defines two modes. The owner's answer is direct (HAG-67 Q1, "Drop compatibility mode for good"; HAG-68). But the line sits under "Non-negotiables", next to `CLAUDE.md:26`, which marks the same fact *(proposed D-034)*. Add "(proposed D-012 removal, D-034)" so the line follows the rule `CLAUDE.md:14` sets.
- **S3. The registered ML-DSA-87 id is attributed to HAG-67 Q2 without an *agent text* mark.**
   - Where: `CLAUDE.md:19` ("ML-DSA-87 keeps a registered algorithm id and is not built (proposed D-008, from HAG-67 Q2)") and `docs/threat-model.md:79`.
   - The owner chose no option on Q2. They answered in their own words: "if SLH-DSA is quantum resistant, then let's go with SLH-DSA as one signature" (`chosen` null).
   - Proposed D-008 (`decisions.md:61`) marks the registered-id clause as *Agent text, following D-044*. Mark it the same way here, or cite D-044 rather than HAG-67 Q2 for that clause.

## Nits

- **N1. The card range is off.** `docs/product.md:5`, `docs/threat-model.md:5` and `docs/reviews/docs-sync-2/0-change.md:5` say the answers come from "HAG-58 to HAG-77". The text also rests on HAG-51 (D-029, D-030, web). Say HAG-51 to HAG-77.
- **N2. The wrong event is named.** `docs/threat-model.md:5` and `docs/owner-queue.md:17` say `edb7400` "was lost in a history rewrite". It was the SHA-1 id, replaced in the SHA-256 conversion. Point to `reviews/sha256-conversion.md` so a reader can check the mapping.
- **N3. "Word for word" is not quite true.** `docs/reviews/docs-sync-2/0-change.md:73` says the Decision sections were "copied by script so the two agree word for word". Three lines differ from `architecture.md`, all present before this branch:
   - ADR-0030:19, "Five properties, each tested…" against "These five properties are each tested…";
   - ADR-0032:38, the KMS bullet;
   - ADR-0032:40, "What each holds and learns:".
   Say "apart from framing lines", or align them.
- **N4. The product.md example overstates.** `docs/product.md:33` says "Both get the same sign-in and vault guarantees against the D-004 attacker." True as scoped. But the two example apps differ in what the host app can read (default custody against chip mode, proposed D-003 (4)). Add a half-sentence so the example does not read as "same guarantees" overall.

## Out of scope, noted

- The `main` ruleset requires a pull request with 0 approving reviews. The review counts in the merge policy are enforced by process, not by GitHub. This branch does not claim otherwise.
- The approved Batch 1 rows (D-029 to D-032) still sit in their own section of `decisions.md`, not in the table, after docs sync 1 merged. `decisions.md:42` says they enter the table when that branch passes. This was there before this branch.
