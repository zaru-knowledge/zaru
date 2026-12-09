# Report 5: recording the owner's approval of ADR-0079 (E1.1)

- **Branch:** `e1.1-record-approvals`, from `e1.1-version-audit` (4f69a31), with `main` (17c437f, which contains 95ab286) merged in.
- **Date:** 2026-12-09. **Writer:** record temp. Docs only; nothing merged to `main`, nothing pushed.
- **Owner answer:** card HAG-74, answered 2026-12-09T21:11:47.529Z, read directly from the hive card (`a`, `chosen` = option 0 "Approve all 10", and the question text), not from a relay. Word for word:

  > Approve all 10
  >
  > Note: I want to ensure that we are using the latest versions of each package and to ensure that each one is reliable and has no known vulnerabilities. Verify all 10 are valid and necessary.

- **Inputs applied:** [4-version-audit.md](4-version-audit.md) (its "Changes recommended to ADR-0079") and the three nits of [3-check.md](3-check.md).

## Status decision

ADR-0079 status is **"Accepted (owner 2026-12-09); KEM pins wait on H4-2"**. Why the repo rules allow it:
- [ADR-0039](../../adr/0039-adr-acceptance-and-threat-model-rank.md) (owner rule): a record of an owner answer is Accepted when written; a ★ record also needs consultant review. E1.1 is not ★ in `docs/implementation-plan.md` (line 91; E1.2 and E1.3 are).
- No rule makes acceptance wait on an open H-task. H4-2 gates the KEM pins and KEM code, not the record; the status line and Consequences say so.
- One open entry bears on it: **E0.6-39** asks whether a record that places requirements on ★ work counts as ★. Its recommendation (A, "No") and the branch's literal reading keep this Accepted. If the owner answers "Yes", the status goes back to Proposed until consultant review. The status line names this.
  *Correction (fix 1 of the record, [3-fix-record.md](3-fix-record.md)): this was already out of date. The owner answered E0.6-39 "No" on card HAG-70 at 2026-12-09T21:06:30Z, before this record was committed. The status line now says so, and E0.6-39 is under "Answered" in `owner-queue.md`.*

## Change map

Line numbers are in the files as committed on this branch.

### `docs/adr/0079-crypto-library-selection.md`

