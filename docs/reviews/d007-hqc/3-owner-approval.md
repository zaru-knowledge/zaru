# Owner approval of the D-007 wording (HAG-18)

On 2026-12-10T07:31:21Z the owner answered "Approve the updated wording for your key-exchange decision (D-007)?" with "Approve the wording". The question quoted a plain summary of the row, including the two red-team additions (the id pins the final FIPS 207; the combiner requirements). That summary is now quoted in D-007.

| Change | Where |
|---|---|
| D-007's *agent text* marker replaced by the approval and the quoted summary | `docs/decisions.md:15` |
| D-041: "(HQC-5 wording approved with D-007 on HAG-18, not on HAG-79)" | `docs/decisions.md:49` |
| "wording pending owner approval" → "wording approved on HAG-18" in every restating line (15 lines) | `CLAUDE.md`, `docs/architecture.md`, `docs/threat-model.md`, `docs/implementation-plan.md`, `docs/owner-queue.md`, ADR-0007, 0026, 0031, 0034, 0036 |
| Approval line under H4-2 | `docs/owner-queue.md:211` |

Not covered by the approved wording, and left as marked:
- Plan E1.2's "the ML-KEM half and the combiner proceed now" stays marked as the agent's reading: the approved wording gates only the HQC part.
- D-007's row also names "the hybrid id" among the combiner inputs; the summary says "its own label" and "the spec picks the exact method". The row's detail is read as part of that method.
- Red-team RT-2 (whether test builds may use ML-KEM alone) is a separate open owner question; nothing added.
