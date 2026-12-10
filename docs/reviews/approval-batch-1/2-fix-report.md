# Approval batch 1: fix report 1

- **Branch:** `approval-batch-1` (PR #3). I merged the second review (`1ffc25c`, `1-review.md`) and red team 1 (`bceec4f`, `1-redteam.md`), then made one fix commit. Pushed, not merged.
- **Both reviews:** PASS on `3ee5839`. That was before `ed4082a`, which entered D-003 after the owner answered the HAG-79 follow-up ("Yes: server blind, phone app shows the data"). Several findings were already fixed by `ed4082a`; the table says which.

| Finding | Status | Fix | Line |
|---|---|---|---|
| Red team 1, review S1: the D-003 hold text was stale ("Until the owner answers", "Pending the HAG-79 follow-up") | Fixed by `ed4082a` | The section now records the answer; D-003 is in the table | `decisions.md:67`, `:11` |
| Red team 2: D-046 and D-033 cite D-003 (4), which did not bind yet | Fixed by `ed4082a` | D-003 with limit (4) binds, so the citations hold | `decisions.md:54`, `:41` |
| Red team 3, review S2: binding D-003 (1) described the removed compatibility mode | Fixed by `ed4082a` | Limit (1) reads "*Removed with compatibility mode.*" | `decisions.md:11` |
| Red team (for the follow-up): the "real-name point" and limit (2) | Fixed by `ed4082a` | D-003 adds, as the chosen option promised: the server knows each user "only by a random per-app ID, never a real name unless the user gives one". Limit (2) stays as approved. threat-model.md:187 and :193 (D-003(2)) still hold under that reading; they are left for the marker pass | `decisions.md:11` |
| Red team 4: the threat model cited the old D-016 for "web is labelled lower assurance" | Fixed here | T-8 and the M4 row now cite D-032 and its statement. F-07 (a finding record) keeps its history, with a note on what D-016 now says | `threat-model.md:231`, `:484`, `:549` |
| Nit, both reviews: D-034 had a lower-case "the" | Fixed here | Capitalised | `decisions.md:42` |
| Review nit 2: D-034 Why said "from D-012 as it stands" | Fixed here | "as it stood at `3928d38`" | `decisions.md:42` |
| Red team nit 2: D-009 Why said "Replaces the D-009 row." | Fixed here | Dropped; the owner quote stays | `decisions.md:17` |
| Red team nit 3: the web test requirement rested on `CLAUDE.md` alone | Fixed here | `CLAUDE.md` now says web is released only at M4 (D-016) and that earlier web builds are for development and testing (D-032). That uses D-032's approved words, not the phrase dropped from D-016 | `CLAUDE.md:3`, `:33` |

## Still open (next pass, as `0-change.md` says)

- "(proposed D-0xx)" markers in `CLAUDE.md`, `architecture.md`, `product.md`, the threat model and ADR-0030 to ADR-0037.
