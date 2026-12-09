# Change note: owner answer E0.1-13 applied

Not a review. A note from the agent that applied the answer, on branch `e0.1-monorepo` after `2962ecb`.

**What changed**

- `CLAUDE.md`: the **Non-protected paths** bullet of the Merge policy now ends with the sentence "A protected path always gets the heavy review, whatever this line says." Nothing else in the file changed.
- `docs/owner-queue.md`: E0.1-13 moved from Open to Answered, with the owner's words and the chosen option quoted from hive card HAG-66.

**Why**

Red team 2 (report 5, B3) and owner-queue entry E0.1-13 found that the light-review bullet ("UI, docs, examples, tooling, infra modules") overlaps the widened protected list, so an agent reading only that bullet could treat a protected path as light review. The owner answered "Add one sentence now", with the sentence above.

**Still open**

E0.1-12 (protected by default, or keep adding to the list) was answered on 2026-12-09, before this change was made ("Flip: protected by default", hive card HAG-59); this note first called it unanswered, and note 7 corrects that. The flip is not applied on this branch; its own follow-up change may rewrite both bullets. This change edits `CLAUDE.md` and `docs/owner-queue.md`, both protected paths, so it needs the second review and the red-team check before merge. It has not been reviewed yet.
