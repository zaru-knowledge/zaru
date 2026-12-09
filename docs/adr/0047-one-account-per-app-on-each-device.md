# ADR-0047: One account per app, on each device

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-4; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-4 (finding F-04); answered on the hive ASK board, card HAG-13.

## Context

`architecture.md` (Keys on the device) derives a pseudonym per app from one `k_id` and says rotating it "changes every app's `sub`", which reads as one account across apps. The SDK is a package inside each app, so with one shared account every app could read `k_id` and work out the user's pseudonym in every other app. The owner had set a goal of one account per physical device (E0.6-11, [ADR-0050](0050-one-account-per-device-goal-for-e0-9.md)); the card was revised to ask how that applies across apps before the owner answered.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:25:42Z). The question as the card asked it:

> **Is the account per app, or shared by every app on a device?** You set a goal of one account per physical device (HAG-28). That can mean one per app on each device, or one for the whole device.
>
> The difference matters: the SDK runs inside each app, so with one shared account every app could read the account key `k_id` and work out the user pseudonym in every other app.
>
> This shapes the API that E8.1 freezes.

The owner's answer, word for word:

> One account per app, on each device

The option the owner chose, as the card showed it, word for word:

> **One account per app, on each device**
>
> Keys never leave that app sandbox, and the device limit applies per app. No new component. A recovery kit and a pairing per app. `architecture.md` describes one account across apps and must be changed.

It matches option A of the entry, which the entry words as "One account per app install" (entry text, not shown on the card).

## Consequences

- Each app on a device has its own account: its own `k_id` and `k_data`, kept inside that app's sandbox. The option says: "A recovery kit and a pairing per app."
- "Keys never leave that app sandbox" protects against other apps, not against the host app: the sandbox is the host app's own. Whether the host app is trusted with its users' keys is open; the owner asked for research first ([ADR-0073](0073-host-app-trust-research-first.md)). No task may cite the sandbox as protection against the host app.
- E8.1 freezes the API on this basis. E7.1 (the kit) and E3.3 (pairing) work per app.
- `architecture.md` (Keys on the device, "Rotating it changes every app's `sub`") describes one account across apps and must change, as the option says. It is a protected path and is not edited here; the proposed text is in the [second fix report](../reviews/e0.6-threat-model/4-fix-report-2.md), for the owner to approve.
- The one-account-per-device goal of [ADR-0050](0050-one-account-per-device-goal-for-e0-9.md) applies per app, as the option says.
- Entry E0.6-22 (what binds `app_id` to the app that asks) was answered the same day: decided together with this answer, as a requirement on E0.9 ([ADR-0061](0061-app-id-binding-requirement-on-e0-9.md)).
