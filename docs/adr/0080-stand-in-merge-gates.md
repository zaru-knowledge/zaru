# ADR-0080: Stand-in merge gates until CI, the regression app and the red-team harness exist

- **Status:** Accepted (records an owner answer; [ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09 (answer); recorded 2026-12-09 by docs sync 1.
- **Source:** hive ASK card HAG-7, answered 2026-12-09T14:21:35.757Z. No owner-queue entry; the card was raised before the queue entries for E0.1.

## Context

`CLAUDE.md`'s merge policy needs CI (E0.2), the regression app (E9.1) and the red-team check (E13.1). All three depend on E0.1, so the first branches could not meet the policy as written. The card asked, word for word:

> **What should gate a merge to `main` until the real gates exist?** The merge policy needs CI (E0.2), the regression app (E9.1) and the red-team check (E13.1). All three depend on E0.1, so the first branches cannot meet the policy as written.
>
> Nothing merges until you answer. Reviews are running meanwhile.

## Decision

The owner chose "Stand-in checks by agents". The option as the card showed it:

> **Stand-in checks by agents**
>
> Every branch: one independent reviewer temp that also builds and tests locally. Protected paths: a second reviewer plus one red-team temp with its own attack brief. Findings are recorded in the repo, and these merges are re-checked once the real gates exist.

## Consequences

- Review reports for these merges are kept word for word in `docs/reviews/`, one folder per branch ([reviews/README.md](../reviews/README.md)).
- Every merge made under these gates is re-checked once E0.2, E9.1 and E13.1 exist. E0.2 merged on 2026-12-09; E9.1 and E13.1 have not, so the stand-in gates still apply to the parts those tasks cover.
- On the private repo GitHub does not enforce reviews under the free plan (owner-queue H1-2, "Free for now"), so these gates hold only because agents follow them. On card HAG-76 the owner chose "Go public now, after a history scan for secrets"; going public, which brings GitHub enforcement, is pending.
- The stand-in gates replace only the missing CI, regression-app and red-team-harness checks. The ★ requirements in `CLAUDE.md` (at least 3 independent red-team agents with different attack briefs, and consultant sign-off) are unchanged. *Note, 2026-12-10: consultant review is replaced by the D-048 review (HAG-82); read "the consultants" here as that review.*
