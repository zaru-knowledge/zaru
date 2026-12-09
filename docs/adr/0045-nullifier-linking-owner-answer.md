# ADR-0045: Nullifier linking: the owner's answer, recorded as given

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-9. The answer fixes no construction; a follow-up question is open (E0.6-30).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-9 (finding F-09); answered on the hive ASK board, card HAG-26.

## Context

`N = SHAKE256("nf" ‖ s_d ‖ challenge)`, and the verifier chooses the challenge: the backend in strict mode, Zaru in compatibility mode. The same device and challenge give the same `N`. An issuer that repeats a challenge, or two backends that agree on one, can link sessions, and can link one user's pseudonyms across apps, since `N` does not include `app_id`. The entry offered three options: fix a construction now, rely on honest verifiers, or name it as an open problem for E0.9.

## Decision

Decided by the owner on 2026-12-09. The answer, word for word:

> I believe it should be handled like how ZCash handles their Zero Knowledge work. Zaru is inspired by ZCash.

The answer does not name option A, B or C.

## Consequences

- The answer is recorded as given. The repo docs do not describe Zcash, so this record fixes no nullifier construction, no rule on challenges and no process. Agents must not read one into it (D-028).
- What the answer selects is asked in owner-queue entry E0.6-30: which part of Zcash's approach is meant, whether it is a standing rule for all zero-knowledge design, and how it sits with D-004 and D-006.
- D-004 and D-006 are binding and unchanged. Whatever is taken from Zcash must still meet them.
- The tasks the entry listed (E0.9, E2.2, E5.2, E5.3, E8.5) stay blocked on this point until E0.6-30 is answered.
- No `decisions.md` entry is proposed from this answer until E0.6-30 says what the rule is.
