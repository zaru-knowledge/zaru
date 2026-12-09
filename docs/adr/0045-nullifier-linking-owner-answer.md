# ADR-0045: Nullifier linking: the owner's answers, recorded as given

- **Status:** Accepted. Records the owner's two answers to owner-queue entry E0.6-9; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-9 (finding F-09); answered on the hive ASK board, card HAG-26.

## Context

`N = SHAKE256("nf" ‖ s_d ‖ challenge)`, and the verifier chooses the challenge: the backend in strict mode, Zaru in compatibility mode. The same device and challenge give the same `N`. An issuer that repeats a challenge, or two backends that agree on one, can link sessions, and can link one user's pseudonyms across apps, since `N` does not include `app_id`. The entry offered three options: fix a construction now, rely on honest verifiers, or name it as an open problem for E0.9. The card was asked twice.

## Decision

Decided by the owner on 2026-12-09. Each question as the card asked it, and the owner's answer to it, word for word, in order:

**Ask 1** (asked 2026-12-09T13:57:42Z):

> **What stops a verifier from repeating a challenge so that two sign-ins by one device give the same nullifier?** The nullifier is a hash of the device secret and the challenge only. A repeated or shared challenge links sessions, and links one user across apps.

Answer 1 (answered 2026-12-09T14:05:59Z):

> I believe it should be handled like how ZCash handles their Zero Knowledge work. Zaru is inspired by ZCash.

**Ask 2** (asked 2026-12-09T14:06:47Z):

> **How should "handle it like Zcash" be applied to the sign-in nullifier?** In Zcash the nullifier comes only from the holder secret key and a value fixed when the note was made; the verifier supplies nothing, so it cannot force two nullifiers to match. Zaru derives its nullifier from a challenge the verifier chooses, which is the gap.
>
> One limit: Zcash builds this with elliptic curves, which D-004 bans. Only the structure can carry over, rebuilt on SHAKE256.

Answer 2 (answered 2026-12-09T14:08:18Z):

> If we can do what ZCash does but with the better encryption algorithm, then do so. Otherwise, go with the option that is always the most secure from all ends.

Neither answer names a lettered option, of the entry or of the card.

## How it is applied (agent reading, not owner words)

The second answer is read as a direction for E0.9: do what Zcash does, as the second ask described it (the verifier supplies nothing to the nullifier), with "the better encryption algorithm" read as the approved primitives of D-005 to D-009; if that cannot be done, E0.9 takes the most secure option. What counts as most secure "from all ends" is for E0.9 and the consultants to show. The second ask's phrase "the verifier supplies nothing" is not read literally: a nullifier that depends on the device alone would never change and would link every sign-in of that device, across apps too, which is the opposite of the aim in the Consequences below. The direction is bounded by that aim: `N` must not link sign-ins or apps beyond what `P` already does, with `app_id` and a value from the client as the safeguards the second ask relied on. If the Zcash structure cannot meet that, the owner's fallback applies. The construction itself is not fixed here. E0.9 is ★, so the merge policy's consultant sign-off applies.

## Consequences

- **Direction for E0.9 ★.** The specification must give a nullifier construction that stops a verifier from making two sign-ins by one device produce the same nullifier, following the direction above. Replay protection must still hold (`architecture.md`, Sign-in).
- D-004 to D-009 are binding and unchanged. Whatever is taken from Zcash must still meet them; the second ask said that only the structure can carry over, rebuilt on SHAKE256.
- E2.2, E5.2, E5.3 and E8.5 now wait on E0.9 for the construction, not on the owner.
- Whether the Zcash reference is a standing rule was asked in owner-queue entry E0.6-30, part 2. The owner answered "A design reference, not a rule" ([ADR-0069](0069-zcash-is-a-design-reference-not-a-rule.md)). No `decisions.md` entry is proposed from these answers.
- E0.9 is told that the condition may fail: if no construction meets the aim without linking, the result returns to the owner.
