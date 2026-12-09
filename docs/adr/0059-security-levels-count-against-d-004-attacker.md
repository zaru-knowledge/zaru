# ADR-0059: Every security level counts against the D-004 attacker

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-20; a record of an owner answer is Accepted when written ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-20 (finding F-20); answered on the hive ASK board, card HAG-40.

## Context

D-004 "covers quantum computers", and D-009 counts Grover's algorithm. D-006 asks for proven soundness "of at least 128 bits" without saying against which attacker, the pairing QR code holds "a 32-byte commitment", and several output lengths are unstated.

## Decision

Decided by the owner on 2026-12-09 (answered 2026-12-09T14:33:41Z). The question as the card asked it:

> **Must every stated security level hold against a quantum attacker, and what is the minimum?** D-004 covers quantum computers and D-009 already counts Grover. But D-006 asks for 128-bit proven soundness without saying against which attacker, the pairing QR commitment is 32 bytes, and several output lengths are unstated.

The owner's answer, word for word:

> Every level counts against the D-004 attacker

The option the owner chose, as the card showed it, word for word:

> **Every level counts against the D-004 attacker**
>
> E0.9 sets one minimum and checks each parameter against it; the consultants supply the number. May enlarge proofs and the QR code.

It matches option A of the entry.

## Consequences

- Every stated security level is counted against the D-004 attacker, quantum attacks included.
- **Requirement on E0.9 ★.** E0.9 sets one minimum and checks each parameter against it; the consultants supply the number (the option's words). That covers STARK soundness (D-006), the pairing QR commitment and the unstated output lengths.
- This may enlarge proofs (OP-6) and the QR code, as the option says.
- E2.1 ★, E2.2 ★, E3.3 ★, E1.1 and E13.3 take their parameters from that minimum.
