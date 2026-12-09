# Second review: recording the owner's approval of ADR-0079 (E1.1)

- **Branch reviewed:** `e1.1-record-approvals`, tip `ad3ba12`. Diff `4f69a31..ad3ba12`, without the merge of `main` (`86fe5d8`); the only content commit is `ad3ba12`.
- **Date:** 2026-12-09. **Reviewer:** an independent second-review temp (correctness and faithfulness). Review only; nothing was fixed.
- **Basis:** card HAG-74 as stored in the hive `tasks.json` (question, options, `chosen` = [0], answer, `answeredAt`); [4-version-audit.md](4-version-audit.md) "Changes recommended to ADR-0079"; [3-check.md](3-check.md) nits N1 to N3; [ADR-0039](../../adr/0039-adr-acceptance-and-threat-model-rank.md); the map [5-record-report.md](5-record-report.md).

## Verdict

**PASS, on condition that S1 is fixed before merge.** The owner's words are copied exactly. Every audit change is applied, and applied correctly. The status line is allowed by ADR-0039. Every version and advisory claim I re-checked first-hand matches. One sentence is out of date: the status line still calls E0.6-39 open, although the owner answered it before this commit was made (S1). Two agent readings add rules that go a little past what the owner said; they are labelled as readings, but they should be confirmed (S2, S3).

## What was checked and found

### Owner words quoted exactly

I compared the text by script against the stored card, character for character, including line breaks:
- The card question (bold first line plus the ten items) appears once in ADR-0079 "Owner answer" and once in `owner-queue.md` E1.1-1, both exact.
- The answer ("Approve all 10", a blank line, then the "Note: …" sentence) appears exactly once in the ADR and exactly ten times in the owner queue, once per entry.
- The chosen option is "Approve all 10", which is option 0 and the card's recommended option. The time 2026-12-09T21:11:47.529Z matches `answeredAt`. The other two option labels and details in E1.1-1 match the card.
- The item mapping is correct: 1A, 2A, 3A, 4B, 5A, 6A, 7A, 8A, 9A (N = 14), 10A. In each entry, the item text quoted on its "This entry was item N" line matches the card. For 4 and 10, the extra clauses ("final pick with the consultant", "x86_64 only in debug builds") come from the entry's own recommendation, and the record labels them that way.
- Agent readings are kept out of the owner's words, in a separate section ("How it is applied (agent reading, not owner words)").

### Audit changes applied

| Audit recommendation | Applied? | Where (ADR-0079 at `ad3ba12`) |
|---|---|---|
| 1. libcrux 0.0.13 pinned only from 2026-12-23, after a re-check | Yes | Selection table, ML-KEM heading, Consequences. The record also says that 0.0.12 is not a fallback an agent may choose, which matches audit §1.2 |
| 1. `getrandom =0.4.3`, 0.4.4 from 2026-12-21 | Yes | Table, Randomness, transitive table |
| 1. Lock targets `ctutils 0.4.8`, `hybrid-array 0.4.15`, `rand 0.10.4`; `block-buffer 0.12.2` kept as the exception | Yes | "Transitive lock targets"; transitive table; duplicate list |
| 2. Add GHSA-5pq6-3fh2-3h7f | Yes | Advisories table, with the note that RustSec and OSV did not list it |
| 2. RUSTSEC-2026-0074 fixed from 0.0.8 | Yes | Advisories table |
| 3. Refuse `--cfg libcrux_disable_zeroization` | Yes | Build-time code; Pinned `RUSTFLAGS` |
| 3. Count `version_check` (53 crates, 6 build-time) | Yes | Graph paragraph (52 + 1 = 53; 51 on armv7 and wasm32; 47 in the app, 45 on armv7 and wasm32); new "1 build dependency" bullet (N1) |
| 4. E1.1-5: track #957, no new report | Yes | Wrapper wiping bullet; "How it is applied" |
| 5. E1.1-9 covers the whole lock file; E0.2 scans GitHub advisories | Yes | Release-age rule; Rules for every pinned crate; Consequences |
| Reliability points (audit §3) | Yes | New "Reliability" section: `cfg-if` archived, `fips205` single owner, `classic-mceliece-rust` idle |
| Check 3 N2 and N3 | Yes | "Unicode table library"; italic correction added to `2-fix-report.md`, with the original sentence kept |

The counts are consistent: 46 + `getrandom` = 47 compiled into the app, the same as the earlier ADR's "46 … plus `getrandom`".

### Status line and ADR-0039

"Accepted (owner 2026-12-09); KEM pins wait on H4-2" is allowed. ADR-0039 quotes the owner's rule: "an ADR recording your answer is accepted when written; … a ★ ADR also needs consultant review". ADR-0079 records an owner answer. E1.1 has no ★ in `docs/implementation-plan.md` (line 91; E1.2 and E1.3 have one). The added clause "KEM pins wait on H4-2" narrows what the record allows and conflicts with nothing. The README log row matches the status line.

### The two points already settled

- **E0.6-39.** The owner answered "No" on card HAG-70 at 2026-12-09T21:06:30.264Z ("The record just states your answer; the consultants review the design and code that follow from it"). That was about 31 minutes before `ad3ba12` was committed (21:37:41Z). The record still calls the entry open and makes the status depend on it. **Not worded correctly; see S1.**
- **E1.1-5.** Worded correctly. The ADR and the owner queue keep the workaround and its test. They say plainly that the owner approved drafting a report, and that the draft is dropped only because #957 already reports the same bug, citing the owner's "Verify all 10 are valid and necessary". They label this as an agent reading, leave any comment on #957 to the owner (H11), and offer a draft on request. That fits the owner's note.

