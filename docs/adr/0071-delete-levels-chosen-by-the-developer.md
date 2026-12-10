# ADR-0071: Deletion: the developer chooses what delete means, and Zaru offers secure deletion at several levels

- **Status:** Accepted. Records the owner's answer to part (a) of owner-queue entry E0.6-26; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-26, part (a) (finding F-26); answered on the hive ASK board, card HAG-49, its second question. Research: `docs/research/doc-conflicts-sdk-review.md` on branch `research-doc-conflicts`, with its independent check.

## Context

D-013 says vault writes are "append-only"; `architecture.md` has a delete that "reveals a per-record delete preimage", and E6.1 builds deletes. The owner's first answer on HAG-49 asked for a review; the review and its check were done, and the card asked part (a) again.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:53:02.289Z). The question as the card asked it:

> **When an app deletes a user's record, what must Zaru guarantee?** This is conflict (a): D-013 says the vault is append-only, while the architecture and plan have deletes. The review you asked for is written; its independent check failed it on two points, both folded in below, and confirmed its sources.
>
> Why it matters to a company integrating the SDK: "delete" is part of create, read, update, delete, and a company may have legal duties to erase data. That legal side is a question for counsel, not something agents can advise on.
>
> What the check added:
>
> - If the server simply removes a record, other devices cannot tell "deleted" from "the server is hiding it". So removal must always leave a delete marker.
> - Destroying a key means re-writing the surviving records in one burst, which can link them as one user's.
>
> The mechanism is designed in the protocol spec (E0.9) and reviewed by the consultants. Any option but the second changes the wording of D-013; I bring you that text to approve.

The owner's answer, word for word:

> Determine the best solution such that the developer can determine what their definition of delete. Zaru as a system as a whole can attempt to securely delete at various levels.

The answer is free text and names no option. The card's options, as the card showed them:

Option 1 (the card recommended it):

> **Three kinds of delete, by purpose**
>
> A delete marker by default; removal of the stored ciphertext to free space, always with a marker; key destruction for erase-everything. Most useful to integrators. Most to design and audit.

Option 2:

> **Append-only, as D-013 says**
>
> A delete is only a marker. The encrypted data stays for good, storage grows, and a future key leak opens deleted records. Simplest and easiest to audit. An app with erasure duties may not be able to use it.

Option 3:

> **Marker plus removal, no key destruction**
>
> Covers ordinary deletes and storage. No erase-everything beyond deleting each record.

Option 4:

> **Ask counsel first**
>
> The erasure question joins the brief for counsel (H6); you choose after their answer. The API spec (E8.1) keeps delete open meanwhile.

## How it is applied (agent reading, not owner words)

The answer is read as a direction: the developer chooses which kind of delete an app uses, and Zaru provides secure deletion at more than one level. Of the card's options it is closest to the first ("Three kinds of delete, by purpose"), but it does not choose it, and this record does not treat it as chosen. The card said that any option but the second changes the wording of D-013, and that the text comes to the owner to approve.

## Consequences

- **Requirement on E0.9 ★ (under OP-5).** The spec designs deletion as a set of levels a developer can choose from. The two points the card carried from the check apply to any design: removal must always leave a delete marker, because other devices cannot otherwise tell "deleted" from "withheld"; and destroying a key re-writes the surviving records in one burst, which can link them.
- The "append-only" wording of D-013 must change for this direction. That is a `decisions.md` change for the owner to approve (stop condition 3); the proposal is in the pending-edit list of the [second fix report](../reviews/e0.6-threat-model/4-fix-report-2.md). Until then a task that touches deletion stops (stop condition 10).
- The legal side of erasure is a question for counsel (H6), as the card said; nothing here advises on it.
- Parts (c) and (d) of E0.6-26 stay open. Part (b) is [ADR-0072](0072-hash-output-lengths-best-security-developer-choice.md). *Note: (c) settled 2026-12-10 when D-003 was approved on HAG-79.*
