# ADR-0050: One account per physical device is a goal for E0.9, enforced only if a clean design exists

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-11; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-11 (finding F-11); answered on the hive ASK board, card HAG-28.

## Context

Any device can insert a leaf through OHTTP, and OP-2 covers enrollment for an existing account only. Rate-limit nullifiers bound what one member does, not how many members exist. `architecture.md` (Threat model) says the spammer must not get unbounded writes or sign-ins. The card was asked three times; each answer is below.

## Decision

Decided by the owner on 2026-12-09. The card asked three times. Each question as it was asked, and the owner's answer to it, word for word, in order:

**Ask 1** (asked 2026-12-09T13:57:42Z):

> **What stops one attacker from enrolling unlimited first devices?** Rate limits bound what one member does, not how many members exist, so many accounts mean many quotas.

Answer 1 (answered 2026-12-09T14:09:51Z):

> Define what first devices is and in what scenario would this happen? Are you talking about me as an individual deciding to make uniquely separate 'accounts' with my various physical devices? If a user wants to do that, then they can. Are you talking about if one singular physical device attempts to make multiple 'accounts' on one device? They can do that as well, during the sign in process, they'd have to choose. Is the latter secure?

This answer is free text and names no option.

**Ask 2** (asked 2026-12-09T14:10:12Z):

> **Should anything make it costly for a script to create accounts in bulk?** Your answer is recorded: a person may have several accounts, on several devices or on one, and picks one at sign-in. That is fine for the user own security.
>
> The open point is volume, not people. Enrollment is anonymous and free, so a script can create a million accounts. Each account brings its own quota of vault writes and sign-ins, so the per-account limits stop bounding abuse, and a banned user simply makes a new account. Zaru cannot limit by IP or identity because it sees neither.

Answer 2 (answered 2026-12-09T14:17:42Z):

> Hmmm.. in that case, let's actually limit it to one account per physical device.

This answer is free text and names no option.

**Ask 3** (asked 2026-12-09T14:18:10Z):

> **How should "one account per physical device" be enforced?** Recorded as your direction. Three facts stand in the way:
>
> - A rule inside the SDK stops honest users only. A script does not run the SDK.
> - For the server to enforce it, a device must prove it is real and not yet used. The tools phones offer for that (Apple App Attest, Android key attestation) are elliptic-curve signatures, which D-004 bans as load-bearing, and browsers have no equivalent.
> - The check must not let Zaru recognise a device, or sign-ins become linkable (D-002).
>
> It also bears on HAG-13: one account per device in total means every app on the device shares it.

Answer 3 (answered 2026-12-09T14:18:41Z):

> A goal for E0.9, enforced only if a clean design exists

That answer chose this option, as the card showed it, word for word:

> **A goal for E0.9, enforced only if a clean design exists**
>
> The consultants look for a way to bind one account to one device that identifies nobody and rests on no number theory. If none exists, it comes back to you.

The card's third ask was a follow-up of its own; its options are not the entry's options.

## How it is applied (agent reading, not owner words)

The second answer ("limit it to one account per physical device") is read as replacing the first answer's "If a user wants to do that, then they can" for several accounts on one device; the third answer then sets how that limit is pursued. Per [ADR-0047](0047-one-account-per-app-on-each-device.md), the option the owner chose on E0.6-4 says "the device limit applies per app". Until E0.9 finds a design, no doc limits account creation.

## Consequences

- **Goal for E0.9 ★.** One account per physical device. The consultants look for a way to bind one account to one device that identifies nobody and rests on no number theory. If none exists, the question comes back to the owner (the chosen option says so).
- Platform attestation (Apple App Attest, Android key attestation) and a rule inside the SDK alone were not chosen in this answer. That is not a permanent no: if no clean design exists the question returns to the owner, who may choose differently.
- **Constraint on the goal (agent text, from the red team's S6).** With one account per app ([ADR-0047](0047-one-account-per-app-on-each-device.md)), any token that enforces uniqueness per device and app must neither carry `app_id` to Zaru (Zaru would then attribute an enrollment to a tenant, against [ADR-0042](0042-architecture-stands-on-tenants-and-metering.md)) nor be the same across apps (Zaru would then link one device's accounts across apps, against ADR-0047). If no design meets both, the goal returns to the owner.
- Bulk creation of accounts by a script stays unbounded until E0.9 reports. If E0.9 finds no clean design, it returns to the owner with the goal.
- The entry listed E0.9, E5.1 ★, E15.6 and E5.6 as blocked; they wait on E0.9.
