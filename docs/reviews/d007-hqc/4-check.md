# Check 4: PR #16 (d007-hqc-2), owner approval of the D-007 wording

**Verdict: FAIL (scope).** The checked range `3c004c1..e751458` does only the four allowed things and passes on each. The PR head is now `4c6bdde`, one commit past that range. That commit changes the D-007 row of `docs/decisions.md` and the plan, and is outside this check's scope, so the PR is not merged on this check.

## The checked range, 3c004c1..e751458

Two commits: `d1c55f1` (the approval) and `e751458` (merge of main `0c587f3`).

| Allowed change | Result | Evidence |
|---|---|---|
| (a) Record the owner's approval of the D-007 wording (HAG-18, "Approve the wording", 2026-12-10T07:31:21Z) | PASS | The hive tasks.json, card HAG-18, humanQA entry asked 2026-12-10T06:45:01Z: `a` = "Approve the wording", `chosen` = [0], answered 07:31:21Z. A script compared the quoted summary in that question with the D-007 row at `e751458`: the row contains it word for word, in quotes. The *Agent text* marker is gone from the row. The D-041 reason now reads "(HQC-5 wording approved with D-007 on HAG-18, not on HAG-79)", which records the same approval. |
| (b) "wording pending owner approval" → "wording approved on HAG-18" | PASS | Every other changed line in `d1c55f1` is that swap: `CLAUDE.md`, `docs/architecture.md` (4), `docs/threat-model.md`, `docs/implementation-plan.md`, `docs/owner-queue.md`, ADR-0007, 0026, 0031 (2), 0034, 0036, and `docs/decisions.md` D-041. Plan E1.2 also changes "listed for owner approval" to "the approved D-007 wording gates only the HQC part"; the ML-KEM-proceeds sentence stays marked as the agent's reading. That matches the approved summary ("The HQC part is built only once its US standard (FIPS 207) is final"), so it is part of the same record. `git grep` at `e751458` finds no "pending owner approval" or *Agent text* D-007 marker outside review records. |
| (c) The record `docs/reviews/d007-hqc/3-owner-approval.md` | PASS | New file, 15 lines, lists the changes above and leaves RT-2 open. |
| (d) Merge main `0c587f3`, keeping both owner-queue blocks | PASS | `git merge-tree --write-tree d1c55f1 0c587f3` gives one conflict, in `docs/owner-queue.md`. The merged tree differs from `e751458` only there: three conflict markers removed and one blank line added between the H4-2 block and the E0.4-1 block. Both blocks are kept whole. No other file differs. |

`d1c55f1` touches no file outside those listed above.

## Outside the range: 4c6bdde

`4c6bdde` ("docs: D-007 test builds may use ML-KEM alone until FIPS 207 (HAG-18)") was pushed at 2026-12-10T07:43:38Z, after this check was set. It records the owner's RT-2 answer (HAG-18, "Yes, test builds only", 07:32:27Z) and adds agent wording to the D-007 row, `CLAUDE.md`, and plan E1.2, E1.5 and E14.2 (its own id for ML-KEM alone, the stub build flag, refusal by gateways, clients and the policy list). That is a change to a binding row with how-to wording that goes past the option's words. This check was not asked to judge it and does not. It needs its own check before PR #16 can merge.

PR #18 (step 2) waits on PR #16 and was not touched.
