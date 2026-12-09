# ADR-0044: What "lower assurance" means on the web is stated

- **Status:** Accepted. Records the owner's answer to owner-queue entry E0.6-7.
- **Date:** 2026-12-09
- **Source:** task E0.6; owner-queue entry E0.6-7 (finding F-07); answered on the hive ASK board, card HAG-25.

## Context

D-016 and `architecture.md` (Residual risks) label the web lower assurance because its code is served by a server, with signed bundles at M4 (E12.11). Until then the code arrives over TLS, which D-010 says never to trust. Web is an MVP platform. The docs did not say which guarantees are withdrawn.

## Decision

Decided by the owner on 2026-12-09. The answer, word for word:

> State it

That is option A of the entry. Its text, word for word:

> **A. State it.** On the web, until E12.11, D-002 holds only if the code server and TLS are honest; say so in the SDK label and docs.

## Consequences

- The statement goes into the SDK label and the docs: E8.10 (labels and the mode guide) and E9.5 (developer threat model).
- No schedule change. E12.11 stays at M4, and web stays an MVP platform (D-016).
- Until E12.11, web users of an MVP app get a weaker promise than users on iOS and Android. The owner accepted that with option A.
- `architecture.md` (Residual risks, Web clients) does not yet carry the statement. It is a protected path and is not edited on this branch; the edit is listed in the E0.6 fix report.
- Not answered: what is claimed for the web after signed bundles, and how the WebAuthn PRF sealing key meets D-011. The entry's recommendation asked E3.1 to record what WebAuthn PRF rests on; the answer chose option A and did not mention it. Both are raised in owner-queue entry E0.6-31.
- A lasting rule until E12.11: the proposed `decisions.md` entry is in the E0.6 fix report for the owner to approve.
