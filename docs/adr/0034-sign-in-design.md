# ADR-0034: Sign-in: global membership tree, proof statement and the two flows

- **Status:** Accepted. Records `architecture.md` as written by the owner on 2026-12-08. Open problems OP-1, OP-2, OP-6 and OP-7 still apply.
- **Date:** 2026-12-08
- **Source:** [docs/architecture.md](../architecture.md), Sign-in. Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right.

## Context

D-002 requires that the server can't learn who signed in. D-006 fixes the proof system. D-012 defines strict and compatibility modes.

## Decision

**Enrollment (once per device).** The device creates its secret and inserts the leaf `C = SHAKE256-512("leaf" ‖ s_d ‖ r)` into the *global* membership tree, through OHTTP. One tree spans every tenant, so each user hides among all users. The server stores only `C`. How enrollment is authorized for an existing account is open problem OP-2.

**Proof statement (both modes).** "I know `s_d`, `r`, `k_id` and a Merkle path such that:

- `C` is a leaf under root `R`;
- `R` is published in the log;
- `C` isn't revoked (non-membership in the revocation set);
- `P = SHAKE256("sub" ‖ k_id ‖ app_id)`;
- `N = SHAKE256("nf" ‖ s_d ‖ challenge)`."

The proof reveals only `R`, `P`, `N`, `app_id` and the challenge.

**Strict mode (default).** The app backend issues the challenge. The device proves in the background. The backend verifies with the server SDK against a log-consistent root and stores `N` to stop replay. The backend runs its own session from there. Zaru is never contacted, beyond the client's PIR fetch of a fresh Merkle path.

**Compatibility mode.** The Zaru identity service issues the challenge through OHTTP, verifies the proof and checks the nullifier. It issues an ES256 compact JWT with `sub = P`, plus a detached ML-DSA-87 signature, valid for 15 minutes. The issuer sees `P`, `app_id` and the time. The mode is labelled "classical security only".

**Fetching a Merkle path without revealing the leaf.** Clients fetch their authentication path by PIR over the path table, or download whole tree levels when the tree is small. They check the resulting root against the log.

## Consequences

- The circuit is E2.2 ★, revocation non-membership is E2.3 ★, the verifier is E2.5, the phone and web prover is E2.6. Enrollment is E5.1 ★, compat sign-in E5.2 ★, the strict protocol E5.3 ★, the OIDC provider E5.4.
- Revoking a device without linking it to the account is open problem OP-1. A small early anonymity set is open problem OP-7, met by the single global tree, published set-size metrics and a developer warning below a threshold.
- The formal model covers enrollment and both sign-in modes (E10.1).
- [docs/threat-model.md](../threat-model.md) records four threats to this design that the docs do not answer: nothing in the statement ties `k_id` to the enrolled leaf (F-08), a repeated challenge makes nullifiers linkable (F-09), many logged roots can still split the anonymity set (F-10), and nothing bounds new enrollments (F-11).
