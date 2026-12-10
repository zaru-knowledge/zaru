# ADR-0007: Key exchange: hybrid ML-KEM-1024 + Classic McEliece

- **Status:** Accepted. This is binding decision D-007.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-007. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-007 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-007, word for word:

> Two unrelated math families (lattices, codes), so both must break. McEliece public keys are ~1 MB, which the owner accepts ("space is not an issue").

## Decision

D-007, word for word:

> **Key exchange: hybrid ML-KEM-1024 + Classic McEliece** (mceliece6960119 or 6688128, ISO-standardized June 2026), joined by a SHAKE256 combiner over both shared secrets and ciphertexts. No X25519 or X448.

## Consequences

Each line is traced to the docs; none adds a decision.

- Built as `zaru::kem` with known-answer tests (E1.2 ★). The libraries and versions are pinned in the E1.1 ADR, which lists both McEliece parameter sets. No doc says which set is used or who chooses ([docs/threat-model.md](../threat-model.md), finding F-17).
- Used for OHTTP's HPKE ([ADR-0014](0014-oblivious-http.md); E14.1), for the pairing channel ([ADR-0036](0036-pairing-a-second-device.md); E3.3) and for KEM-based sealing of channels (E1.6). Never for a user's own data ([ADR-0009](0009-symmetric-encryption.md)).
- A McEliece public key (~1 MB) does not fit in a QR code, so pairing puts a commitment in the QR code and sends the key through a rendezvous mailbox (`architecture.md`, Pairing a second device).
- Classic McEliece is not FIPS-approved. A FIPS mode would need a separate policy-list entry, is post-MVP, and is an explicit trade-off against this decision (`product.md`, Compliance and legal).
- *Note, 2026-12-10: on HAG-18 the owner chose "ML-KEM + HQC"; D-007 now reads ML-KEM-1024 + HQC-5, with Classic McEliece a registered, unbuilt id (wording pending owner approval). This record restates the earlier text.*