| Change asked | Where | What was written |
|---|---|---|
| Status | 3 | Accepted (owner 2026-12-09); KEM pins wait on H4-2; ADR-0039 basis; E0.6-39 caveat; no KEM code before H4-2. |
| Date line | 4 | Notes the revision after the owner answer and the audit. |
| Owner answer, word for word | 349-372 | New "Owner answer": card question and ten items word for word, option chosen, answer word for word, item-to-option map. |
| Agent reading kept apart from owner words | 374-383 | New "How it is applied (agent reading, not owner words)". |
| Decision intro | 37 | "Proposed by an agent and approved by the owner"; pins follow the audit and E1.1-9. |
| E1.1-10 answered | 13 | Context names the answered ABI choice. |
| E1.1-7 answered | 14 | Context names the approved allow-list. |
| **Pins:** libcrux 0.0.13 from 2026-12-23 at E1.2 | 45, 84 | Selection table row and ML-KEM heading: pinned only on or after 2026-12-23, after re-running the check; 0.0.12 is not an agent's fallback (no key wiping). |
| **Pins:** getrandom | 52, 70, 80 | `=0.4.3`; 0.4.4 allowed from 2026-12-21. |
| **Pins:** compliant transitive versions | 54 | New "Transitive lock targets": `ctutils 0.4.8`, `hybrid-array 0.4.15`, `rand 0.10.4`, `block-buffer 0.12.2` (security exception). Pre-fix wording; the correction is in "Agent readings to check", item 3, and the owner's one-off yes on HAG-74. |
| Transitive table updated | 62, 64, 65, 67, 68, 70 | Header; libcrux row `rand 0.10.4` and sibling note; `version_check` under `generic-array`; `hybrid-array 0.4.15`, `ctutils 0.4.8` (×2); `getrandom 0.4.3`. |
| **53 crates, not 51** | 60 | Graph paragraph: 53 = 52 normal (51 + `getrandom`) + `version_check`; 51 on armv7/wasm32; 6 build-time; 47 in the app (45). |
| Duplicates | 74 | `rand` 0.8.8/0.10.4; the 7 pairs approved by name (E1.1-8). |
| **E1.1-7:** cargo-deny and `MIT/Apache-2.0` | 76, 262 | Licences paragraph: `version_check`'s legacy string named; confirm how cargo-deny reads it against the CI version, else a `[[licenses.clarify]]` entry. Rules bullet points to it. |
| wasm32 switch named | 80 | `wasm_js` Cargo feature. |
| Audit's vulnerability result | 227 | Advisories intro: cargo-audit, OSV and GitHub advisories re-run 2026-12-09, no known vulnerability. |
| RUSTSEC-2026-0074 wording slip | 232 | -0074 fixed ≥0.0.8; -0207/-0208 ≥0.0.10. |
| `ctutils` pinned version | 234 | 0.4.8. |
| GHSA-5pq6-3fh2-3h7f | 235 | New advisories row; notes it was in neither RustSec nor OSV. |
| **Reliability notes** | 243-248 | New "Reliability": `cfg-if` repository archived (246), `fips205` one owner (247), `classic-mceliece-rust` idle 21 months (248). |
| Build scripts, `getrandom 0.4.3` | 253 | Ninth `build.rs`; the 0.4.3 crate file was checked and contains one. |
| **Nit N1:** `version_check` as build-time code | 254 | New "1 build dependency" bullet. |
| **E1.1-3:** `libcrux_disable_zeroization` | 257, 266 | Build-time cfg list; "Pinned `RUSTFLAGS`" names it as refused, and CI fails a release build that carries it. |
| GitHub advisory scan in CI | 262 | Rules bullet. |
| E1.1-3 answered | 264 | NEON gate: "owner approved E1.1-3 A". |
| **E1.1-5:** cite #957, no new report | 265, 380 | Wrapper wiping bullet cites RustCrypto/password-hashes #957; "How it is applied" says why no report is drafted and that commenting is the owner's call (H11). |
| **E1.1-9:** whole lock file; GitHub advisories count | 267 | Release-age rule: every `Cargo.lock` entry, lock-only ones included; a RustSec or GitHub advisory counts as a security fix; CI compares publish dates. Pre-fix wording; the correction is in "Agent readings to check", item 3. |
| E1.1-6 answered | 273 | `aes 0.9.4`, floor 1.89. |
| Owner questions intro | 291 | Now answered; points to "Owner answer"; names the two later corrections to question text. |
| **Nit N2:** "Unicode table library" | 76, 326 | Licences paragraph and question E1.1-7 text. The card did not show this phrase. |
| Consequences | 387, 388, 390, 393 | E1.2 waits on H4-2 and the 2026-12-23 date; questions answered; E0.2 `deny.toml` work now known (licences, duplicates, GitHub scan, age check); open risks updated (#957, reliability). |

### `docs/owner-queue.md`

| Change asked | Where | What was written |
|---|---|---|
| Move E1.1-1..10 to Answered | 1576-1785 (removed from Open) | The ten entries moved, unchanged except as below, before E0.1-14. |
| Owner's words quoted exactly, date 2026-12-09 | 1576-1610 and each entry's Answer line | E1.1-1 holds the card question, items and options word for word. Each entry quotes the answer in full with date and time, names its card item, and says it matches the entry's recommended option. |
| What was applied | 1610, 1630, 1649, 1668, 1688, 1707, 1726, 1746, 1765, 1785 | One "Applied" line per entry, pointing to ADR-0079. |
| Intro paragraph | 17 | E1.1-1..10 answered on 2026-12-09 (HAG-74) and under Answered. |
| Question-text corrections | E1.1-1 and E1.1-7 Question lines | "about 46" given as 47; "Unicode table library". Each marked as corrected after the answer and not shown on the card. |

### Other files

| Change | Where |
|---|---|
| ADR log row: status | `docs/adr/README.md` line 118 |
| **Nit N3:** 51 vs 52/53 in the fix report | `docs/reviews/e1.1-library-adr/2-fix-report.md` line 11: correction appended in italics; the original sentence is kept. |

## Agent readings to check (D-028)

These are written as agent readings in ADR-0079, "How it is applied", not as owner words. The next review should confirm that each stays within the owner's answer:
1. **"Latest" means newest at least 14 days old.** This reads the note through the approved E1.1-9. It puts libcrux 0.0.13 off until 2026-12-23 and keeps every pick.
2. **E1.1-5: no draft report.** The owner approved item 5 as worded, "and draft an upstream report". The audit found #957 already open, and the owner asked to verify each item is necessary. This record tracks #957 and offers a draft on request instead. A reviewer who reads "Approve all 10" as requiring the draft regardless should raise it with the owner.
3. **E1.1-9 covers lock-only entries, and GitHub advisories count.** These extend the rule's reach under "no known vulnerabilities". They are stricter, never looser.
   *Correction (fix 1 of the record, [3-fix-record.md](3-fix-record.md)): wrong for the security exception. Counting a maintainer's own GitHub repository advisory as a reason to skip the wait loosened the rule (red team B1). The owner confirmed on HAG-74 (2026-12-09T21:50:54Z) that only an independently reviewed advisory (RustSec or GitHub's reviewed database) lets a release skip the wait; `block-buffer 0.12.2` is a named one-off owner exception. Repository advisories stay in the CI scan, where they can only block.*

## Threat note

A recording error here would carry Accepted status (`docs/adr/README.md`). So the owner's words were copied from the hive card itself, and every agent inference is labelled. An attacker gains nothing new from these edits. They tighten the rules: a later pin date for libcrux, a refused cfg that would turn off key wiping, GitHub advisories in the security exception and CI scan, and an age check across the whole lock file. No primitive, binding decision or guarantee changes. The branch touches protected paths (`docs/adr/`, `docs/owner-queue.md`, `docs/reviews/`), so it needs a second review and a red team before merge.
