# Check 3: PR #21, checklist 11.4 test-build and beta rule, D-007 beta scope (card HAG-18)

Check by worker-zaru-pr21-check (temp), 2027-01-01, of range `5d3824e..9a6727f` on branch `skill-11-4` (tip `9a6727f`, base `main` `d4aa87f`), against `1-review.md` (S-1, S-2, N-1), `1-redteam.md` (RT-1 to RT-9) and `2-fix-report.md`. Skill change, so ★ gates (HAG-82). `C` is `.claude/skills/crypto-redteam/references/checklist.md`; line numbers are at `9a6727f`.

## Verdict: FAIL (rule a: mapped lines are stale)

Every finding is fixed in the text of 11.4, and rules (b) to (e) hold. But fix 2 (`b41e16c..9a6727f`) inserted the four-line **Public betas** bullet at `C:334-337`, moving the rest of 11.4 down by four lines, and `2-fix-report.md` kept the line numbers from fix 1. Five rows, the header and one change-record row now point at the wrong text. Rule (a) asks for each finding to be fixed at its mapped lines, so this fails. The fix is mechanical; no wording needs to change.

## Blockers (rule a)

| Where | Says | At `9a6727f` the text is at | What the stale reference points at |
|---|---|---|---|
| `docs/reviews/skill-11-4/2-fix-report.md:3` | "Item 11.4 runs `C:317-339`" | `C:317-343` | stops before the end of the item |
| `2-fix-report.md:7` (RT-1) | `C:327-328`, `C:333-336` | `C:327-328`, `C:334-337` | line 333 is the test-build bullet; line 337 is left out |
| `2-fix-report.md:10` (RT-4) | `C:329-331`, `C:334` | `C:329-331`, `C:338` | `C:334` is the public-beta bullet, not "unmarked id" |
| `2-fix-report.md:11` (RT-5) | `C:335-336` | `C:339-340` | public-beta text, not the downgrade clause |
| `2-fix-report.md:12` (RT-6) | `C:323-324`, `C:336-337` | `C:323-324`, `C:340-341` | public-beta text, not the policy-list clause |
| `2-fix-report.md:13` (RT-7 / S-2) | `C:337-339` | `C:341-343` | public-beta text and the "Still a finding" lead-in, not the sunset |
| `docs/reviews/skill-hqc/0-change.md:38` | `checklist.md:333` | `checklist.md:334` | the last line of the test-build bullet |

Rows RT-2 (`C:319-322`), RT-3 (`C:321-323`), RT-8 (`C:325-326`), RT-9 (`C:331-333`) and N-1 (`C:330-331`) are right.

## Rule (a): each finding against the text at `9a6727f`

| Finding | Fixed in text | Where it actually is |
|---|---|---|
| RT-1 public beta scope | Yes: "public betas included"; beta reaching real users is a finding if unlabelled, sharing a key with production, or with no path to re-protect its data under the full pair | `C:327-328`, `C:334-337` |
| RT-2 / S-1 "release" | Yes: stem says "a configuration that can reach production"; no unqualified "a release" remains | `C:319-322` |
| RT-3 trigger | Yes: client or SDK release, server, gateway, relay, signed policy list production trusts | `C:321-323` |
| RT-4 unmarked id | Yes: "clearly marked" = own suite id authenticated as in 11.1; hybrid-id reuse a finding under 3.1; unmarked id a finding in any build | `C:329-331`, `C:338` |
| RT-5 downgrade | Yes: a peer offering the hybrid that can end on the test id is a finding in any build (11.3) | `C:339-340` |
| RT-6 policy list | Yes: refusal in code "whatever a policy list or a peer says"; test id on a list signed by a production-trusted key is a finding | `C:323-324`, `C:340-341` |
| RT-7 / S-2 sunset | Yes: any use after FIPS 207 is final is a finding; reviewer records FIPS 207 status from [FIPS207] (present in `sources.md:36`) | `C:341-343` |
| RT-8 negative test | Yes | `C:325-326` |
| RT-9 separation | Yes: own key-derivation label; no key pair or sealed data carried into hybrid or production use | `C:330-333` |
| N-1 3.1 reference | Yes | `C:330-331` |

