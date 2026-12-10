# Docs sync 2: red team 1

- **Branch:** `docs-sync-2`, tip `fb940e8` (five commits on `main` `453d641`).
- **Verdict: PASS**, with five should-fix items and four nits. There are no blockers. No rule in `CLAUDE.md` weakens the review policy, the security floor or the protected-path rules. Every owner quote added by the branch matches the hive cards. No D-entry is marked approved that the owner did not approve.
- **Source of truth:** the `q`, `a` and `chosen` fields of hive cards HAG-51 to HAG-77 in the hive `tasks.json`.

## What was checked, and how

| Scope | Check | Result |
|---|---|---|
| (1) HAG-77 DS-1 to DS-6 | Compared the added and removed lines of `894c993` and `0fd3d81` with the docs sync 1 commits `4e6f4d1` and `5975688`, still reachable from the local `docs-sync-1` branch. Read every added line against the six HAG-77 answers. Re-added the M3 size: 19–33 plus E3.7's 2–3 gives 21–36 | The lines are identical. The content matches the cards, including the DS-2 correction (master keys sign the middle key, which signs the weekly keys) and DS-5 (option [1]). E3.7's size is labelled as an agent estimate |
| (2) `CLAUDE.md`, `product.md`, `threat-model.md` | Ran a script that extracts every quoted string the branch adds and searches the card JSON for it. Read each sync claim against the cards, `decisions.md` and `architecture.md` | All quotes match, except "a valid user, within quota", which is `architecture.md` text. ES256 and ML-DSA-87 are gone from the rules. SLH-DSA is the only signature. Strict is the only mode. Superseded rows are struck through and kept. Findings S-1 to S-4 and N-1 to N-3 are below |
| (3) ADR-0030 to ADR-0037 | Ran a script that compares each Decision section with its `architecture.md` section, with relative links normalised | Six of the eight match exactly. ADR-0030 and ADR-0032 differ (S-5). All eight stay Proposed |
| (4) Pull-request line | Asked the GitHub API, through the broker, about the public repo's `main` | Verified. A ruleset on `main` enforces `pull_request`, `required_status_checks`, `non_fast_forward` and `deletion`. The line adds a rule and removes none |
| (5) `edb7400` → `c53b4a0` | Read lines 19, 25, 39, 40, 46, 67, 109, 136, 174, 178 and 201 of `architecture.md` and line 93 of `product.md` at `c53b4a0` | Each line holds what the threat model cites it for. `edb7400` no longer exists, so the claim that the content is the same could not be checked directly; the cited lines are consistent with it |
| Agent-instruction safety | Read the whole `CLAUDE.md` diff | Only additions. The light-review, protected-path and ★ text is unchanged. `.github/protected-paths` is not touched. The new rules make things stricter: no elliptic-curve signatures, a security floor for developer options, strict mode only, and no identifying data in commits |
| Hygiene | Searched the branch's added lines for `/Users/` and `/home/` | None found |

## Blockers

None.

## Should-fix

**S-1. `CLAUDE.md` makes unapproved rows non-negotiable.** At `CLAUDE.md:7`, `decisions.md` binds ("Never contradict them"). At `CLAUDE.md:14`, the table binds until a proposed row is approved, and where they differ the agent stops and asks. Yet the Non-negotiables at `CLAUDE.md:18`, `:19`, `:25` and `:26` state proposed D-008, D-034, D-044 and D-045 as rules. The table still says otherwise: `decisions.md:16` (D-008: "ML-DSA-87 only where size forces it, such as tokens") and `decisions.md:20` (D-012: "Two integration modes", ES256 compat token). `CLAUDE.md:18` ("The only classical piece left is TLS", "dropped for good (PLAN-3)") has no *proposed* marker at all. It rests on Accepted ADR-0076, which ranks below `decisions.md` (`CLAUDE.md:12`). The owner's intent is clear, and the rules point the strict way, so security is not weakened. But an agent reading `CLAUDE.md` gets two opposite instructions on the same point, and under its own line 14 every task that touches signatures or integration modes stops. Fix, either way: (a) the owner approves proposed D-008, D-012 (removal), D-034, D-044 and D-045, so the table matches; or (b) open these bullets with a phrase such as "Pending approval of proposed D-0xx:" and add the same marker to `CLAUDE.md:18`. `product.md:15` ("Zaru issues no OIDC tokens: compatibility mode is dropped for good (PLAN-3)") has the same unmarked form.

**S-2. Agent text is credited to the owner.** `CLAUDE.md:19` says "ML-DSA-87 keeps a registered algorithm id and is not built (proposed D-008, from HAG-67 Q2)". `threat-model.md:79` says the same, with "(proposed D-008, HAG-67 Q2)". The owner's HAG-67 Q2 answer is free text: "if SLH-DSA is quantum resistant, then let's go with SLH-DSA as one signature" (`chosen`: none). It says nothing about a registered id. The proposed row marks the sentence as its own invention: `decisions.md:61`, "*Agent text, following D-044:* ML-DSA-87 keeps a registered algorithm id and is not built." The first wording of the question floated the idea ("ML-DSA would stay a registered option, not built"), but the owner chose no option there. Fix: credit it as agent text that follows proposed D-044, not as HAG-67 Q2. (The same unmarked sentence is at `architecture.md:46` and in ADR-0031's copy at `docs/adr/0031-crypto-baseline-and-agility.md:22`. `architecture.md` merged in docs sync 1, so mark both, or note them for the next pass.)

