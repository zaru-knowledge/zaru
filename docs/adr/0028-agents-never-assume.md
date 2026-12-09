# ADR-0028: Agents never assume; they ask the owner

- **Status:** Accepted. This is binding decision D-028.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-028. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-028 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-028, word for word:

> Owner instruction 2026-12-08: "never make assumptions, always pause to clarify from user". Supersedes the earlier "decide and record as ADR" default. On the same day the owner confirmed the implementation-mechanics exception, and that outside messages always go through the owner (H11).

## Decision

D-028, word for word:

> **Agents never assume; they pause and ask the owner.** If the docs don't settle a question, the affected task stops and an `owner-needed` request is raised (options, pros and cons, recommendation). Agents decide alone only on reversible implementation mechanics inside an already-specified design. Irreversible or public actions, outside contact, spending, credentials, security incidents and persistent blockers always pause (stop conditions in `CLAUDE.md`). Silence is never approval.

## Consequences

Each line is traced to the docs; none adds a decision.

- `CLAUDE.md` (Never assume; Stop conditions) spells out the rule, the exception for implementation mechanics, and how to raise a request.
- Requests go to `docs/owner-queue.md` until the GitHub repo exists (H1), then to issues labelled `owner-needed`.
- An owner answer is recorded as an ADR in this log, or proposed as an entry for `decisions.md` if it sets a lasting rule (`CLAUDE.md`, How to raise a request).
- A choice of implementation mechanics goes in the PR description, or in an ADR if it is structural.
