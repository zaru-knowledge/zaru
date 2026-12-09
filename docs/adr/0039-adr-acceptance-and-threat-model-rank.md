# ADR-0039: Who accepts an ADR, and where the threat model ranks

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-18.
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-18 (finding F-18); answered on the hive ASK board, card HAG-20.

## Context

`CLAUDE.md` counts "accepted ADRs" among the docs that settle a question, but no doc said who accepts one or how a replaced one is marked. Its reading order has six entries and no threat model. Entry E0.6-18 asked both questions.

## Decision

Decided by the owner on 2026-12-09. The answer, word for word:

> By kind; add threat model after architecture.md

That selects options 1A and 2A of the entry. Their text, word for word:

> **A. By kind.** An ADR recording an owner answer is accepted when written. An ADR of implementation mechanics is accepted when its PR merges under the merge policy. A ★ ADR also needs consultant review. A replaced ADR is marked "Superseded by NNNN".

> **A. Add it after `architecture.md`,** as a derived document that never outranks it.

The orchestrator relayed the first rule as covering "an owner answer or decision".

## Consequences

- **Statuses on this branch.** The rule names three kinds of record. Applied to the seeded log:
  - Records 0001 to 0028 are Accepted. Each restates one row of `decisions.md`, which is an owner decision.
  - Record 0029 is implementation mechanics. It stays Proposed until the pull request that adds it merges.
  - Records 0030 to 0038 restate sections of `architecture.md`. The rule does not name that kind. The most cautious reading is used: they are not treated as records of an owner answer or decision, so they are Proposed. They become Accepted when their pull request has merged and the consultants have reviewed them, because they record protocol design and D-023 has the consultants review protocol ADRs. Nothing rests on their status meanwhile: `architecture.md` outranks them and binds as written. The owner can set a different reading.
  - Records 0039 to 0045 record owner answers and are Accepted when written.
- **Replaced records** are marked "Superseded by NNNN". None is replaced yet.
- **Reading order.** `docs/threat-model.md` joins the reading order in `CLAUDE.md` after `architecture.md` and never outranks it. `CLAUDE.md` is a protected path, so the edit is not made on this branch; it goes through the protected-path process. Section 1 of the threat model already says `decisions.md` and `architecture.md` outrank it.
- **Lasting rule.** `CLAUDE.md` (How to raise a request) asks that an answer which sets a lasting rule be proposed for `decisions.md`. The proposed entry is in the E0.6 fix report for the owner to approve (H7). `decisions.md` is not changed here.
- [ADR-0029](0029-adr-log-format.md) item 3 and [template.md](template.md) now carry the three status values.
