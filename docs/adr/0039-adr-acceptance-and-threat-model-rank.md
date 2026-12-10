# ADR-0039: Who accepts an ADR, and where the threat model ranks

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-18.
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-18 (finding F-18); answered on the hive ASK board, card HAG-20.

## Context

`CLAUDE.md` counts "accepted ADRs" among the docs that settle a question, but no doc said who accepts one or how a replaced one is marked. Its reading order has six entries and no threat model. Entry E0.6-18 asked both questions.

## Decision

Decided by the owner on 2026-12-09. The answer, word for word:

> By kind; add threat model after architecture.md

The question as the card asked it:

> **Who moves an ADR (architecture decision record) from proposed to accepted, and should `docs/threat-model.md` join the reading order in `CLAUDE.md`?** `CLAUDE.md` counts accepted ADRs as settling a question but no doc says who accepts one.
>
> "By kind" means: an ADR recording your answer is accepted when written; a mechanics ADR when its pull request merges; a ★ ADR also needs consultant review.

The option the owner chose, as the card showed it, word for word:

> **By kind; add threat model after architecture.md**
>
> No extra work for you. Changes `CLAUDE.md`, a protected file.

It matches options 1A and 2A of the entry. Their text follows. Two clauses in it are entry text, not shown on the card and so not owner words: 'A replaced ADR is marked "Superseded by NNNN"' and "as a derived document that never outranks it".

> **A. By kind.** An ADR recording an owner answer is accepted when written. An ADR of implementation mechanics is accepted when its PR merges under the merge policy. A ★ ADR also needs consultant review. A replaced ADR is marked "Superseded by NNNN".

> **A. Add it after `architecture.md`,** as a derived document that never outranks it.

The orchestrator relayed the first rule as covering "an owner answer or decision"; "or decision" is the orchestrator's wording, not the owner's.

## Consequences

- **Statuses on this branch.** The rule names three kinds of record. Applied to the seeded log:
  - Records 0001 to 0028 restate rows of `decisions.md`, and records 0030 to 0038 restate sections of `architecture.md`. The rule does not name either kind. The owner was asked (entry E0.6-32) and answered "Keep the split" ([ADR-0054](0054-status-of-restating-adrs.md)): 0001 to 0028 are Accepted; 0030 to 0038 are Proposed until their pull request merges and the consultants have reviewed them. `architecture.md` and `decisions.md` bind as written either way.
  - Record 0029 is implementation mechanics. It stays Proposed until the pull request that adds it merges.
  - Records 0039 to 0068 record owner answers and are Accepted when written.
- **Replaced records** are marked "Superseded by NNNN" (entry text, see above; the log uses it as the format of [ADR-0029](0029-adr-log-format.md)). None is replaced yet.
- **Reading order.** `docs/threat-model.md` joins the reading order in `CLAUDE.md` after `architecture.md` (the owner's answer). That it never outranks `architecture.md` is entry text; it also follows from the order itself. `CLAUDE.md` is a protected path, so the edit is not made on this branch; it goes through the protected-path process. Section 1 of the threat model already says `decisions.md` and `architecture.md` outrank it.
- **Lasting rule.** `CLAUDE.md` (How to raise a request) asks that an answer which sets a lasting rule be proposed for `decisions.md`. The proposed entry is in the [first fix report](../reviews/e0.6-threat-model/2-fix-report.md) for the owner to approve (H7), with its wording corrected in the [second fix report](../reviews/e0.6-threat-model/4-fix-report-2.md). `decisions.md` is not changed here.
- [ADR-0029](0029-adr-log-format.md) item 3 and [template.md](template.md) now carry the three status values.
- *Note, 2026-12-10: consultant review is replaced by the D-048 review (HAG-82); read "the consultants" here as that review.*
