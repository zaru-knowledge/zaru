# ADR-0041: D-012's strict-mode wording stands, and the spec must make it true

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-2.
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-2 (finding F-02); answered on the hive ASK board, card HAG-22.

## Context

D-012 says that in strict mode Zaru "isn't contacted and learns nothing". `architecture.md` (Guarantees, property 3) says Zaru "doesn't learn that a sign-in happened at all". The same doc (Sign-in) has the client make a PIR fetch of a fresh Merkle path and the backend verify against a log-consistent root. A fetch made at sign-in time tells Zaru that some sign-in is happening.

## Decision

Decided by the owner on 2026-12-09. The answer, word for word:

> Keep the wording and make it true

The question as the card asked it:

> **In strict mode, must Zaru truly see nothing, or may it see an anonymous Merkle-path fetch and the backend requests for log roots?** D-012 says Zaru "isn’t contacted and learns nothing", but the design has the client fetch a fresh path at sign-in and the backend fetch roots from the log.

The option the owner chose, as the card showed it, word for word:

> **Keep the wording and make it true**
>
> The spec separates fetches from sign-ins, for example on a schedule. D-012 holds. Needs rules on how stale a root may be, which delays revocation.

It matches option A of the entry; the entry's text, which the card did not show in this form (entry text, not owner words):

> **A. Keep the wording and make it true.** The spec separates path and root fetches from sign-ins, for example by fetching on a schedule.

## Consequences

- D-012 and property 3 stand as written. Neither doc changes.
- **Requirement on E0.9 ★.** The specification must say how Merkle-path fetches and root fetches are separated from sign-ins. "Fetching on a schedule" was the option's example, not a decision.
- The specification then needs a rule for how stale a root may be, which delays revocation. The owner accepted that cost with option A. It ties in with owner-queue entry E0.6-10, still open.
- `architecture.md` (Sign-in, strict mode) says Zaru is never contacted "beyond the client's PIR fetch of a fresh Merkle path". Whether that sentence needs rewording depends on what E0.9 specifies. No edit is made now.
- No doc says a backend's requests for log roots go through OHTTP; D-014 covers "client traffic". The owner answered both related entries the same day: D-010 covers every security-relevant link, including a backend's fetch of log roots ([ADR-0055](0055-d-010-covers-every-security-relevant-link.md)), and E0.9 states which log checks the server SDK runs and whether its fetches go through OHTTP ([ADR-0067](0067-backend-split-view-requirement-on-e0-9.md)).
- The entry listed E0.9, E5.3, E12.3, E13.4 and E9.5 as blocked. They now wait on E0.9 for the mechanism, not on the owner for the requirement.
