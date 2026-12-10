# ADR-0034: Sign-in: global membership tree, proof statement and strict mode

- **Status:** Proposed. Records `architecture.md` as edited on 2026-12-09 to match the owner's answers (docs sync 1 and docs sync 2). It becomes Accepted when the pull request that adds it has merged and the consultants have reviewed it ([ADR-0054](0054-status-of-restating-adrs.md)). `architecture.md` binds meanwhile.
- **Date:** 2026-12-08; re-synced 2026-12-09 (docs sync 2)
- **Source:** [docs/architecture.md](../architecture.md), Sign-in. Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right, except where a later owner answer, recorded in an Accepted ADR, changes the section. There neither text simply wins: until `architecture.md` is edited, a task touching that point stops and asks the owner (`CLAUDE.md`, stop condition 10). Text marked *(proposed D-0xx)* rests on a row of the proposed batch in `decisions.md` and binds only once the owner approves that row.

- **Folded in by the re-sync:** [ADR-0048](0048-sdks-provide-the-strict-mode-channel.md) (the SDKs provide the channel), [ADR-0076](0076-no-elliptic-curve-signatures-anywhere.md) and HAG-67 Q1 (compatibility mode dropped for good), HAG-64 and HAG-77 DS-2 (backend key chain; proposed D-040), HAG-65 (channel traffic; proposed D-041), HAG-69 and HAG-70 (ZK authorization in M3; proposed D-043) and HAG-77 DS-1 (strict mode defined in proposed D-034). These answers are now part of the Decision below.

## Context

D-002 requires that the server can't learn who signed in. D-006 fixes the proof system. Strict mode, the only integration mode, is defined in proposed D-034 (it was defined in D-012, which the batch removes).

## Decision

**Enrollment (once per device).**
1. The device creates its secret.
2. It inserts the leaf `C = SHAKE256-512("leaf" ‖ s_d ‖ r)` into the *global* membership tree, through OHTTP. One tree spans every tenant, so each user hides among all users.
3. The server stores only `C`.

How enrollment is authorized for an existing account is open problem OP-2.

**Proof statement (both modes).** "I know `s_d`, `r`, `k_id` and a Merkle path such that:
- `C` is a leaf under root `R`;
- `R` is published in the log;
- `C` isn't revoked (non-membership in the revocation set);
- `P = SHAKE256("sub" ‖ k_id ‖ app_id)`;
- `N = SHAKE256("nf" ‖ s_d ‖ challenge)`."

The proof reveals only `R`, `P`, `N`, `app_id` and the challenge.

**Strict mode (the only mode, proposed D-034).**
1. The app opens a channel to its backend and checks the backend's key (below).
2. The app backend issues the challenge.
3. The device proves in the background (D-026), with the proof bound to the channel (ADR-0048).
4. The backend verifies with the server SDK against a log-consistent root and stores `N` to stop replay.
5. The backend runs its session over the channel the SDKs provide (construction per E0.9).

Zaru is never contacted, beyond the client's PIR fetch of a fresh Merkle path.

**How the app knows its backend's key (proposed D-040).** A handshake only proves that the other side holds *some* key, so the app must know the right key beforehand. The developer keeps three offline master keys, built into the app; any two of them must sign each medium-term key and every master-key change (HAG-77 DS-2), so one stolen master key can do nothing. They vouch, through that medium-term key, for the backend's short-lived D-007 key, which the server SDK renews automatically.
- *Unlisted (default):* Zaru vouches for nothing and the app is in no public list.
- *Listed (on request):* each new backend key is also recorded in Zaru's public log. Zaru records only; it never signs. Zaru could stop a listed app within about one backend-key lifetime (about 7 days) by refusing to record its next key; it cannot pose as the app.
- No "trust the first key you see" option exists (proposed D-045).

Design: [research/backend-key-vouching.md](../research/backend-key-vouching.md).

**Channel traffic (proposed D-041).** Each session starts with a fresh D-007 exchange; long sessions renew keys automatically, always with both families. Private user data goes to the vault, not the channel. A developer may add a secret handed over outside the network (a QR code at a desk, a code in a letter). Limit, stated in the SDK: channel traffic that is not vault data stays confidential while at least one of ML-KEM-1024 and Classic McEliece holds, unless the app uses that secret. Design: [research/strict-channel.md](../research/strict-channel.md) part B.

**Zero-knowledge authorization (M3, proposed D-043).** Beside sign-in, a user proves to the app's backend that they hold a role or attribute (for example "paying member") without revealing which user. In the MVP only the app's own backend issues attributes; E0.9 designs against it linking a proof to a user, with a minimum group size. Tasks E2.7, E5.8, E8.12.

**Fetching a Merkle path without revealing the leaf.** Clients fetch their authentication path by PIR over the path table, or download whole tree levels when the tree is small. They check the resulting root against the log.

## Consequences

- The circuit is E2.2 ★, revocation non-membership is E2.3 ★, the verifier is E2.5, the phone and web prover is E2.6, the attribute circuit is E2.7. Enrollment is E5.1 ★, the strict protocol E5.3 ★, the backend key chain E5.9. Compat sign-in (E5.2) and the OIDC provider (E5.4) are out of scope: compatibility mode is dropped (PLAN-3).
- Revoking a device without linking it to the account is open problem OP-1. A small early anonymity set is open problem OP-7. The global tree is already part of enrollment, above; publishing set-size metrics and warning developers below a threshold remain candidates.
- The formal model covers enrollment and strict sign-in (E10.1).
- [docs/threat-model.md](../threat-model.md) findings F-08 to F-11 are answered: the tie of `k_id` to the leaf is a requirement on E0.9 ([ADR-0040](0040-proof-must-tie-identity-key-to-leaf.md)); nullifier answers are recorded word for word in [ADR-0045](0045-nullifier-linking-owner-answer.md); root publication and enrollment bounds go to E0.9 ([ADR-0049](0049-root-publication-open-problem-for-e0-9.md), [ADR-0050](0050-one-account-per-device-goal-for-e0-9.md)).