### First-hand checks (2026-12-09; requests carried no project or owner names)

| Claim | Source | Result |
|---|---|---|
| `libcrux-ml-kem` 0.0.13 released 2026-12-09, 0.0.12 on 2026-11-19 → pinnable from 2026-12-23 | crates.io `/versions` | Confirmed |
| `getrandom` 0.4.4 released 2026-12-07, 0.4.3 on 2026-06-17 → 0.4.4 allowed from 2026-12-21 | crates.io | Confirmed |
| `ctutils` 0.4.9 (2026-12-06) / 0.4.8 (2026-11-02); `hybrid-array` 0.4.16 (2026-12-09) / 0.4.15 (2026-09-08); `rand` 0.10.5 (2026-12-09) / 0.10.4 (2026-11-15); `block-buffer` 0.12.2 (2026-12-07); none yanked | crates.io | Confirmed. Each lock target is at least 14 days old |
| `rand 0.10.4` works with the libcrux 0.0.13 siblings | crates.io: `libcrux-traits 0.0.11` requires `rand ^0.10` | Confirmed |
| GHSA-5pq6-3fh2-3h7f: `block-buffer` ≥0.11.0, ≤0.12.1, low, published 2026-12-07, `Eager` `get_pos` on an uninitialised block | GitHub repository advisory API (RustCrypto/utils) | Confirmed. OSV returns "not found" for this ID, so the "not in OSV" note still holds |
| RUSTSEC-2026-0074 fixed at 0.0.8; -0207 and -0208 at 0.0.10 | OSV records of the RustSec IDs | Confirmed |
| `libcrux_disable_zeroization` is new in `libcrux-secrets 0.0.9` and turns zeroisation off | crate files 0.0.8 and 0.0.9 | Confirmed: `src/zeroization.rs` lines 30, 93 and 111 in 0.0.9; no mention in 0.0.8 |
| The published `getrandom 0.4.3` crate contains a `build.rs` | crate file | Confirmed |

## Blockers

None.

## Should-fix

- **S1. The E0.6-39 caveat is out of date** (ADR-0079 line 3; `5-record-report.md`, "Status decision", third bullet). Both still say E0.6-39 is open and that the status "is revisited" if the owner answers "Yes". The owner answered "No" (HAG-70, 2026-12-09T21:06:30Z) before this commit. In an Accepted record that is a false statement, although the status itself does not change. Replace the parenthesis with, for example: "E0.6-39 was answered 'No' on card HAG-70 (2026-12-09): a record of an owner answer about ★ work is not itself ★, so this record needs no consultant review; the consultants review the E1.2 and E1.3 design and code." Fix this before merge. Note: `owner-queue.md` still lists E0.6-39 under Open (intro and entry, line 160). Moving it belongs to whoever records HAG-70, not to this branch, but the two should not contradict each other for long.
- **S2. "Latest" is reconciled by an agent reading.** The owner asked for "the latest versions of each package". The record reads that through the 14-day rule approved in the same answer, so it pins `getrandom 0.4.3` while 0.4.4 is the newest release, and it delays libcrux 0.0.13. The reading is conservative, labelled, and the only way to keep both owner statements true. Still, it settles a tension between two things the owner said, which D-028 leaves to the owner. Put a one-line confirmation on the next owner card ("'latest' = newest release at least 14 days old, unless it fixes a security bug: yes/no"). This does not block the merge: nothing is pinned before E1.2 to E1.4, and 0.4.4 becomes allowed on 2026-12-21.
- **S3. New CI scope is written as rules in an Accepted ADR.** "CI also scans GitHub security advisories for every repository behind a locked crate", "A CI check compares each lock entry's crates.io publish date with the commit date" and the lock-only reach of E1.1-9 come from the audit and an agent reading, not from the owner. They are stricter, never looser. But they add E0.2 scope and may need a tool beyond the cargo-deny and cargo-audit the owner approved on HAG-73, and new tools are owner choices under "Always ask". Either word them as "proposed for E0.2; the tool is chosen with the owner", or confirm them on the same card as S2.

## Nits

- **N1.** "Transitive lock targets" ends: "Every other direct and transitive version above was at least 14 days old and the newest of its line on 2026-12-09." That is not true of `libcrux-ml-kem 0.0.13` and its five siblings, which are 0 days old and appear in the tables above. Add "apart from the libcrux 0.0.13 set, which waits until 2026-12-23".
- **N2.** The "Owner questions" intro says the questions "stay here as they were asked" and that "two figures … were later corrected". But only E1.1-7's text was edited in the ADR, with no marker in the line itself. E1.1-1 still says "about 46" in the ADR, while the owner queue has inline markers for both. Treat both the same way: leave the asked text as it was and point to the correction, which suits a record of what was asked.

## Threat note

A faithfulness error here would carry Accepted status. The risks are owner words that were changed, or an agent reading presented as an owner decision that later loosens a rule. I found neither. The quotes match the card exactly, the readings are labelled, and every applied change tightens a control: a later libcrux pin, a refused cfg that would turn off key wiping, GitHub advisories counted, and the whole lock file under the age rule. The only defect is the stale E0.6-39 sentence (S1), which points to a more cautious status than is needed, never a weaker one.
