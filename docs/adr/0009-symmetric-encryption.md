# ADR-0009: Symmetric encryption: AES-256-GCM-SIV

- **Status:** Accepted. This is binding decision D-009.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-009. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-009 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-009, word for word:

> Symmetric crypto doesn't depend on number theory, and Grover's algorithm leaves 128-bit margin at 256-bit keys.

## Decision

D-009, word for word:

> **Symmetric: AES-256-GCM-SIV.** KDFs are built on SHAKE256. A user's own data is encrypted with symmetric keys only, never through a KEM.

## Consequences

Each line is traced to the docs; none adds a decision.

- Records are encrypted with per-record keys derived from `k_data` through a SHAKE256 KDF (`architecture.md`, Keys on the device; Vault, Write).
- Built as `zaru::aead` and `zaru::kdf` (E1.4). The envelope API keeps the two paths apart: symmetric sealing for records, KEM-based sealing for channels (E1.6).
- Reads need no authorization, because ciphertext without keys is useless (`architecture.md`, Vault, Read).
- The account keys `k_id` and `k_data` do travel over the hybrid KEM channel when a second device is paired (`architecture.md`, Pairing a second device, step 3). [docs/threat-model.md](../threat-model.md) records this as finding F-16.