## Rule (b): D-007 adds only the owner's words, quoted and cited

Checked against card HAG-18 in the hive tasks.json (`humanQA`, read programmatically).

- 06:37Z ask, "Until the HQC standard is final (expected 2027), may test builds use ML-KEM alone?": `a` "Yes, test builds only", `chosen` [0], detail "dev/beta use ML-KEM alone, clearly marked; production refuses it", answered 2026-12-10T07:32:27Z. D-007 quotes all of it exactly (unchanged from base).
- 2026-12-10T08:10Z ask, "Do public betas count as "test builds" that may use ML-KEM alone?": `a` "Betas allowed, contained", `chosen` [1], detail "betas may use ML-KEM alone, labelled to users, with separate keys from production, and their data is re-protected with the full pair when HQC ships", answered 2027-01-01T20:41:41Z. The new rule sentence (`docs/decisions.md:15`) quotes the detail exactly and cites HAG-18; the rationale quotes question, label, detail and time exactly.
- The only non-quoted words added to the rule are the lead-in "Public betas with real users count as such builds, contained". It restates the question the owner answered yes to ("Do public betas count as test builds"; "real people would use" in the question text) and the chosen label's word "contained". It adds no condition. Holds.

## Rule (c): plan mechanics marked

`docs/implementation-plan.md:97` (E1.2): the owner's detail is quoted and cited; the new mechanics (separate key set, user label, re-seal under the hybrid id, E0.9 specifies re-protection) sit inside "How (agent reading of the HAG-18 answer, pending review)". E1.5 (`:100`) is unchanged and keeps its marker. Holds.

## Rule (d): nothing weakened

- D-007 still says "nothing ships with only one key exchange" and "production refuses it"; the beta sentence places betas under the test-build allowance, not under production.
- `C:321-326` keeps production refusal unconditional, in code, with a negative test. `C:338-343` keeps unmarked ids, downgrade, production-trusted policy lists and post-FIPS-207 use as findings in any build, betas included.
- `CLAUDE.md:19` summarises the same rule and keeps "production refuses it". `docs/owner-queue.md:226` records the answer with exact quotes.
- No other checklist item, `SKILL.md`, D-041 or D-044 is touched. Holds.

## Rule (e): red-team attacks re-run against 11.4 at `9a6727f`

| Attack | Result |
|---|---|
| Beta reaching real users unlabelled, sharing production keys, or without re-protection (F1, F2) | Finding, `C:334-337` |
| Unmarked single-KEM id, or ML-KEM alone under the hybrid id (F4) | Finding, `C:338` and 3.1 via `C:330` |
| Production client, server, gateway or relay accepting the test id (F3, F8) | Finding, `C:321-326`, with a negative test asked for |
| Downgrade: attacker strips the hybrid offer (F5) | Finding, `C:339-340` |
| Policy list naming the test id signed by a production-trusted key re-enabling it (F6) | Finding, `C:323-324`, `C:340-341` |
| Sunset: test id used after FIPS 207 is final (F7) | Finding, `C:341-343` |
| Shared KDF label or reused key pair (F9) | Finding, `C:330-333` |

All seven are findings. Holds.

## Notes (not blocking)

- `docs/reviews/skill-hqc/0-change.md:27` says `checklist.md:363` for 16.1; 16.1 is at `:456` now and was at `:433` at base. The row is pinned to commit `1890495` and predates this PR; out of scope here, worth refreshing with the fix.
- Hygiene: no absolute local path, account name, email or secret in the range.

## To pass

Update the seven references in the Blockers table to the right-hand column, no other change, then re-check (only rule a needs re-checking if nothing else moves).
