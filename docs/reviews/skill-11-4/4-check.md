# Check 4: PR #21 (skill-11-4), stale line references (HAG-18)

Range `6eb2a70..921bb0c`. `C` is `.claude/skills/crypto-redteam/references/checklist.md` at `921bb0c`.

**Verdict: PASS.**

## Scope of the range

`git diff --stat 6eb2a70 921bb0c`: two files, 8 lines in, 8 out. Only line references change:

- `docs/reviews/skill-11-4/2-fix-report.md` lines 3, 7, 10, 11, 12, 13.
- `docs/reviews/skill-hqc/0-change.md` lines 27, 38.

No wording outside the references changes. `C` and every other file are untouched.

## References against `C` at `921bb0c`

| Reference | Lines in `C` | Right? |
|---|---|---|
| `2-fix-report.md:3`, item 11.4 runs `C:317-343` | 317 "11.4 **Registered but unbuilt…**" to 343 "([FIPS207] in `sources.md`)" | yes |
| `:7` RT-1 `C:327-328` | test-build bullet, "public betas included" | yes |
| `:7` RT-1 `C:334-337` | public-betas bullet (unlabelled, shared key, no re-protection) | yes |
| `:10` RT-4 `C:338` | "a single-KEM id that is not marked" | yes |
| `:11` RT-5 `C:339-340` | downgrade to the test id (11.3) | yes |
| `:12` RT-6 `C:340-341` | policy list naming the test id signed by a production-trusted key | yes |
| `:13` RT-7 `C:341-343` | any use once FIPS 207 is final; record its status | yes |
| `0-change.md:27` `checklist.md:456` | 16.1 **OHTTP.** | yes |
| `0-change.md:38` `checklist.md:334` | public-betas bullet | yes |

Check 3 found no problem with the content; only rule (a) needed a re-check, and it holds. Hygiene: no absolute local path, account name, email or secret in the range or in this file.
