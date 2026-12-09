# ADR-0040: The sign-in proof must tie `k_id` to the enrolled leaf

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-8.
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-8 (finding F-08); answered on the hive ASK board, card HAG-21.

## Context

The proof statement in `architecture.md` (Sign-in) has five relations. The leaf uses `s_d` and `r`; the pseudonym uses `k_id`; none ties the two. `architecture.md` (Keys on the device) says `s_d` is derived from the account keys, "exact derivation per OP-1", and OP-2 speaks of enrollment "for an existing pseudonym", so the docs expect a tie that the statement lacks. The plan's row for E2.2 lists the same relations. As written, a member with any valid leaf could prove under any `k_id`.

## Decision

Decided by the owner on 2026-12-09. The answer, word for word:

> Make it a stated requirement on E0.9

The question as the card asked it:

> **Should the sign-in proof be required to show that the account key `k_id` and the device secret `s_d` belong to the same account?** As written, nothing ties them: a thief holding a victim `k_id` and their own valid leaf could sign in as the victim, and one device could show an app unlimited pseudonyms.

The option the owner chose, as the card showed it, word for word:

> **Make it a stated requirement on E0.9**
>
> Cannot be missed. A larger circuit, which bears on proving time (OP-6).

It matches option A of the entry; the entry's text, which the card did not show in this form (entry text, not owner words):

> **A. Make it a stated requirement on E0.9:** the statement must include the tie, and `architecture.md` is corrected when OP-1 is resolved.

## Consequences

- **Requirement on E0.9 ★.** The protocol specification must give a sign-in proof statement that shows `k_id` and `s_d` belong to the same account. How it does so is for E0.9 and the consultants; this record fixes no construction.
- E2.2 ★ builds the circuit from the specification, not from the five relations as they stand in `architecture.md` and in the plan's E2.2 row.
- A larger circuit bears on proving time (OP-6), as the card's option said.
- `architecture.md` (Sign-in) is to be corrected for the tie. The entry's option adds "when OP-1 is resolved"; that timing is entry text, not shown on the card. It is a later, protected-path edit; nothing is changed now.
- The entry listed E2.2 ★, E0.9 and E13.3 as blocked. E2.2 and E13.3 now wait on E0.9 only.
