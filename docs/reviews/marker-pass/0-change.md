# Marker pass: change record

- **Branch:** `marker-pass`, from `main` `21b1845` (approval batch 1 merged, PR #3). Pushed for a pull request; not merged.
- **Task:** hive work `zaru-marker-pass`. D-001 to D-047 now bind, so the markers that said a row was proposed or pending owner approval come out. Meaning is unchanged.
- **Files:** `CLAUDE.md`, `docs/architecture.md`, `docs/product.md`, `docs/threat-model.md`, `docs/owner-queue.md`, `docs/implementation-plan.md` (it carried the same markers) and ADR-0030 to ADR-0037.
- **ADR-0030 to ADR-0037 stay Proposed.** Under D-029 they are accepted after consultant review. A script confirms each Decision section still matches `architecture.md` word for word, except one linking line that was already there at `21b1845`: ADR-0032:39, "What each holds and learns:", which joins two `architecture.md` sections.

## How

1. **Explanatory sentences rewritten.** These said proposed rows did not bind yet:
   - `CLAUDE.md:14`: now says a row binds once it is in the table, and that a doc citing a row not in the table means stop and ask.
   - `architecture.md:5`, `product.md:5`, `threat-model.md:37`: now "Batch 1 of `decisions.md` was approved on hive card HAG-79 (2026-12-10) and is in its table, so every D-entry cited here binds."
   - `implementation-plan.md:7` and `:88`: same meaning.
   - Line 7 of each of ADR-0030 to ADR-0037: the sentence about *(proposed D-0xx)* is removed.
   - ADR-0030's limit-(4) bullet and ADR-0031's signature bullet: now say the rows were approved on HAG-79.
   - ADR-0034: "which the batch removes" now reads "now removed".
2. **Markers removed by script:** "proposed D-0xx" became "D-0xx", "Proposed D-0xx" (table cells) became "D-0xx", and ", pending owner approval" was dropped.
3. **"*Agent text, following proposed D-044:*" labels removed** in `CLAUDE.md`, `architecture.md`, ADR-0031 and the threat model, matching the approved D-008 in `decisions.md`, which carries no label.
4. **`owner-queue.md` keeps its history:** each answer's "Effect" line that named a proposed row now names the row with "(docs sync 1; approved on HAG-79)".
5. **Left as is, because they are not markers:** "Proposed" as an ADR status; stop condition 3's "any proposed change to `docs/decisions.md`"; historical owner-queue text (quoted questions and options, "ADR-0030 to ADR-0037 stay Proposed until…", library and safe-list proposals).

## Every changed line

Word-level differences, old against new; line counts are unchanged.

| Line | Change |
|---|---|
| `CLAUDE.md:14` | removed “”, now “A row of”; removed “also”, now “binds”; removed “holds”, now “once it is in the table. If the docs ever cite”; removed “proposed batch (docs sync 1). A proposed”; removed “binds”, now “that”; removed “nobody”, now “is”; removed “until”, now “not in”; removed “owner”, now “table,”; removed “approves”, now “it”; removed “it;”, now “does”; removed “until”, now “not”; removed “then the table binds. Where a doc follows a proposed row and the table says otherwise,”, now “bind:” |
| `CLAUDE.md:18` | removed “(proposed”, now “(D-012”; removed “D-012 removal, pending owner approval).”, now “removal).”; removed “proposed”; removed “D-034, pending owner approval),”, now “D-034),”; removed “proposed D-011, pending owner approval).”, now “D-011).” |
| `CLAUDE.md:19` | removed “(proposed D-008, pending owner approval;”, now “(D-008;”; removed “*Agent text, following proposed D-044:*”; removed “(proposed D-044, pending owner approval).”, now “(D-044).” |
| `CLAUDE.md:25` | removed “(proposed D-045”, now “(D-045”; removed “D-036, pending owner approval).”, now “D-036).” |
| `CLAUDE.md:26` | removed “(proposed D-034, pending owner approval).”, now “(D-034).” |
| `docs/architecture.md:5` | removed “Text”, now “Batch”; removed “that”, now “1”; removed “rests”, now “of `decisions.md` was approved”; removed “a”, now “hive”; removed “row”, now “card”; removed “of”, now “HAG-79”; removed “the”, now “(2026-12-10)”; removed “proposed”, now “and”; removed “batch”, now “is”; removed “`decisions.md`”, now “its”; removed “cites”, now “table,”; removed “it”, now “so”; removed “as”, now “every”; removed “*(proposed”, now “D-entry”; removed “D-0xx)*.”, now “cited”; removed “Until”, now “here”; removed “the owner approves that row, the table in `decisions.md` stays binding; where the two differ, agents stop and ask (stop condition 10).”, now “binds.” |
| `docs/architecture.md:15` | removed “(proposed D-034).”, now “(D-034).” |
| `docs/architecture.md:19` | removed “(proposed D-003”, now “(D-003”; removed “proposed” |
| `docs/architecture.md:21` | removed “(proposed D-033).”, now “(D-033).” |
| `docs/architecture.md:23` | removed “(proposed D-037).”, now “(D-037).” |
| `docs/architecture.md:32` | removed “(proposed D-040);”, now “(D-040);” |
| `docs/architecture.md:33` | removed “(proposed D-037).”, now “(D-037).” |
| `docs/architecture.md:34` | removed “(proposed D-033);”, now “(D-033);”; removed “(proposed D-046)”, now “(D-046)” |
| `docs/architecture.md:46` | removed “(proposed D-008). *Agent text, following proposed D-044:*”, now “(D-008).” |
| `docs/architecture.md:54` | removed “(proposed D-044;”, now “(D-044;” |
| `docs/architecture.md:56` | removed “(proposed D-036).”, now “(D-036).”; removed “(proposed D-045).”, now “(D-045).” |
| `docs/architecture.md:83` | removed “(proposed D-019).”, now “(D-019).” |
| `docs/architecture.md:84` | removed “(proposed D-046).”, now “(D-046).” |
| `docs/architecture.md:90` | removed “proposed” |
| `docs/architecture.md:91` | removed “(proposed D-042)”, now “(D-042)” |
| `docs/architecture.md:92` | removed “(proposed D-042;”, now “(D-042;” |
| `docs/architecture.md:96` | removed “(proposed D-015).”, now “(D-015).” |
| `docs/architecture.md:98` | removed “proposed” |
| `docs/architecture.md:102` | removed “(proposed D-003”, now “(D-003” |
| `docs/architecture.md:126` | removed “proposed” |
| `docs/architecture.md:135` | removed “(proposed D-040).**”, now “(D-040).**” |
| `docs/architecture.md:138` | removed “(proposed D-045).”, now “(D-045).” |
| `docs/architecture.md:142` | removed “(proposed D-041).**”, now “(D-041).**” |
| `docs/architecture.md:144` | removed “proposed” |
| `docs/architecture.md:163` | removed “proposed” |
| `docs/architecture.md:176` | removed “(proposed D-047).”, now “(D-047).”; removed “(proposed D-015).”, now “(D-015).” |
| `docs/architecture.md:194` | removed “(proposed D-042,”, now “(D-042,” |
| `docs/architecture.md:200` | removed “(proposed D-019).”, now “(D-019).” |
| `docs/architecture.md:205` | removed “(proposed D-008).”, now “(D-008).” |
| `docs/architecture.md:219` | removed “(proposed D-003”, now “(D-003” |
| `docs/architecture.md:229` | removed “(proposed D-042)”, now “(D-042)” |
| `docs/architecture.md:231` | removed “(proposed D-042)”, now “(D-042)” |
| `docs/architecture.md:242` | removed “(proposed D-003”, now “(D-003” |
| `docs/architecture.md:243` | removed “(proposed D-041).”, now “(D-041).” |
| `docs/architecture.md:244` | removed “(proposed D-037).”, now “(D-037).” |
| `docs/architecture.md:246` | removed “(proposed D-039).”, now “(D-039).” |
| `docs/product.md:5` | removed “Text”, now “Batch”; removed “that”, now “1”; removed “rests”, now “of `decisions.md` was approved”; removed “a”, now “hive”; removed “row”, now “card”; removed “of”, now “HAG-79”; removed “the”, now “(2026-12-10)”; removed “proposed”, now “and”; removed “batch”, now “is”; removed “`decisions.md`”, now “its”; removed “cites”, now “table,”; removed “it”, now “so”; removed “as”, now “every”; removed “*(proposed”, now “D-entry”; removed “D-0xx)*;”, now “cited”; removed “until”, now “here”; removed “the owner approves that row, the table in `decisions.md` stays binding.”, now “binds.” |
| `docs/product.md:15` | removed “proposed D-034, pending owner approval).”, now “D-034).”; removed “proposed”; removed “removal, pending owner approval).”, now “removal).” |
| `docs/product.md:21` | removed “(proposed D-034).”, now “(D-034).” |
| `docs/product.md:23` | removed “(proposed D-045):”, now “(D-045):” |
| `docs/product.md:27` | removed “Proposed” |
| `docs/product.md:28` | removed “Proposed” |
| `docs/product.md:29` | removed “Proposed” |
| `docs/product.md:30` | removed “proposed” |
| `docs/product.md:31` | removed “Proposed” |
| `docs/product.md:33` | removed “(proposed D-045).”, now “(D-045).”; removed “(proposed D-003”, now “(D-003” |
| `docs/product.md:43` | removed “(proposed D-043)”, now “(D-043)” |
| `docs/product.md:49` | removed “proposed” |
| `docs/product.md:96` | removed “proposed”; removed “(proposed D-047).”, now “(D-047).” |
| `docs/product.md:106` | removed “(proposed D-008),”, now “(D-008),”; removed “(proposed D-032).”, now “(D-032).” |
| `docs/product.md:126` | removed “(proposed D-003”, now “(D-003” |
| `docs/product.md:127` | removed “(proposed D-037)”, now “(D-037)” |
| `docs/threat-model.md:33` | removed “(proposed D-034).”, now “(D-034).” |
| `docs/threat-model.md:37` | removed “Rows”, now “Batch”; removed “marked *(proposed D-0xx)* bind only once the owner approves that row”, now “1”; removed “`decisions.md`;”, now “`decisions.md`”; removed “until”, now “was”; removed “then”, now “approved”; removed “the”, now “on”; removed “table”, now “hive”; removed “there”, now “card HAG-79 (2026-12-10) and is in its table, so every D-entry cited here” |
| `docs/threat-model.md:41` | removed “proposed” |
| `docs/threat-model.md:43` | removed “Proposed” |
| `docs/threat-model.md:44` | removed “Proposed” |
| `docs/threat-model.md:45` | removed “Proposed” |
| `docs/threat-model.md:46` | removed “Proposed” |
| `docs/threat-model.md:47` | removed “Proposed” |
| `docs/threat-model.md:48` | removed “Proposed” |
| `docs/threat-model.md:49` | removed “Proposed” |
| `docs/threat-model.md:50` | removed “proposed” |
| `docs/threat-model.md:78` | removed “[A:39]; proposed D-008”, now “[A:39]” |
| `docs/threat-model.md:79` | removed “(proposed D-008,”, now “(D-008,”; removed “Q2). *Agent text, following proposed D-044:*”, now “Q2);” |
| `docs/threat-model.md:102` | removed “(proposed D-042).”, now “(D-042).” |
| `docs/threat-model.md:125` | removed “proposed”; removed “(proposed D-046;”, now “(D-046;” |
| `docs/threat-model.md:132` | removed “proposed” |
| `docs/threat-model.md:161` | removed “proposed” |
| `docs/threat-model.md:401` | removed “proposed” |
| `docs/threat-model.md:506` | removed “(proposed D-037):”, now “(D-037):” |
| `docs/threat-model.md:520` | removed “(proposed D-003”, now “(D-003” |
| `docs/threat-model.md:521` | removed “(proposed D-041)”, now “(D-041)” |
| `docs/threat-model.md:522` | removed “(proposed D-037)”, now “(D-037)” |
| `docs/threat-model.md:524` | removed “(proposed D-039)”, now “(D-039)” |
| `docs/owner-queue.md:130` | removed “proposed”; removed “`decisions.md`”, now “`decisions.md`, approved on HAG-79,” |
| `docs/owner-queue.md:324` | removed “Proposed rows”; removed “”, now “(approved on HAG-79)” |
| `docs/owner-queue.md:388` | removed “Proposed:”; removed “1).”, now “1; approved on HAG-79).” |
| `docs/owner-queue.md:446` | removed “Proposed”; removed “1).”, now “1; approved on HAG-79).” |
| `docs/owner-queue.md:485` | removed “Proposed”; removed “1).”, now “1; approved on HAG-79).” |
| `docs/owner-queue.md:524` | removed “Proposed”; removed “1).”, now “1; approved on HAG-79).” |
| `docs/owner-queue.md:605` | removed “proposed”, now “D-036”; removed “D-036”, now “(approved on HAG-79)” |
| `docs/owner-queue.md:620` | removed “Proposed”; removed “1).”, now “1; approved on HAG-79).” |
| `docs/owner-queue.md:724` | removed “proposed”; removed “D-015;”, now “D-015 (approved on HAG-79);” |
| `docs/owner-queue.md:1204` | removed “text”, now “text, now”; removed “proposed”, now “`decisions.md` table (approval”; removed “of `decisions.md`, for the table edit under review.”, now “1).” |
| `docs/owner-queue.md:1748` | removed “Proposed”; removed “D-046;”, now “D-046 (approved on HAG-79);” |
| `docs/owner-queue.md:1950` | removed “Proposed”, now “D-040”; removed “D-040”, now “(approved on HAG-79)” |
| `docs/owner-queue.md:2029` | removed “Proposed”, now “D-041”; removed “D-041.”, now “(approved on HAG-79).” |
| `docs/owner-queue.md:2178` | removed “Proposed”, now “D-043”; removed “D-043;”, now “(approved on HAG-79);” |
| `docs/implementation-plan.md:7` | removed “”, now “was approved on HAG-79 and”; removed “proposed”, now “`decisions.md`”; removed “batch in `decisions.md`, not yet approved; until it is, the binding row wins and agents ask.”, now “table.” |
| `docs/implementation-plan.md:19` | removed “(proposed D-037)”, now “(D-037)” |
| `docs/implementation-plan.md:20` | removed “(proposed D-042)”, now “(D-042)” |
| `docs/implementation-plan.md:21` | removed “(proposed D-040)”, now “(D-040)” |
| `docs/implementation-plan.md:88` | removed “(proposed”, now “(D-entries”; removed “rows,”, now “approved on HAG-79,” |
| `docs/implementation-plan.md:98` | removed “proposed” |
| `docs/implementation-plan.md:129` | removed “(proposed D-042,”, now “(D-042,” |
| `docs/implementation-plan.md:131` | removed “(proposed D-046,”, now “(D-046,” |
| `docs/implementation-plan.md:132` | removed “(proposed D-046,”, now “(D-046,” |
| `docs/implementation-plan.md:140` | removed “proposed” |
| `docs/implementation-plan.md:141` | removed “(proposed D-037;”, now “(D-037;” |
| `docs/implementation-plan.md:142` | removed “proposed” |
| `docs/implementation-plan.md:156` | removed “(proposed D-040;”, now “(D-040;” |
| `docs/implementation-plan.md:167` | removed “(proposed D-037;”, now “(D-037;” |
| `docs/implementation-plan.md:168` | removed “(proposed D-042,”, now “(D-042,” |
| `docs/implementation-plan.md:283` | removed “(proposed D-047;”, now “(D-047;” |
| `docs/adr/0030-guarantees-limits-and-non-goals.md:7` | removed “Text marked *(proposed D-0xx)* rests on a row of the proposed batch in `decisions.md` and binds only once the owner approves that row.” |
| `docs/adr/0030-guarantees-limits-and-non-goals.md:9` | removed “proposed” |
| `docs/adr/0030-guarantees-limits-and-non-goals.md:23` | removed “(proposed D-034).”, now “(D-034).” |
| `docs/adr/0030-guarantees-limits-and-non-goals.md:27` | removed “(proposed D-003”, now “(D-003”; removed “proposed” |
| `docs/adr/0030-guarantees-limits-and-non-goals.md:29` | removed “(proposed D-033).”, now “(D-033).” |
| `docs/adr/0030-guarantees-limits-and-non-goals.md:31` | removed “(proposed D-037).”, now “(D-037).” |
| `docs/adr/0030-guarantees-limits-and-non-goals.md:38` | removed “proposed”; removed “D-046.”, now “D-046,”; removed “Until the owner approves them, D-003 as the table states it binds, and a task that depends”, now “approved”; removed “the difference stops and asks.”, now “HAG-79.” |
| `docs/adr/0031-crypto-baseline-and-agility.md:7` | removed “Text marked *(proposed D-0xx)* rests on a row of the proposed batch in `decisions.md` and binds only once the owner approves that row.” |
| `docs/adr/0031-crypto-baseline-and-agility.md:9` | removed “proposed”; removed “(proposed D-044).”, now “(D-044).” |
| `docs/adr/0031-crypto-baseline-and-agility.md:22` | removed “(proposed D-008). *Agent text, following proposed D-044:*”, now “(D-008).” |
| `docs/adr/0031-crypto-baseline-and-agility.md:30` | removed “(proposed D-044;”, now “(D-044;” |
| `docs/adr/0031-crypto-baseline-and-agility.md:32` | removed “(proposed D-036).”, now “(D-036).”; removed “(proposed D-045).”, now “(D-045).” |
| `docs/adr/0031-crypto-baseline-and-agility.md:46` | removed “proposed”, now “D-008,”; removed “D-008.”, now “approved”; removed “Until”, now “on”; removed “the owner approves it, D-008 as the table states it (ML-DSA-87 where size forces it) binds, and a task that would build ML-DSA-87 stops and asks.”, now “HAG-79.” |
| `docs/adr/0032-components-and-what-each-learns.md:7` | removed “Text marked *(proposed D-0xx)* rests on a row of the proposed batch in `decisions.md` and binds only once the owner approves that row.” |
| `docs/adr/0032-components-and-what-each-learns.md:9` | removed “proposed”; removed “proposed”; removed “proposed” |
| `docs/adr/0032-components-and-what-each-learns.md:35` | removed “(proposed D-019).”, now “(D-019).” |
| `docs/adr/0032-components-and-what-each-learns.md:36` | removed “(proposed D-046).”, now “(D-046).” |
| `docs/adr/0032-components-and-what-each-learns.md:51` | removed “(proposed D-003”, now “(D-003” |
| `docs/adr/0032-components-and-what-each-learns.md:59` | removed “proposed” |
| `docs/adr/0033-device-key-hierarchy.md:7` | removed “Text marked *(proposed D-0xx)* rests on a row of the proposed batch in `decisions.md` and binds only once the owner approves that row.” |
| `docs/adr/0033-device-key-hierarchy.md:9` | removed “proposed”; removed “proposed” |
| `docs/adr/0033-device-key-hierarchy.md:19` | removed “proposed” |
| `docs/adr/0033-device-key-hierarchy.md:20` | removed “(proposed D-042)”, now “(D-042)” |
| `docs/adr/0033-device-key-hierarchy.md:21` | removed “(proposed D-042;”, now “(D-042;” |
| `docs/adr/0033-device-key-hierarchy.md:25` | removed “(proposed D-015).”, now “(D-015).” |
| `docs/adr/0033-device-key-hierarchy.md:27` | removed “proposed” |
| `docs/adr/0033-device-key-hierarchy.md:31` | removed “(proposed D-003”, now “(D-003” |
| `docs/adr/0034-sign-in-design.md:7` | removed “Text marked *(proposed D-0xx)* rests on a row of the proposed batch in `decisions.md` and binds only once the owner approves that row.” |
| `docs/adr/0034-sign-in-design.md:9` | removed “proposed”; removed “proposed”; removed “proposed”; removed “proposed” |
| `docs/adr/0034-sign-in-design.md:13` | removed “proposed”; removed “which”, now “now”; removed “the batch removes).”, now “removed).” |
| `docs/adr/0034-sign-in-design.md:33` | removed “proposed” |
| `docs/adr/0034-sign-in-design.md:42` | removed “(proposed D-040).**”, now “(D-040).**” |
| `docs/adr/0034-sign-in-design.md:45` | removed “(proposed D-045).”, now “(D-045).” |
| `docs/adr/0034-sign-in-design.md:49` | removed “(proposed D-041).**”, now “(D-041).**” |
| `docs/adr/0034-sign-in-design.md:51` | removed “proposed” |
| `docs/adr/0035-vault-design.md:7` | removed “Text marked *(proposed D-0xx)* rests on a row of the proposed batch in `decisions.md` and binds only once the owner approves that row.” |
| `docs/adr/0035-vault-design.md:9` | removed “proposed”; removed “proposed”; removed “proposed” |
| `docs/adr/0035-vault-design.md:30` | removed “proposed” |
| `docs/adr/0035-vault-design.md:43` | removed “(proposed D-047).”, now “(D-047).”; removed “(proposed D-015).”, now “(D-015).” |
| `docs/adr/0036-pairing-a-second-device.md:7` | removed “Text marked *(proposed D-0xx)* rests on a row of the proposed batch in `decisions.md` and binds only once the owner approves that row.” |
| `docs/adr/0037-recovery-flow.md:7` | removed “Text marked *(proposed D-0xx)* rests on a row of the proposed batch in `decisions.md` and binds only once the owner approves that row.” |
| `docs/adr/0037-recovery-flow.md:9` | removed “proposed” |
| `docs/adr/0037-recovery-flow.md:19` | removed “(proposed D-042,”, now “(D-042,” |
| `docs/adr/0037-recovery-flow.md:28` | removed “(proposed D-015).”, now “(D-015).” |
