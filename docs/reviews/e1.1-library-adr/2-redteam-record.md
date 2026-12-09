# Red team of the record of the owner's approval of ADR-0079 (E1.1)

- **Branch reviewed:** `e1.1-record-approvals`, tip `ad3ba12`. Diff `4f69a31..ad3ba12`, without the `main` merge `86fe5d8` (that merge brings only already-reviewed research and review files). The change is the one commit `ad3ba12`: `docs/adr/0079-crypto-library-selection.md`, `docs/adr/README.md`, `docs/owner-queue.md`, `docs/reviews/e1.1-library-adr/2-fix-report.md`, `5-record-report.md`.
- **Basis:** owner answer on card HAG-74 (read from the hive card itself), [4-version-audit.md](4-version-audit.md), [ADR-0039](../../adr/0039-adr-acceptance-and-threat-model-rank.md), owner answer to E0.6-39 on card HAG-70.
- **Date:** 2026-12-09. Review only; nothing fixed.

## Verdict: FAIL

One blocker (B1). The owner's words are quoted exactly, every audit change is applied, the status is allowed by ADR-0039, and every version and advisory claim I checked holds. The blocker is a rule change. The record counts a GitHub repository advisory as enough to skip the 14-day wait (E1.1-9). It calls that change "stricter, never looser", but it widens the exception. That is a security trade-off made by an agent, and Accepted status would make it binding.

## What was checked first-hand

