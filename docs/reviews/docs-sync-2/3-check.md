# Docs sync 2: check 1 of fix 1

- **Branch:** `docs-sync-2` at `319a95d`, on `main` `453d641`.
- **Checked:** the fix diff `fb940e8..319a95d` against every finding in [1-review.md](1-review.md) and [1-redteam.md](1-redteam.md), using the map in [2-fix-report.md](2-fix-report.md). The merge commits `fb88788` and `80b8621` add only the two review files; the fix is `319a95d`.
- **Source of truth:** every field of hive cards HAG-51 to HAG-77 in the hive `tasks.json` (questions, options, answers, `chosen`), read by script from that file.

## Verdict: PASS

No blocker. Every finding is fixed as the fix report says. Two nits below; neither changes meaning.

## Findings, one by one

| Finding | Check | Result |
|---|---|---|
| Red team S-1, review S2: proposed rows read as binding | Read `CLAUDE.md:18`, `:19`, `:25`, `:26` and `product.md:15`. Each proposed row named exists under "Proposed: not binding" in `decisions.md` (D-008 `:61`, D-011 `:62`, D-012 removal `:63`, D-034 `:78`, D-036 `:80`, D-044 `:88`, D-045 `:89`) | Fixed. Every rule resting on a proposed row says "pending owner approval". The bare "dropped for good (PLAN-3)" now cites HAG-67 Q1 plus proposed D-012 removal |
| Red team S-2, review S3: registered ML-DSA-87 id credited to the owner | `CLAUDE.md:19`, `threat-model.md:79`, `architecture.md:46`, `adr/0031-crypto-baseline-and-agility.md:22` | Fixed. Each marks the clause "*Agent text, following proposed D-044*", as proposed D-008 does. `threat-model.md:79` credits HAG-67 Q2 only with "not built" |
| Red team S-3: Zaru Identity overclaim | `product.md:39` against `architecture.md:214` | Fixed. The "learns" and "can't learn" wording is copied from `architecture.md:214` |
| Red team S-4, review S1: threat model waits for `CLAUDE.md` | `threat-model.md:661` against `CLAUDE.md:9` | Fixed |
| Red team S-5, review N3: ADR-0030 and ADR-0032 not word for word | Script: every non-blank line of each ADR's Decision section looked up in `architecture.md`, link targets normalised | Fixed. ADR-0030, 0031 and 0033 to 0037 match fully. ADR-0032 differs only by "What each holds and learns:", which `0-change.md:73` now names |
| Review N1, red team N-2: card range | `product.md:5`, `threat-model.md:5`, `0-change.md:5` | Fixed: "HAG-51 to HAG-77" |
| Review N2: `edb7400` event | `threat-model.md:5`, `owner-queue.md:17`; `reviews/sha256-conversion.md:54` maps `edb7400` to `c53b4a0` | Fixed. The `owner-queue.md:17` diff changes only that clause |
| Review N4, red team N-1: example overstated | `product.md:33` | Fixed. The differences named match proposed D-003 (4) and D-040 |
| Red team N-3: "account names" too broad | `CLAUDE.md:27` | Fixed: "local machine account names". The owner quote is unchanged |
| Red team N-4: what moves ADR-0030 to 0037 to Accepted | `0-change.md:79` against proposed D-029 (addition), `decisions.md:75`, and ADR-0054 | Fixed, and consistent with both |

## Owner quotes, by script

The script pulled every double-quoted string on an added line of `fb940e8..319a95d` and searched all card text for it. Outside `docs/reviews/`, the owner quotes on changed lines are "No elliptic-curve signatures in Zaru at all. We must be quantum secure." and "Ensure code and files committed are always secure from hereon out." (`CLAUDE.md:18`, `:27`). Both match. The other quoted strings on changed lines are not owner quotes: the "Answered", "research first", "Free for now" and "Approve all 10" strings in the `owner-queue.md:17` line, whose diff changes only the `edb7400` clause, and the framing line in ADR-0032. The quotes in the fix report match too ("Not until architecture.md is edited", "Commits show only your name"). The unquoted card citations added by the fix also hold: HAG-64 lists "SLH-DSA only" for witnesses, and HAG-67 Q1 says "Drop compatibility mode for good".

## Binding status

- Nothing proposed reads as binding. Every new "(proposed D-0xx)" mark in `CLAUDE.md`, `product.md`, `threat-model.md`, `architecture.md` and ADR-0031 names a row in the proposed section of `decisions.md`. The only "approved" claims are for D-029 and D-030 (`CLAUDE.md:9`, `threat-model.md:661`, `product.md:101`), which HAG-51 approved ("D-029; D-030; D-031; D-032").
- ADR-0030 to ADR-0037 all stay **Proposed**: each status line (line 3) and `docs/adr/README.md:62` to `:69`.
- `decisions.md` is not changed by this branch's fix.

## Hygiene

- No absolute local paths on added lines. The only `/Users/` hit is the red team's description of its own search pattern in `1-redteam.md`, not a path.
- `tools/spdx_headers.py` and `tools/test_spdx_headers.py` pass.
- Every relative link in the ten changed files resolves.

## Nits (not blocking)

- **N1.** `docs/adr/0032-components-and-what-each-learns.md:37` and `:38` are two blank lines left by removing the KMS bullet. Markdown renders them the same as one.
- **N2.** `CLAUDE.md:19` lists the approved primitives without ML-DSA-87, which binding D-008 (`decisions.md:16`) still allows for size-bound uses. The next sentence marks SLH-DSA as the only signature, "pending owner approval", so a reader sees why. It goes away once the owner approves proposed D-008.
