# Docs sync 1: change record

- **Branch:** `docs-sync-1`, from `main` `a84b817`. Not pushed, not merged.
- **Task:** hive work `zaru-docs-sync-1`: make the docs match every owner answer recorded so far (hive cards HAG-58 to HAG-76).
- **Source of truth:** the `q`, `a` and `chosen` fields of those cards in the hive `tasks.json`, quoted word for word. Research notes used instead of re-deriving: `docs/research/one-time-keys.md`, `availability-rollback.md`, `backend-key-vouching.md`, `strict-channel.md`, `host-app-trust.md`, `plan-simplification.md`.
- **Review needed:** every file here except the research notes is a protected path, so the branch needs the second review and the red team (CLAUDE.md, Merge policy). No D-entry is marked approved. ADR-0030 to ADR-0037 stay Proposed (HAG-70 E0.6-38: "Not until architecture.md is edited"); they can be accepted once this `architecture.md` edit is reviewed and merged.

Line numbers below are at this branch's tip.

## 1. Answer → lines changed

| Card and answer (owner's words) | `decisions.md` (proposed batch) | `architecture.md` | `implementation-plan.md` | `owner-queue.md` |
|---|---|---|---|---|
| HAG-58: "Approve as proposed" (D-009 wording) | D-009 :48 | Pairing step 3 :180 | — | E0.6-16 follow-up :1181 |
| HAG-63 Q1: "seems to be a developer optional feature, so both are good" | D-003 (4) :46; D-046 :79 | Accepted limits :19, example :21; Host app rows :34, :214; Key custody :98; Residual risks :236–241 | — | E0.6-34 follow-up :1712 |
| HAG-63 Q2: "Keys stay in the phone`s security chip; A separate Zaru app" (+ note) | D-046 :79 | Zaru app component :84; Key custody table :98 | E3.7 :131, E3.8 :132 | E0.6-34 follow-up |
| HAG-63 Q3: "Yes, test it" | D-046 source cell | Spike line :106 | E3.6 :130 | E0.6-34 follow-up |
| HAG-64: "Accept" (no handshake replaces a trusted key); "Unlisted by default, listed on request"; "Record only"; "Three, any two sign"; "No" (weaker option) | D-040 :73; D-019 :54; D-045 :78 | Backend impersonator row :32; How the app knows its backend's key :135; Transparency log :83, :195, :212; App backend row :213 | DoD :21; E0.9 part 3 :88; E5.9 :156; E13.5 :256 | E0.6-35 follow-up :1784 |
| HAG-64 witnesses: "SLH-DSA only" | D-008 :47; D-019 :54 | Signatures row :46; witnesses :200 | E4.3 :140; M4 :45; risk :331 | E0.6-35 follow-up |
| HAG-65 Q1: "Fresh key per session + vault + optional in-person secret" (+ Zcash note) | D-041 :74 | Channel traffic :142; Residual risks | E0.9 part 3 :88 | E0.6-36 follow-up :1945 |
| HAG-65 Q2: "Always both" | D-041 :74 (D-007 unchanged) | Channel traffic :142 | E0.9 part 3 | E0.6-36 follow-up |
| HAG-67 Q1 (PLAN-3): "Drop compatibility mode for good" | D-003 (1) :46; D-012 :50; D-017 :53; D-025 :56; D-034 :67 | Accepted limits :19; Non-goals :23; Banned :52; Identity service :80, :209; Strict mode :126 (compat section deleted); Residual risks | Out of scope :33; E5.2 :149; E5.4 :151 | PLAN-3 moved :350 |
| HAG-67 Q2 (PLAN-4): "if SLH-DSA is quantum resistant, then let's go with SLH-DSA as one signature" | D-008 :47; D-020 :55; D-044 :77 | Signatures row :46 | E1.3 :98; E15.2 :272 | PLAN-4 moved :389 |
| HAG-67 Q3 (PLAN-5): "Web at M4 with signed bundles; reword D-016" | D-016 :52; D-032 :65 | Residual risks, web :236 | (plan already matched) | PLAN-5 moved :447 |
| HAG-67 Q4 (PLAN-6): "Only the app`s own backend, in the MVP" | D-043 :76 | Zero-knowledge authorization :144 | DoD :18; out of scope :33; E0.9 part 4 :88; E5.8 :155; risk :329 | PLAN-6 moved :486 |
| HAG-67 Q5 (PLAN-7): "Yes, estimate the simpler way too" (+ note) | none (D-013 unchanged) | — | E11.1 :224 | PLAN-7 moved :525 |
| HAG-67 Q6 (PLAN-8): "Only at or above the floor" | D-045 :78 | Security floor :56 | E9.4 :206 | PLAN-8 moved :582 |
| HAG-70: "Yes, M3" (ZK authorization) | D-043 :76 | :144 | header :5, :7; DoD :18; E5.8 :155; risk :329 | PLAN-2 follow-up :2117 |
| HAG-70 E0.6-38: "Not until architecture.md is edited" | D-029 :62 | header :5 (ADRs untouched) | — | E0.6-38 moved :325 |
| HAG-70 E0.6-39: "No" | D-029 :62 | — | — | (already under Answered) |
| HAG-70 E0.6-37 Q1: "Availability only" | D-037 :70 | Non-goals :23; Withholding row :33; Withholding and rollback :163, example :169 | DoD :19; E4.4 :141; E6.6 :167; M3 :44 | E0.6-37 moved :210 |
| HAG-70 Q2a: "Yes, add key-change marks" | D-019 :54; D-037 | Transparency log :83, :195, :212 | E4.4 :141 | E0.6-37 |
| HAG-70 Q2b: "Yes, plan it for M4" (+ note: up to the developer) | D-019 :54; D-037 | Later :171 | E4.5 :142; M4 :45 | E0.6-37 |
| HAG-70 Q3: "Developer chooses under a ceiling you set"; "Ceiling 24 hours, default 15 minutes" | D-037 :70 | :163; Residual risks | DoD :19; E4.4 | E0.6-37 |
| HAG-70 Q4: "Not in the MVP" (export) | D-015 :51 | Later :171 | Out of scope :33 | E0.6-37 |
| HAG-70 Q5: "Plan it for after M4" | D-047 :80 | Later :171 | E16.2 :283; out of scope :33 | E0.6-37 |
| HAG-75 Q1: "Prompt a new kit after each re-key" | D-015 :51; D-042 :75 | Data key row :91; kit :96; Recovery step 3 :189 | DoD :20; E3.5 :129 | OTK-1 :677 |
| HAG-75 Q2: "Yes, slowly in the background" | D-042 | :91 | E3.5 | OTK-1 |
| HAG-75 Q3: "Yes" (destroyable record keys) | D-042 | Per-record key row :92; Write step 1 :151; OP-5 :226 | E6.7 :168; E0.9 part 2 | OTK-1 |
| HAG-75 Q4: "No rotation" | D-042 | Identity key row :90 | — | OTK-1 |
| HAG-17: "Free for now" (H1-2) | — | — | — | H1-2 moved :621 |
| HAG-7: "Stand-in checks by agents" | — | — | — | new `adr/0080-stand-in-merge-gates.md` (+ ADR index) |
| HAG-51 (D-029 to D-032 approved; ask 2), HAG-13, 14, 15, 20, 23, 24, 29, 32, 40, 43, 47 (answers already recorded in ADRs; rows drafted in fix report 2 and never written into `decisions.md`) | D-011 :49; D-029 to D-039 :62–72 | Threat-model rows and OP rows per `reviews/e0.6-threat-model/4-fix-report-2.md` items 1, 7, 8, 10, 11 | — | — |
| Owner chat, 2026-12-09: "if 1 type of algorithm is ideal enough, then let's use this for all ..." | D-044 :77 | Crypto agility :54 | (E1.5 already says it) | — |
| HAG-76 (branch protection): **unanswered** | none | none | none | none; ADR-0080 notes it is open |

## 2. Sizes placed in the plan

| Work | Rows | Agent-weeks | From |
|---|---|---|---|
| Availability set (D1–D5, D8(a)) | E4.4, E6.6, E0.9 parts 1–2 | 7–11 | `availability-rollback.md` §6 |
| One-time data keys (C1, C2) | E3.5, E6.7, E0.9 parts 1–2, E13.5 | 7–10 | `one-time-keys.md` §7 |
| Backend key chain | E5.9, E0.9 part 3 | 5–8 unlisted, +2–4 listed | `backend-key-vouching.md` §5 |
| ZK authorization (already in M3) | E2.7, E5.8, E8.12 and extensions | 15–22 (8–12 new tasks) | `plan-simplification.md` §6 |
| SLH-DSA witnesses (M4) | E4.3 | 3–5, **agent estimate**, no research note sizes it | — |
| Vault fingerprint (M4) | E4.5 | 6–10 | `availability-rollback.md` §6 (D7) |
| Independent storage operators (after M4) | E16.2 | 3–6 plus contracts | `availability-rollback.md` §6 (D9) |

M3 grows by about 19–33 agent-weeks beyond plan review 1 (plan risk row :330).

## 3. Nits from the orchestrator's list

| Nit | Fix |
|---|---|
| `research/strict-channel.md:25` says e0.6 "not yet merged" | Now "merged to `main` since, as `4eafe2a`" |
| `research/host-app-trust.md:41` cites D-007 for the elliptic-curve ban | D-004 |
| `research/plan-simplification.md:29` "Both are under review" | Says both were since reviewed and merged (`de9646d`) |
| `research/plan-simplification.md:43` reads as if PLAN-5 were open | Adds the owner's PLAN-5 answer |
| `reviews/README.md` rows for `e0.1-monorepo`, `e0.6-threat-model` say "not merged yet" | "see `git log --merges` on `main`", as the other rows |
| `reviews/e1.1-library-adr/5-record-report.md` rows :38, :55 (check-record N1) | Pointer to the correction added |
| `adr/0079-crypto-library-selection.md:262` "blocks or flags" (check-record N2) | "blocks a version or flags it for review (E0.2 says which hits block)" |
| Owner-queue "Most urgent" line said E0.6-26 blocks E0.1 and E0.2 | Both merged; line now says (c) and (d) bear on E0.9 |
| `owner-queue.md:117` "answered and" (E0.1) | Not found at `a84b817`; already fixed |
| HAG-7 needs an ADR | ADR-0080 |

## 4. Not done here (out of this task's list)

- `CLAUDE.md` still names "the labelled compat-mode ES256 token" and ML-DSA-87 among approved primitives; `product.md` still rates compatibility mode and lists web in the MVP; `threat-model.md` is untouched. Each needs its own protected change (fix report 2 lists the `CLAUDE.md` edits).
- ADR-0030 to ADR-0037: no status change.
- E0.6-26 parts (c) and (d) stay open.

## 5. Owner questions (conflicts between answers)

Each below is a question for the owner (D-028); nothing in this branch acts on an assumed answer. Where the branch had to write something, it is marked as agent text in `decisions.md`.

- **DS-1. D-012 "removed".** The option said "D-012 is removed", but D-012 is also where strict mode is defined, and D-017 and D-025 point at it. *A (recommended):* D-012 becomes "Removed" and strict mode moves to new D-034, as proposed. *B:* D-012 is reworded to define strict mode only. Both keep the meaning; A matches the option's words.
- **DS-2. What "three, any two sign" covers.** The card said "a thief with one can do nothing". The research design (`backend-key-vouching.md` §3.1 step 6) lets the primary key alone sign the medium-term key, so a stolen primary could pose as the backend until clients see a rotation. *A (recommended):* any two of three sign both medium-term keys and root changes, as the card described; cost: two keys (two people or trips) a few times a year. *B:* two of three only for root changes; the primary signs medium-term keys alone; cheaper, but a single stolen key can impersonate for a while. D-040 is written as A.
- **DS-3. When the stronger key-custody options ship.** "Which stronger options should ship first?" was answered with the security chip and the Zaru app, but no milestone or size was asked, and the Zaru app reverses HAG-13 "no new component". *A (recommended):* security-chip mode in M3; the Zaru app after M4, once a research note sizes it and answers your note ("How does a separate Zaru app work ... is this secure and useful?"). *B:* both in M3, adding an app and store releases to the MVP. *C:* both after M3. E3.7 and E3.8 carry no milestone until you answer.
- **DS-4. What the vault fingerprint is.** The card described "one short number summing up all of a user's records", chosen by the developer. The research design (D7) is one root over the *whole* vault per epoch, which logs nothing per user. A per-user number in a public log would show how often some account changes, and a vault-wide root cannot be switched on per app. *A (recommended):* the vault-wide root (D7); the developer chooses whether its clients require write receipts and check it. *B:* a per-user fingerprint, with its own unlinkability design in E0.9. E4.5 is written to need this answer.
- **DS-5. SLH-DSA-only witnesses at M4.** Few or no witnesses support SLH-DSA today, so M4 may need Zaru to recruit or fund them, which costs money (stop condition 6) and makes them less independent. *A (recommended):* agents draft an H10 pack asking existing witness operators to add SLH-DSA, with a reference witness they can run; any funding comes to you separately. *B:* plan for Zaru-funded witnesses now. *C:* accept that M4 may slip until witnesses exist.
- **DS-6. D-003 (4) wording.** Your HAG-63 answer was "seems to be a developer optional feature, so both are good". The branch reads it as: the default lets an app read its own users' keys and data in that app, stated as limit (4), with stronger custody as developer options (D-046). Approve the wording as proposed, or reword it.

## 6. Threat note

What an attacker could do with this change: use the proposed rows as if binding, for example cite D-037 to excuse a secrecy loss, or D-040 to claim strict mode is fully specified. Why they can't: every proposed row sits under a heading that says it is not binding until approved, `architecture.md` marks each such passage *(proposed D-0xx)* and says `decisions.md` wins until approval, and D-037 itself says availability only, never secrecy. No primitive is added; SLH-DSA, SHAKE256, AES-256-GCM-SIV and the D-007 pair are the only ones named. No security promise is lowered; the stated limits (host app, recorded channel traffic, window W) were each shown to the owner on the card before the answer.
