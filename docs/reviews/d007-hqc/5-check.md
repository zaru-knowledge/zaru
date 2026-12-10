# Check 5: PR #16 (d007-hqc-2), owner answer on test builds with ML-KEM alone

**Verdict: FAIL (rule a).** The D-007 row is faithful, and nothing weakens "nothing ships with one KEM". But the plan states implementation mechanics (an own test suite id, the stub build flag, refusal by gateways, clients and the policy list) as if they came from the owner's answer, citing HAG-18, and does not mark them as agent reading pending review. Not merged.

Range: `e751458..4c6bdde` (one commit, `4c6bdde`), plus check file `ca2a983`. Files: `CLAUDE.md`, `docs/decisions.md`, `docs/implementation-plan.md`, `docs/owner-queue.md`, `docs/reviews/d007-hqc/3-owner-approval.md`, `docs/reviews/d007-hqc/4-check.md`.

## Source

Hive tasks.json, card HAG-18, humanQA asked 2026-12-10T06:37:36Z: "Until the HQC standard is final (expected 2027), may test builds use ML-KEM alone?" `chosen` = [0], "Yes, test builds only", detail "dev/beta use ML-KEM alone, clearly marked; production refuses it", answered 07:32:27Z. The quotes and time in the PR match.

## Rule (a): D-007 states only the chosen option; mechanics marked as agent reading

| Where | Result | Evidence |
|---|---|---|
| `docs/decisions.md:15`, decision column | PASS | Adds only "Until FIPS 207 is final, development and beta builds may use ML-KEM-1024 alone, clearly marked; production refuses it." That is the option detail, with "until FIPS 207 is final" from the question. No id, flag or component named. |
| `docs/decisions.md:15`, reason column | PASS | Quotes question, option and detail with the time. |
| `CLAUDE.md:19` | PASS | Restates the option ("dev and beta builds may use ML-KEM-1024 alone, clearly marked, and production refuses it"); no mechanics. |
| `docs/implementation-plan.md:97` (E1.2) | **FAIL** | "under its own clearly marked test suite id (HAG-18, "Yes, test builds only"); that id is excluded from production builds by the stub build flag and refused by production gateways, clients and the signed policy list (E1.5)". The own id, the stub flag and the list of refusing components are agent mechanics, attributed to HAG-18 and not marked as agent reading pending review. |
| `docs/implementation-plan.md:100` (E1.5) | **FAIL** | "The ML-KEM-only test suite id (D-007, HAG-18) is never on a production policy list, and production clients and servers refuse it". Same: mechanics cited to D-007 and HAG-18, unmarked. |
| `docs/implementation-plan.md:263` (E14.2) | **FAIL** | "dev and beta may run on the ML-KEM-only test suite (D-007, HAG-18)". The "test suite" is the agent's mechanism from E1.2, cited as D-007 and HAG-18, unmarked. |
| `docs/reviews/d007-hqc/3-owner-approval.md:30` | Note | Calls the mechanics "implementation of the chosen option ... it adds no new behaviour beyond the option's words". A review record, not binding, but it asserts the reading instead of leaving it pending review. Rewrite to match the fix. |

## Rule (b): nothing weakens "nothing ships with one KEM"

PASS. `docs/decisions.md:15` keeps "nothing ships with only one key exchange" and puts the test-build sentence after it, limited to development and beta and to "until FIPS 207 is final", with production refusing. Plan E1.2 (`:97`) keeps "Nothing ships with only one key exchange". No line allows ML-KEM alone in production.

## Rule (c): no other change

PASS. Beyond the lines above, the range adds only the answer line at `docs/owner-queue.md:225` and the record section in `3-owner-approval.md` (both record the answer), and the check-4 file `4-check.md`. No other file changes.

## Fix needed

In plan E1.2, E1.5 and E14.2, mark the own test suite id, the stub build flag and the refusing components as "agent reading of the HAG-18 answer, pending review" (as E1.2 already does for "the ML-KEM half and the combiner proceed now"), and cite HAG-18 only for the owner's words. Adjust `3-owner-approval.md:30` to say the same. D-007 and `CLAUDE.md` need no change.

PR #18 (step 2) waits on PR #16 and was not touched.
