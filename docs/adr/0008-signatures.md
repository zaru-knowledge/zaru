# ADR-0008: Signatures: SLH-DSA-SHAKE-256s, ML-DSA-87 where size forces it

- **Status:** Accepted. This is binding decision D-008.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-008. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-008 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-008, word for word:

> SLH-DSA is the most conservative signature available.

## Decision

D-008, word for word:

> **Signatures: SLH-DSA-SHAKE-256s** (hash-only security) for log heads, the algorithm policy list, releases and anything long-lived. **ML-DSA-87** only where size forces it, such as tokens.

## Consequences

Each line is traced to the docs; none adds a decision.

- Built as `zaru::sig` with known-answer tests (E1.3 ★).
- SLH-DSA signs log heads (E4.1), the policy list (E1.5) and releases (E10.5). Signatures are ~30 KB (`architecture.md`, Sizes).
- ML-DSA-87 signs the detached signature on compatibility-mode tokens ([ADR-0012](0012-two-integration-modes.md); E5.4).
- Whether a cloud KMS can hold these keys is confirmed per provider by an ADR ([ADR-0020](0020-signing-keys-in-cloud-kms.md); E15.2; E5.5).
