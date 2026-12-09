# ADR-0049: How membership roots are published is an open problem for E0.9

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-10; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-10 (finding F-10); answered on the hive ASK board, card HAG-27.

## Context

A proof reveals its root `R`. Clients refuse a root that is not in the log, but a server can log many roots and hand different ones to different clients; each passes the consistency check, and the root then narrows down who signed in. No doc limits how often roots are published or says which root a client must use.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:06:46Z). The question as the card asked it:

> **Should the spec limit how often membership roots are published and say which root a client must use?** A proof reveals its root. A server can log many roots and hand different ones to different clients; each passes the consistency check, and the root then narrows down who signed in.

The owner's answer, word for word:

> Open problem for E0.9

The option the owner chose, as the card showed it, word for word:

> **Open problem for E0.9**
>
> Proper review. E0.9 grows.

It matches option C of the entry.

## Consequences

- E0.9 ★ takes, as a named item, how often membership roots are published and which root a client must use. It ends as an ADR.
- No rule is fixed now. The option's example in the entry (roots on a fixed public schedule) is not decided.
- It ties in with [ADR-0041](0041-strict-mode-wording-stands.md), which already asks E0.9 how stale a root may be.
- The entry listed E0.9, E4.1, E4.2, E5.1, E5.3 and E13.4 as blocked; they now wait on E0.9.