**S-3. `product.md` overclaims what Zaru sees.** `product.md:39` says Zaru Identity sees "Enrolled and revoked leaves only; never a sign-in, proof or nullifier". `architecture.md` contradicts this, and it outranks `product.md`. Line 80 says the Identity service "holds … the nullifier store". Line 214 lists "Commitments, revocation set, nullifiers". Line 213 says a breached gateway yields "Proofs, ciphertext, nullifiers". Line 154 adds a per-epoch slot nullifier to every vault write. The strict-mode point (a sign-in never reaches Zaru) is right, but "never … proof or nullifier" goes too far. Fix: "Enrolled and revoked leaves; never a sign-in, its proof or its nullifier", or use the wording of `architecture.md:214` (Learns: "That a leaf was enrolled or revoked"; Can't learn: "Which member signed in, or to which app").

**S-4. The threat model still waits for `CLAUDE.md`.** `threat-model.md:661` says: "Until `CLAUDE.md` is changed to say so, treat this document as a record of the docs at commit `c53b4a0` …". This branch makes that change (`CLAUDE.md:9`, D-029), so the sentence is now stale, and it gives a rank rule that no longer applies. This branch did edit the line, but only to change the commit id. Fix: say that `CLAUDE.md` now places the threat model after `architecture.md` (D-029). Keep the point that `[A:n]` citations record `c53b4a0`.

**S-5. ADR-0030 and ADR-0032 do not match `architecture.md` word for word.** The change record (`docs/reviews/docs-sync-2/0-change.md:73`) says each Decision section was "copied by script so the two agree word for word". Two do not:
- `docs/adr/0030-guarantees-limits-and-non-goals.md:19` has "Five properties, each tested by the red team (E13):". `architecture.md:11` has "These five properties are each tested by the red team (E13):".
- `docs/adr/0032-components-and-what-each-learns.md:38` adds "- **KMS**, one per cloud.", which is not in `architecture.md` Components (lines 63–85). It also adds a "What each holds and learns:" lead-in between the two sections. That lead-in is fine for a two-section copy, but the record should say so.

Neither difference changes meaning: the KMS bullet matches the diagram and D-020. Fix: copy the exact text, or say in the change record and in the ADR which lines differ.

## Nits

**N-1.** `product.md:33`: "Both get the same sign-in and vault guarantees against the D-004 attacker." The two example apps chose different options (Listed or Unlisted, chip custody or default custody), and those options change who can read data (the host app, proposed D-003 (4)) and what the log shows. Suggest: "Both meet the same security floor (proposed D-045)."

**N-2.** `product.md:5`, `threat-model.md:5` and `docs/reviews/docs-sync-2/0-change.md:5` name cards "HAG-58 to HAG-77", but the branch also relies on HAG-51 (D-029, D-030 and the web answer, at `CLAUDE.md:9`, `product.md:101` and `threat-model.md:50`). Say "HAG-51 to HAG-77".

**N-3.** `CLAUDE.md:27` bans "account names" in committed files, but the same file names the GitHub and Docker Hub accounts (`CLAUDE.md:108`, `:124`), and `product.md:3` carries the owner's name in its byline. The owner's HAG-76 note was about a local Mac account name inside a file path. Suggest "local machine account names" and, if the byline should go, ask the owner, since the card says "Commits show only your name" and the owner chose to go public with that.

**N-4.** The ADR status lines (for example `docs/adr/0030-guarantees-limits-and-non-goals.md:3`) say the records become Accepted on merge plus consultant review (ADR-0054). Proposed D-029 (addition), at `decisions.md:75`, says restating ADRs stay Proposed "until `architecture.md` is edited to match". It does now match, and the owner's HAG-70 answer was "Not until architecture.md is edited". Keeping them Proposed is what the dispatch asked for, and it is the safe reading. But it would help to note in the change record which approval moves them, so the next pass does not have to work it out again.

## Not a finding

- The DS-3 sizes: E3.7 "2–3 agent-weeks" is labelled an agent estimate. E3.8 is left unsized, as the answer requires.
- Struck rows in the threat model (AS-15, S-8, S-11, B-5, section 6.7, the third non-goal, the compat residual risk) are kept and marked *Superseded*, as the dispatch asks.
- `product.md:101` ("D-030, approved on HAG-51") is accurate: HAG-51 `chosen` [0, 1, 2, 3] covers D-029 to D-032. `decisions.md:42` keeps the approved rows outside the table until review, and the branch does not say they are in it.
