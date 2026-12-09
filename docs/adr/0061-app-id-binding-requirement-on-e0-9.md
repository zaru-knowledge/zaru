# ADR-0061: What binds app_id to the calling app is a requirement on E0.9

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-22; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-22 (finding F-22); answered on the hive ASK board, card HAG-39.

## Context

`app_id` is a public value of the proof, and `P` is computed from it. No doc says who fixes `app_id` on the device or what ties it to the app or page that asks for a proof.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:33:07Z). The question as the card asked it:

> **Who fixes the `app_id` a proof is made for, and must the core check that the app asking is that app?** No doc says. A hostile app or page could ask for a proof under another app `app_id`. How much that gives it depends on HAG-13: with one account shared across apps, it is the user real sign-in to the other app.

The owner's answer, word for word:

> Decide it with HAG-13, as a requirement on E0.9

The option the owner chose, as the card showed it, word for word:

> **Decide it with HAG-13, as a requirement on E0.9**
>
> The spec says how `app_id` is fixed and what ties it to the caller on each platform. Consultant review. E8.1 waits on both.

It matches option A of the entry.

## Consequences

- **Requirement on E0.9 ★.** The spec says how `app_id` is fixed and what ties it to the caller on each platform, under consultant review (the option's words).
- It is decided together with E0.6-4, now answered: one account per app, on each device ([ADR-0047](0047-one-account-per-app-on-each-device.md)).
- E8.1 waits on both, as the option says.
