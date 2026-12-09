# ADR-0029: Format of the ADR log

- **Status:** Proposed. An agent's choice of implementation mechanics under D-028. It becomes Accepted when the pull request that adds it merges (owner answer to E0.6-18, [ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)).
- **Date:** 2026-12-08
- **Source:** task E0.6.

## Context

`CLAUDE.md` says `docs/adr/` holds recorded owner answers and structural implementation choices, and that each record is short, takes the next number, and has a context, a decision and consequences. The plan's deliverable for E0.6 is `docs/adr/0001…`, seeded from `decisions.md` and `architecture.md`. Neither doc fixes the file layout or how to seed.

`CLAUDE.md` asks that a structural choice of mechanics be recorded as an ADR. This is that record. It changes no behaviour, API, format, security property or dependency, and it can be undone inside the repo.

## Decision

Decided by the E0.6 agent:

1. **Files.** One file per record, named `NNNN-short-slug.md`, numbered from `0001` with four digits and no gaps. `README.md` is the index. `template.md` is the template.
2. **Sections.** Each record has a title line, then Status, Date and Source, then Context, Decision and Consequences.
3. **Status.** Three values: *Proposed*, *Accepted* and *Superseded by NNNN*. Who moves a record between them is the owner's rule in [ADR-0039](0039-adr-acceptance-and-threat-model-rank.md), not a choice made here. The value *Superseded by NNNN* comes from the text of entry E0.6-18, which the owner's card did not show; it is used here as a format.
4. **Seeding.** Records 0001 to 0028 restate decisions D-001 to D-028, one each, with the decision and its reason copied word for word, so that record `00NN` is decision `D-0NN`. That numbering match holds for the seed only; it is not a rule for later records. Records 0030 to 0038 record these sections of `architecture.md`: Guarantees, Cryptographic baseline, Components, Keys on the device, Sign-in, Vault, Pairing a second device, Recovery (MVP), Transparency and split-view defense, and What each component learns. Three sections have no record: Threat model, Open protocol problems and Residual risks. [docs/threat-model.md](../threat-model.md) restates the first and the third; the E0.9 ADRs resolve the second.
5. **Authority.** A record never outranks the doc it restates. `CLAUDE.md` (Read first) puts `decisions.md` first and `docs/adr/` last.

## Consequences

- Later ADRs take the next free number, starting at 0039.
- The seeded records duplicate text from `decisions.md`. If `decisions.md` changes, the matching record must change in the same PR, or it goes stale. `decisions.md` wins in the meantime.
- Records 0030 to 0038 describe a design that still has open problems (OP-1 to OP-7). The ADRs that resolve them under E0.9 will refine those records.
- Who moves a record from Proposed to Accepted, and how a replaced record is marked, was asked in owner-queue entry E0.6-18. The owner answered on 2026-12-09 ([ADR-0039](0039-adr-acceptance-and-threat-model-rank.md)). Item 3 follows that answer and adds nothing to it.