| Claim | Source | Result |
|---|---|---|
| Owner question and answer quoted word for word | `tasks.json` card HAG-74 (`q`, `a`, `chosen`, `answeredAt`) compared by script with every quote block | **Exact.** The answer appears exactly in ADR-0079 (1×), owner-queue (10×) and the record report (1×). The question appears exactly in ADR-0079 and owner-queue E1.1-1. No near misses. Time `21:11:47.529Z` and option 0 "Approve all 10" match. |
| E1.1 entries moved unchanged apart from the labelled changes | old entries at `4f69a31` diffed with the new Answered entries | Only `Answer` lines, `Card`/`Applied` lines and the two labelled question-text corrections (E1.1-1 "about 46", E1.1-7 "Unicode table library") differ. |
| `libcrux-ml-kem 0.0.13` 2026-12-09, `0.0.12` 2026-11-19; `libcrux-secrets 0.0.9` 2026-12-09 | crates.io `/versions` | Match. 2026-12-09 + 14 days = **2026-12-23** ✓. |
| `getrandom 0.4.4` 2026-12-07, `0.4.3` 2026-06-17 | crates.io | Match. 0.4.4 may be pinned from **2026-12-21** ✓. |
| `ctutils 0.4.9` 2026-12-06 / `0.4.8` 2026-11-02; `hybrid-array 0.4.16` 2026-12-09 / `0.4.15` 2026-09-08; `rand 0.10.5` 2026-12-09 / `0.10.4` 2026-11-15; `block-buffer 0.12.2` 2026-12-07 | crates.io | Match. None yanked. |
| The lock targets work together with the libcrux 0.0.13 set | crates.io `/dependencies` | `libcrux-traits 0.0.11` needs `rand ^0.10`; `block-buffer 0.12.2` needs `hybrid-array ^0.4`; `digest 0.11.3` needs `ctutils ^0.4`. They resolve. |
| RUSTSEC-2026-0074 fixed ≥0.0.8; -0207 ≥0.0.10; RUSTSEC-2026-0385 ≥0.4.4 | RustSec `advisory-db` main, `[versions] patched` | Match. The wording-slip fix is correct, and `ctutils 0.4.8` is still patched. |
| GHSA-5pq6-3fh2-3h7f: `block-buffer`, low, 2026-12-07, affects 0.11.0–0.12.1 | GitHub API `repos/RustCrypto/utils/security-advisories`; `GET /advisories/GHSA-5pq6-3fh2-3h7f`; the 0.12.2 crate's CHANGELOG | Match, with two details that matter for B1. (a) It is a **repository** advisory, published by the crate's own maintainer. `GET /advisories/<id>` (GitHub's reviewed global database) returns **404**. (b) Its `patched_versions` field is empty. "Fixed in 0.12.2" is inferred from the range end and from the 0.12.2 CHANGELOG ("Marked `Sealed::get_pos` as `unsafe`", #1631), which is consistent. |
| E1.1 not ★ | `docs/implementation-plan.md` line 91 (E1.2 and E1.3 are ★) | Match. |

## Status line against ADR-0039

"Accepted (owner 2026-12-09); KEM pins wait on H4-2" is **allowed**. ADR-0039 (card HAG-20) says "an ADR recording your answer is accepted when written; … a ★ ADR also needs consultant review". E1.1 is not ★. The owner answered E0.6-39 "No" (HAG-70, 2026-12-09T21:06:30Z): a record of an answer about ★ work is not itself ★. No rule ties acceptance to an open H-task. The "KEM pins wait on H4-2" suffix only narrows the status.

Accepted status has a side effect. `CLAUDE.md` counts accepted ADRs as settling questions, so the agent readings in "How it is applied" become binding text along with the owner's answer. B1 and S2 follow from this.

## Blockers

**B1. The security exception in E1.1-9 now trusts a maintainer's own advisory, and the record calls this "stricter".**
- *Where:* ADR-0079 "Rules for every pinned crate", Release age bullet ("A release 'fixes a security bug' if a RustSec advisory **or a GitHub security advisory** says so"); "How it is applied", "No known vulnerabilities" bullet; owner-queue E1.1-9 Applied line; `5-record-report.md`, "Agent readings to check" item 3 ("They are stricter, never looser").
- *The owner's words:* E1.1-9 A, "A version must be public for N days before we pin it … unless it fixes a security bug". Its stated reason: "A short wait lets others find a broken or hijacked release first". The answer named no source of evidence.
- *Attack:* the 14-day wait guards against a hijacked or careless maintainer account. A GitHub repository advisory is written and published by that same repository's maintainers, with no third-party review. GHSA-5pq6-3fh2-3h7f is one: published by the `block-buffer` maintainer, absent from GitHub's reviewed database (404) and from RustSec and OSV. An attacker who controls a maintainer account can publish a malicious release plus a repository advisory saying the release fixes a security bug. Under the written rule, that release then qualifies for same-day pinning. Only RustSec has independent triage. So counting GitHub advisories in the *CI scan* makes the rule stricter, but counting them in the *exception* makes it looser. The record presents both halves as stricter.
- *Why it blocks:* `CLAUDE.md` "Always ask" lists "any security or privacy trade-off". "Stricter, never looser" is an overclaim, and with Accepted status the widened exception would become a binding rule. The per-bump protected-path review reduces the risk but does not cancel it, because the rule tells that reviewer the release is allowed.
- *Fix options (for the record writer and the owner, not made here):*
  1. Keep GitHub advisories in the CI scan. For the exception, accept only advisories listed by an independent reviewer (RustSec, or GitHub's reviewed global database). A maintainer-only advisory goes to the owner case by case.
  2. Ask the owner which sources count (new owner-queue entry, options and recommendation).

  Either way, `block-buffer 0.12.2` currently rests on a maintainer-only advisory. Under option 1 it becomes a one-off owner question: 0.12.2 now, or 0.12.1 (affected, low severity) until 0.12.2 is 14 days old on 2026-12-21. Also correct item 3 in `5-record-report.md`.

## Should fix

**S1. E0.6-39 is still called "open" although the owner answered it before this commit.** The ADR-0079 status line ("open entry E0.6-39 asks … if the owner answers 'Yes' there, this status is revisited") and `5-record-report.md` "Status decision" both treat it as pending. The owner answered "No" on card HAG-70 at 21:06:30Z, half an hour before `ad3ba12` (21:37:41Z). Replace the caveat with "E0.6-39 answered 'No' (HAG-70, 2026-12-09): a record about ★ work is not ★", or mark it resolved. Recording E0.6-39 itself in `owner-queue.md` (still listed as open on line 17) belongs to another branch, not this one.

**S2. The "latest" reading is an agent's resolution of two owner statements that pull apart. It should be confirmed by the owner, not made binding by Accepted status.** The note says "using the latest versions of each package". E1.1-9 says wait 14 days. The record reads "latest" as "newest release at least 14 days old" and pins `getrandom 0.4.3` while 0.4.4 is out. It also locks `ctutils`, `hybrid-array` and `rand` one release back. The reading is clearly labelled, sensible and conservative, and no dependency is added before E1.2–E1.4. But `CLAUDE.md` lists "requirements that are ambiguous, conflicting" under Always ask. Add a one-line owner-queue confirmation, recommendation "newest at least 14 days old", before any of these pins is written into a `Cargo.toml`.

**S3. The new CI age check compares a release's publish date with "the commit date".** A git commit date is set by whoever makes the commit, so backdating it passes the check. Compare against the CI run's own clock, or the merge time. (ADR-0079 Release age bullet; Consequences, E0.2 line.)

**S4. One sentence overstates the age of the graph.** "Every other direct and transitive version above was at least 14 days old and the newest of its line on 2026-12-09" (after "Transitive lock targets"). The libcrux siblings in the transitive table (`libcrux-sha3 0.0.13`, `-intrinsics 0.0.11`, `-secrets 0.0.9`, `-traits 0.0.11`, `-platform 0.0.5`) were released 2026-12-09, as the table row itself says. Add "except the libcrux 0.0.13 set, which follows the ML-KEM pin date". Also: on 2026-12-23, `rand 0.10.5` will be 14 days old, so the lock targets are a snapshot for the re-check, not final values.

## Nits

- **N1.** "per the owner's 'verify ... necessary'" (ADR-0079 "How it is applied", E1.1-5; owner-queue E1.1-5 Applied). The owner wrote "Verify all 10 are valid and necessary." Quote it whole, with the capital V. The current ellipsis also hides that the owner asked about the ten items, not about parts of an item. **The E1.1-5 reading is otherwise worded correctly:** it is labelled as an agent reading, the workaround stands, #957 is cited, a draft is offered on request, and commenting is left to the owner (H11). It fits the owner's verify-necessary note as settled.
- **N2.** "under the owner's condition" (ADR-0079 Decision; owner-queue E1.1-1 Applied) and "The owner's note set a condition" ("How it is applied"). The owner's word is "Note". Use "the owner's note"; "condition" is the audit's word.
- **N3.** The GHSA-5pq6-3fh2-3h7f row and the audit say 0.12.2 is the fix. The advisory gives only an affected range and no patched version. Say "range ends at 0.12.1; 0.12.2 marks `get_pos` unsafe (CHANGELOG #1631)".
- **N4.** The lock-only half of E1.1-9 has a cost the record doesn't mention. The audit's targets include `pin-project-lite` 0.2.19 → 0.2.6 (2021, across a yanked range) and `serde` 1.0.230 → 1.0.228. Name these lock targets, or say that the E1.2 check picks them, so nobody is surprised by the downgrade.
- **N5.** Stale wording, unchanged by the diff but now answered: "32-bit ARM and x86_64 Android depend on question E1.1-10" (CT harness bullet). E1.1-10 is answered: 64-bit ARM release only, x86_64 debug only.

## Settled points, confirmed

- **E0.6-39:** the owner answered "No". The status is correct, but the wording is stale (S1).
- **E1.1-5:** no new upstream report because #957 exists. This fits "Verify all 10 are valid and necessary" and is labelled as an agent reading. Fix only the quote (N1).

## Not found

- No change to `.github/protected-paths`, `CLAUDE.md`, `decisions.md` or any non-doc path. The `deny.toml` ban list and crate-name allow-list text are unchanged. Refused `--cfg` values gain `libcrux_disable_zeroization` (stricter). The licence list narrows to the owner's three.
- No pin is newer than 14 days without a stated reason: libcrux is deferred to 2026-12-23, and `getrandom`, `ctutils`, `hybrid-array` and `rand` are set back. `block-buffer 0.12.2` is the only exception (see B1).
- No pin reintroduces a known vulnerability. `ctutils 0.4.8` ≥0.4.4 (RUSTSEC-2026-0385), `rand 0.10.4` ≥0.10.1 (RUSTSEC-2026-0097), `libcrux-sha3` ≥0.0.10. `libcrux-ml-kem 0.0.12` is correctly barred as an agent fallback because it lacks key wiping.

## Threat note

The risk in this branch is the weight of Accepted status. The owner's answer is recorded faithfully. The agent readings attached to it inherit that weight, and one of them (B1) lets an upstream account holder skip the release wait by publishing their own advisory. Fixing B1, and confirming S2 with the owner, keeps the binding text within what the owner approved.
