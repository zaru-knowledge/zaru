# ADR-0031: Cryptographic baseline and crypto agility

- **Status:** Proposed. Records `architecture.md` as written by the owner on 2026-12-08. It becomes Accepted when the pull request that adds it has merged and the consultants have reviewed it ([ADR-0054](0054-status-of-restating-adrs.md)). `architecture.md` binds meanwhile.
- **Date:** 2026-12-08
- **Source:** [docs/architecture.md](../architecture.md), Cryptographic baseline. Seeded by task E0.6.

`architecture.md` outranks this record. If the two differ, `architecture.md` is right, except where a later owner answer, recorded in an Accepted ADR, changes the section. There neither text simply wins: until `architecture.md` is edited, a task touching that point stops and asks the owner (`CLAUDE.md`, stop condition 10).

- **Changed by [ADR-0046](0046-rsa-and-elliptic-curves-banned-outright.md):** RSA and elliptic curves are banned outright, not only "as a sole protection".
- **Changed by [ADR-0076](0076-no-elliptic-curve-signatures-anywhere.md):** the ES256 signature on compatibility-mode tokens is no longer one of the classical pieces that remain; TLS is.

## Context

D-005 to D-009 choose the hash, proof system, key exchange, signatures and symmetric cipher ([ADR-0005](0005-hashing.md) to [ADR-0009](0009-symmetric-encryption.md)). The architecture adds the remaining functions, the banned list, and a way to change suites later.

## Decision

Beyond D-005 to D-009, the baseline is:

| Function | Primitive | Standard | Number-theory free? |
|---|---|---|---|
| Passphrase hardening (recovery kit only) | Argon2id | RFC 9106 | Yes |
| Private reads | LWE-based PIR (YPIR / SimplePIR family) | Research, production-tested | Yes |
| OHTTP encapsulation | HPKE with the hybrid KEM of D-007 | RFC 9458 + custom KEM | Yes |

`architecture.md` also marks every row that restates D-005 to D-009 "Yes" in the same column.

**Banned:** RSA, finite-field and elliptic-curve DH/DSA as a sole protection, pairings, Groth16, KZG, BBS+, and any trusted-setup ceremony. Two classical pieces remain, and neither is load-bearing: TLS (hygiene only, D-010) and the ES256 signature on compatibility-mode tokens (labelled classical, D-012).

**Crypto agility:** every ciphertext, proof and token carries a suite ID. Clients reject any suite missing from the SLH-DSA-signed policy list published in the transparency log.

**Sizes, accepted per D-026:** McEliece public keys are ~1 MB and ciphertexts ~200 bytes; SLH-DSA-256s signatures are ~30 KB; STARK proofs are expected at 0.2–1 MB.

## Consequences

- Suite IDs, the signed policy list and downgrade rejection are E1.5. The envelope format carries the suite ID (E1.5, E1.6).
- The libraries, versions and constant-time evidence are pinned in the E1.1 ADR. Primitives are wrapped, never hand-rolled (`CLAUDE.md`, Non-negotiables).
- The PIR scheme is chosen by the E11.1 spike ADR.
- Suites can be rotated through the signed policy list if lattice or code cryptanalysis advances (`architecture.md`, Residual risks).
- The wording "as a sole protection" in the banned list reads differently from D-004, D-007 and `CLAUDE.md` ([docs/threat-model.md](../threat-model.md), finding F-01). The owner answered: banned outright ([ADR-0046](0046-rsa-and-elliptic-curves-banned-outright.md)); the ES256 exception later ended ([ADR-0076](0076-no-elliptic-curve-signatures-anywhere.md)).
