# ADR-0078: No web release until signed bundles exist; ask the consultants about app delivery

- **Status:** Accepted. Records the owner's answer to the second ask on hive card HAG-51; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** hive ASK board, card HAG-51 ("Approve new decisions.md entries D-029 to D-032"), second ask, answered 2026-12-09T15:00:16.178Z. Recorded on branch `plan-review-1` after the plan review's red team (should-fix 3) and second review (B2). Bears on D-016, D-031 and D-032 (both approved on the same card, ask 1, and not yet in `decisions.md`) and plan tasks E8.10, E12.4 and E12.11.

## Context

On the first ask of card HAG-51 the owner approved D-029 to D-032 (`chosen` all four) and added a note asking that they be quantum secure. D-031 (client-code delivery is a non-goal, with a build check) and D-032 (the web statement until signed bundles) are statements of where quantum security does not reach, so the card asked a second time how to handle them.

## Decision

Decided by the owner on 2026-12-09. The question as the card asked it (asked 2026-12-09T14:42:24.835Z):

> **Your note asks that these be quantum secure. Two of the four are statements of where quantum security does not reach; how do you want them handled?** All four are recorded as approved.
>
> - **D-029** (ADR rule) is process only, and **D-030** (no attribution to developers) is a privacy rule. Neither rests on any cryptography.
> - **D-031** says Zaru does not vouch for app code as delivered by app stores and operating systems. Those sign with classical signatures that your D-004 attacker can forge, and Zaru cannot change that. What it adds is a build check of the SDK files against the release log, which is signed with SLH-DSA.
> - **D-032** says web clients depend on TLS and the code server until signed bundles arrive (task E12.11, milestone M4). Until then the web is not secure against your attacker.
>
> No wording can make these two quantum secure. The choice is whether to state the limits, as approved, or to hold releases until they are closed.
>
> The second half of your note (easy integration for authentication, authorization and data create, read, update, delete) goes to the API spec task (E8.1) as a requirement.

The card's options, as the card showed them:

Option 1 (the card recommended it):

> **Keep as approved: state the limits**
>
> The web limit closes at M4 with signed bundles. App-store delivery stays a stated non-goal, with the build check. Docs and SDK labels say so plainly.

Option 2 (the owner chose it):

> **No web release until signed bundles exist**
>
> D-032 changes: web support waits for E12.11. Mobile is unaffected. This moves web out of the first release.

Option 3 (the owner chose it):

> **Ask the consultants what more can be done for app delivery**
>
> D-031 stays for now; the question of hardening app delivery beyond the build check is added to the consultant list.

The owner's answer, word for word (`chosen` [1, 2], the second and third options):

> No web release until signed bundles exist; Ask the consultants what more can be done for app delivery

## How it is applied (agent reading, not owner words)

- **D-032 as approved is changed:** the second option's own words are "D-032 changes: web support waits for E12.11. Mobile is unaffected. This moves web out of the first release." "First release" means the MVP, milestone M3 (card HAG-69, ask 2, recorded in [ADR-0077](0077-zero-knowledge-authorization-early.md)). The new D-032 wording, and the D-016 wording ("MVP client platforms: iOS, Android, Web"), are the owner's to approve: owner-queue entry PLAN-5 (card HAG-67, Q3), which also asks whether signed bundles (E12.11) stay at M4 or are pulled into M3. `decisions.md` is not edited here.
- **D-031 stays as approved, for now:** the third option says "D-031 stays for now". The question of hardening app delivery beyond the build check goes on the consultant list: [H4 crypto consultants](../owner/H4-crypto-consultants.md), review package, specific questions.
- **Web is still built and tested** on the plan's schedule (regression app on iOS, Android and Web, D-025); only its release waits for E12.11. Pre-release web builds keep the lower-assurance statement of [ADR-0068](0068-metering-rule-web-sealing-and-web-claim.md) until E12.11 shows the reliance on the code server and TLS is gone.

## Consequences

- `docs/implementation-plan.md` cites this ADR where it says the web releases only with signed bundles: the plan-review note, the definition of done, the out-of-scope list, E8.10, E12.4, E12.11 and the key-risks table.
- E8.10 publishes for iOS and Android; the published package declares no web platform, or its web implementation refuses to start, until E12.11. E12.4 (the TypeScript SDK) depends on E12.11.
- The second half of the owner's note on the first ask (easy integration for authentication, authorization and data create, read, update, delete) is, as the card's second question said, a requirement for the API spec task (E8.1); this record does not change that.
