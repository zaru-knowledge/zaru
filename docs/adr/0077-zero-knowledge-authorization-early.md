# ADR-0077: Zero-knowledge authorization is to be got right early

- **Status:** Accepted. Records the owner's two answers to owner-queue entry PLAN-2; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** owner-queue entry PLAN-2, from the plan review the owner asked for on 2026-12-09; answered on the hive ASK board, card HAG-69, which asked twice.

## Context

The owner names three things Zaru serves: authentication, authorization, and data create, read, update and delete. The plan covers sign-in and storage; "ZK attribute policies" sit at milestone M6, outside the MVP (M3).

## Decision

Decided by the owner on 2026-12-09. The card asked twice. Each question as it was asked, and the owner's answer to it, word for word, in order:

**Ask 1** (asked 2026-12-09T15:09:14.307Z):

> **What should "authorization" mean in the first release?** You name three things Zaru serves: authentication, authorization, and data create, read, update, delete. The plan covers sign-in and storage. It has no authorization feature before milestone M6, where "ZK attribute policies" sit: proving a fact about a user, such as a role, without revealing who they are.
>
> I read the plan goal, milestones and decisions for this, not every task row.

The card's options, as the card showed them:

Option 1:

> **The app decides, keyed on the Zaru user ID**
>
> Zaru gives each user a stable ID per app. The developer keeps roles and permissions in their own backend against that ID. The SDK documents the pattern. No new cryptography.

Option 2:

> **Zero-knowledge authorization in the first release**
>
> A user proves a role or attribute without revealing which user they are. Pulls M6 work forward: a new circuit, issuer keys and more audit scope.

Option 3 (the card recommended it):

> **Both, staged**
>
> The first option ships in the first release. The protocol spec (E0.9) designs the zero-knowledge form so the API leaves room for it; it is built after the MVP.

Answer 1 (answered 2026-12-09T15:14:13.497Z):

> Tell me what 'release' means in all of this context. I'm imagining that this entire roadmap implementation plan is 1 release, the MVP. After that, we make fine-tuned adjustments because this entire thing must be built for anything to work.

This answer is free text, names no option and asks what "release" means.

**Ask 2** (asked 2026-12-09T15:14:30.375Z):

> **Where should the MVP line sit, and where does authorization fall?** By "first release" I meant the MVP, which the plan puts at milestone M3. The plan has seven milestones:
>
> - **M0 to M3** build what must exist for anything to work: sign-in, the vault, pairing, recovery, the SDK, audits. M3 is the MVP.
> - **M4** is the public launch: independent relay and witnesses, second cloud, signed web bundles.
> - **M5 and M6** add to a working product: more SDKs, sharing, guardians, ORAM (a stronger way to hide data access), zero-knowledge attribute policies.
>
> So not all of it must be built for it to work; M5 and M6 are additions. Making all seven the MVP means outside developers test nothing until every addition is done.

The card's options, as the card showed them:

Option 1 (the card recommended it):

> **MVP stays at M3; authorization staged**
>
> In the MVP the app decides permissions, keyed on the Zaru user ID. The protocol spec (E0.9) designs zero-knowledge authorization now so the API leaves room; it is built after M3.

Option 2:

> **MVP stays at M3; zero-knowledge authorization pulled into it**
>
> A user proves a role or attribute without revealing who they are, in the MVP. Adds a circuit, issuer keys and audit scope to M3.

Option 3:

> **The whole plan, M0 to M6, is the MVP**
>
> One release with everything. Nothing reaches outside developers until sharing, guardians, ORAM and the extra SDKs are done.

Answer 2 (answered 2026-12-09T15:16:26.040Z):

> zero knowledge is important to be to get correct earlier

This answer is free text and names no option.

## How it is applied (agent reading, not owner words)

Zero-knowledge authorization is designed in the protocol spec (E0.9) and built inside the MVP (M3). The second answer is read against the second ask, which put the MVP at M3: getting zero knowledge "correct earlier" places zero-knowledge authorization inside M3 rather than after it. The answer does not choose an option, and the card's second option also names the cost: "Adds a circuit, issuer keys and audit scope to M3."

## Consequences

- **Requirement on E0.9 ★.** Design zero-knowledge authorization: a user proves a role or attribute without revealing who they are, within D-004 to D-009.
- The plan must move zero-knowledge authorization from M6 into M3, with the tasks it needs (a circuit, issuer keys, audit scope). `docs/implementation-plan.md` is a protected path and is not edited here; the edit is listed in the [second fix report](../reviews/e0.6-threat-model/4-fix-report-2.md). It is a ★-scale change, so the merge policy's red-team and consultant steps apply.
- The first answer's picture of the whole plan as one release is answered by the second ask; the MVP line stays at M3 in the docs until the plan is edited.
