# E0.6 threat model: Fix report 3

_Written by agent `worker-zaru-e06-fix3` for the orchestrator, on branch `e0.6-threat-model`, on top of `1c166fb`. It answers the [red team](5-red-team-FAIL.md) (B1, B2, S1 to S9, N1 to N5) and the [third review](6-third-review-PASS.md) (S1 to S5, N1 to N7), and records the owner answers given on the hive ASK board after fix 2, up to 2026-12-09T15:16:26Z. Owner words were read by script from the cards and checked character for character against the queue entries and the ADRs. The pending edits to protected docs stay in the [second fix report](4-fix-report-2.md), updated._

## Commits

- `1e43574`: new ADRs 0069 to 0077.
- `bbabe75`: edits to existing ADRs and the log README.
- `69b7a26`: threat model and owner queue.
- The commit that adds this file: review copies, this report and the pending-edit list.

## Red team

| Finding | Fix | Where |
|---|---|---|
| B1 Precedence lets overruled text win | An owner answer recorded in an Accepted ADR and an older binding doc: neither simply wins; a task touching the point stops and asks the owner (stop condition 10). Restating ADRs 0030 to 0037 gain "Changed by ADR-00xx" lines (0038: none so far) and updated finding lines (0031:37, 0033:30, 0036:27, 0034:38, 0035:36, 0037:27-28, 0038:29, 0032:48). Whether such a record may become Accepted before `architecture.md` is edited: owner-queue E0.6-38 | threat-model §1, §9, §10; adr/README Authority and seeded-records note; ADR-0030 to 0038; fix report 2, "ADR log" |
| B2 Host app marked as answered | B-7, C-13 and TB-2 reopened, pointing to E0.6-34; no claim either way. ADR-0047 says the sandbox is no defence against the host app | threat-model §4, §5.3, §5.6, F-04 row; ADR-0047, ADR-0073 |
| S1 ADR-0046 "pin no library" | Only TLS remains an exception; the ES256 signer is gone by PLAN-1; a lint must allow TLS | ADR-0046 |
| S2 ADR-0057 reading of D-009 unbounded | Limited to pairing with the 256-bit QR secret; no other flow may cite it (with third review S1) | ADR-0057 |
| S3 Body not updated | §2 list, TB-8, TB-10, AS-21 (QR secret), G5, N-5, N-8, §5.7, S-13, non-goals (ADR-0056) updated | threat-model |
| S4 Strict-mode channel threats | Asset AS-22 (backend channel key) with what its theft yields. Owner part: E0.6-35, answered "research first"; E0.9 item 19 | threat-model §3, §9; ADR-0048, ADR-0074 |
| S5 Channel traffic on the key exchange alone | Owner part: E0.6-36, answered "research first"; N-3, TB-8, E0.9 item 20 | threat-model; ADR-0075 |
| S6 Uniqueness token vs ADR-0042 | Constraint added to the goal, as agent text | ADR-0050; threat-model §9 item 7 |
| S7 Ban evasion | C-8 and L3 say the ban can be evaded until the ADR-0050 goal is met | threat-model §5.6, §6.9 |
| S8 Rollback non-goal hides secrecy effects | Stated; the non-goal is not cited for them until the owner answers owner-queue E0.6-37 | ADR-0056; threat-model S-13, §8, F-15 row |
| S9 Release log before M4 | New §7 row and sentence; ADR-0043 and ADR-0070 note it | threat-model §7 |
| N1 ADR-0045 "verifier supplies nothing" | Not read literally; `N` must not link beyond `P` | ADR-0045 |
| N2 ADR-0050 "not adopted" | "Not chosen in this answer", not a permanent no | ADR-0050 |
| N3 Owner-answer records Accepted at once | README: every review checks such records word for word against the card | adr/README |
| N4 E0.6-30 options differ from the card | Card options and recommendation quoted; entry options marked withdrawn entry text | owner-queue E0.6-30 |
| N5 "(ADR-0039, cautious reading)" | Status lines cite ADR-0054 | ADR-0030 to 0038 |

## Third review

| Finding | Fix | Where |
|---|---|---|
| S1 ADR-0057 :49 | The chosen reading applies now; only the `decisions.md` text waits | ADR-0057 |
| S2 E0.6-30 vs card | As red team N4 | owner-queue |
| S3 Proposed decisions text says more | D-029, D-030, D-009, D-037 corrected or marked agent text | fix report 2 |
| S4 product.md vs D-030 | One wording: the card's "Zaru attributes nothing to a tenant" | fix report 2 |
| S5 `docs/reviews/README.md` outside scope | Not dropped (no deletions in this pass); the row is updated for this pass. For the orchestrator to accept or drop | docs/reviews/README.md |
| N1 Inline reading in ADR-0042; queue :821 | ADR-0042 reading moved under its heading; E0.6-24 note labelled entry text | ADR-0042, owner-queue |
| N2 | As red team N1 | ADR-0045 |
| N3 Quote marks in E0.6-30 title | Title reworded | owner-queue |
| N4 ES256 library uncovered | Moot: no ES256 signer (ADR-0076) | ADR-0046 |
| N5 CLAUDE.md "After the answer" goes beyond the card | Marked agent text needing the owner | fix report 2 |
| N6 Is a record about ★ work a ★ record? | Owner-queue E0.6-39 | owner-queue |
| N7 | No change needed | — |

## Owner answers recorded

| Card | Entry | ADR |
|---|---|---|
| HAG-60 | E0.6-30 (2): "A design reference, not a rule" (chosen) | 0069 |
| HAG-61 | E0.6-33: "E10.5 owns the check and how each SDK build runs it" (chosen) | 0070 |
| HAG-49, second question | E0.6-26 (a), free text: delete levels | 0071 |
| HAG-62 | E0.6-26 (b), free text: strongest security, developer decides | 0072 |
| HAG-63 | E0.6-34, research first | 0073 |
| HAG-64 | E0.6-35, research first | 0074 |
| HAG-65 | E0.6-36, research first | 0075 |
| HAG-68 | PLAN-1, free text: no elliptic-curve signatures | 0076 |
| HAG-69, both questions | PLAN-2, free text, two answers | 0077 |

New open entries: E0.6-37 (S8), E0.6-38 (B1, status of changed restating records), E0.6-39 (third review N6). E0.6-26 stays open for (c) and (d). Next ADR number: 0078.

## Choices made alone (implementation mechanics)

- PLAN-1 and PLAN-2 are numbered for the plan review rather than as E0.6 entries, because they did not come from the threat model.
- Free-text answers that ask for research (E0.6-34 to E0.6-36) are recorded under "Answered" with an ADR each, as the dispatch asked; each ADR says the question stays open until the research returns.
