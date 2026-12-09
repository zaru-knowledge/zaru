# ADR-0011: Hardware keys are never the only protection

- **Status:** Accepted. This is binding decision D-011.
- **Date:** 2026-12-08
- **Source:** [docs/decisions.md](../decisions.md), D-011. Seeded by task E0.6.

`decisions.md` is binding and this record only restates it. If the two ever differ, `decisions.md` is right. Changing D-011 needs the owner (`CLAUDE.md`, Stop conditions 3).

## Context

The reason recorded for D-011, word for word:

> P-256 falls under D-004. Hardware AES keys don't.

## Decision

D-011, word for word:

> **Hardware keys (Secure Enclave, StrongBox P-256) are never the only protection.** Device secrets are sealed under hardware-bound *symmetric* keys (iOS Keychain with `biometryCurrentSet`; Android Keystore AES with user authentication via `CryptoObject`). Biometric gating must be cryptographic, never a `local_auth` yes/no.

## Consequences

Each line is traced to the docs; none adds a decision.

- The sealing key is hardware-bound AES-256 through Keychain, Keystore or WebAuthn PRF, and seals `k_id`, `k_data` and `s_d` at rest (`architecture.md`, Keys on the device).
- Built as native plugins behind one Dart interface (E3.1 ★). Biometric and PIN prompts are bound to hardware keys (E8.8 ★). CI uses fake sealing (E8.9).
- The device-thief defence is this sealing plus the app PIN, idle lock and timed hold (E3.4), and revocation through the recovery kit (`architecture.md`, Threat model).
- `CLAUDE.md` (Non-negotiables): biometric gating must be cryptographic, never a `local_auth` boolean.
