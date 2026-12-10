# Docs sync 2: fix report 1

- **Branch:** `docs-sync-2`. Merged the second review (`fb88788`, `1-review.md`) and red team 1 (`4cc4886`, `1-redteam.md`), then one fix commit. Not pushed, not merged.
- **Both reviews:** PASS, should-fix and nits only. Every finding is fixed below. No owner question was needed.
- **God's decisions applied:** every `CLAUDE.md` rule resting on a proposed row says "(proposed D-0xx, pending owner approval)"; the ML-DSA-87 registered-id clause is marked agent text; `product.md` Zaru Identity follows `architecture.md`; ADR-0030 and ADR-0032 now match `architecture.md` word for word.

| Finding | Fix | Line |
|---|---|---|
| Red team S-1, review S2: proposed rows read as binding in `CLAUDE.md` | Each rule now carries "(proposed D-0xx, pending owner approval)": TLS-only and compat dropped (D-012 removal, D-034), no hardware P-256 (D-011), SLH-DSA only (D-008), swappable algorithms (D-044), security floor (D-045, D-036), strict only (D-034). `product.md` gets the same marker | `CLAUDE.md:18`, `:19`, `:25`, `:26`; `product.md:15` |
| Red team S-2, review S3: registered ML-DSA-87 id credited to HAG-67 Q2 | Marked "*Agent text, following proposed D-044*", as proposed D-008 does; also in `architecture.md` and ADR-0031's copy, which the red team noted | `CLAUDE.md:19`; `threat-model.md:79`; `architecture.md:46`; `adr/0031…:22` |
| Red team S-3: `product.md` said Zaru never sees a proof or nullifier | Now uses `architecture.md:214`: Zaru learns that a leaf was enrolled or revoked, never which member signed in or to which app | `product.md:39` |
| Red team S-4, review S1: threat model still waited for `CLAUDE.md` | Says `CLAUDE.md` now places it after `architecture.md` (D-029); keeps that it records `c53b4a0` plus sections 1a and 9 | `threat-model.md:661` |
| Red team S-5, review N3: ADR-0030 and ADR-0032 not word for word | ADR-0030 line aligned to `architecture.md:11`; ADR-0032's extra KMS bullet removed (the copied diagram shows the KMS). The one framing line "What each holds and learns:" is now named in the change record. A script confirms all eight Decision sections match | `adr/0030…:19`; `0-change.md:73` |
| Review N1, red team N-2: card range | "HAG-51 to HAG-77" | `product.md:5`, `threat-model.md:5`, `0-change.md:5` |
| Review N2: wrong event for `edb7400` | It was the SHA-1 id before the SHA-256 conversion; links `reviews/sha256-conversion.md` (line 54 maps it to `c53b4a0`) | `threat-model.md:5`, `owner-queue.md:17` |
| Review N4, red team N-1: example overstated | "Both meet the same security floor (proposed D-045)", and names how they differ | `product.md:33` |
| Red team N-3: "account names" too broad | "local machine account names"; the byline and public handles stay (the owner chose to go public with them) | `CLAUDE.md:27` |
| Red team N-4: what moves ADR-0030 to 0037 to Accepted | Stated in the change record | `0-change.md:79` |

## Checks

- ADR-0030 to ADR-0037: each Decision section compared by script with its `architecture.md` section (links normalised, ADR-0032's framing line removed): all eight match.
- `tools/spdx_headers.py` passes. No absolute local paths added.

## Noted, not changed

- Review "out of scope": the `main` ruleset requires a pull request with 0 approvals, so review counts are enforced by process; and approved D-029 to D-032 still sit outside the `decisions.md` table. Both predate this branch.
