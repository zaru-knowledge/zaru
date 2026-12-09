# ADR-0073: Whether the host app is trusted with its users' keys: research first

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-34; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)). The question itself stays open until the research returns.
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-34, from the E0.6 red team (blocker B2) on threat-model threats B-7 and C-13; answered on the hive ASK board, card HAG-63.

## Context

The owner chose one account per app ([ADR-0047](0047-one-account-per-app-on-each-device.md)), whose option says "Keys never leave that app sandbox". The SDK runs inside the host app, so that sandbox is the host app's own: the app's code can read `k_id`, `k_data` and the decrypted data and could send them to its backend. The threat model had marked B-7 and C-13 as answered by that phrase.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:56:46.640Z). The question as the card asked it:

> **Is the app that embeds the SDK trusted with its own users’ keys and data?** You chose one account per app (HAG-13). The SDK runs inside the app, so the app’s own code can read that account’s keys (`k_id`, `k_data`) and the decrypted data, and could send them to its backend. The threat model marked this as answered by "keys never leave the app sandbox", but the sandbox is the app’s own.
>
> What I know: the damage stops at that one app’s account, which is what per-app accounts buy. I know of no way for an SDK to hide keys from the app it runs in; I have not researched it.

The owner's answer, word for word:

> Research it first, determine what the secure protocol is and determine the balance of that with how a developer would utilize Zaru in a broad way.

The answer is free text and names no option. The card's options, as the card showed them:

Option 1 (the card recommended it):

> **Accepted limit, stated in the docs**
>
> A malicious or hacked app can read its own users’ data in that app, and nothing in other apps. Written beside D-003; the wording comes to you.

Option 2:

> **Ask E0.9 and the consultants first**
>
> They say whether the SDK can keep any key from its host app. Until then the docs make no claim either way.

Option 3:

> **Not acceptable**
>
> Keys must live outside each app, for example in a separate Zaru app or an operating-system service. Per-app accounts and the SDK design would change.

## Consequences

- Research first: what the secure protocol is, balanced against how developers would use Zaru broadly (the owner's words). It runs separately; its options come back to the owner.
- Until the owner answers on the research, the docs make no claim either way about the host app. Threat-model threats B-7 and C-13 are open. No task may cite "keys never leave that app sandbox" (ADR-0047) as protection against the host app itself; E8.1, E3.1 and E9.5 in particular.
