# Light review 1: docs/research/availability-rollback.md

2026-12-09 · Branch `research-availability-rollback`, reviewed at `4d4050c` · Light-review path (`docs/research/*.md`, rule M9) · Reviewer: independent agent (review temp)

## Verdict: **PASS** (no blocker; two should-fix items and one nit fixed in the note on this branch)

## What was checked first-hand

**Zaru docs (on `main` at `a381b6be5579`)**

| Claim in the note | Source | Result |
|---|---|---|
| Question and owner answer on HAG-70, word for word; other option "Yes: both are excused in the MVP" | hive `tasks.json`, HAG-70 humanQA[0] | Match. No option chosen; answer is free text, as the note says |
| D-019 lists the log's contents; per-account markers and a vault root are not on it | `decisions.md` D-019 | Correct: roots, revocation roots, server keys, policy list, release hashes. Q2 is a fair question |
| D-015 "the only backup in the MVP" | D-015 | Correct quote; whether it covers data archives is genuinely unsaid. Q4 fair |
| ADR-0056 wording "withheld, rolled back or lost"; E0.9 asked whether detection is cheap | ADR-0056 lines 15, 31–33 | Correct; ADR-0056 itself raises the secrecy gap |
| ADR-0057 reads D-009 as "never through a key exchange alone", pairing only | ADR-0057 lines 9–43 | Correct |
| ADR-0060: lockout by a key holder is named under OP-3 for E0.9 | ADR-0060 | Correct |
| ADR-0038: clients keep the last head, require consistency proofs | ADR-0038 | Correct, but see S-1 |
| ADR-0071: removal leaves a marker; a key-destruction re-write burst can link records | ADR-0071 lines 21–22 | Correct (card text) |
| D-008 SLH-DSA signs log heads; D-009 symmetric only; D-013 PIR and append-only writes; D-021 one operator | `decisions.md` | Correct |
| `[A:83]`, `[A:121]`, `[A:127–136]`, `[A:188]` | `architecture.md` | All lines say what the note says |

**Outside sources**

| Source | Result |
|---|---|
| [S1] SUNDR PDF at the cited URL | Quote found ("once a malicious server has forked the state of the file system, it can never again allow deceived users to see any evidence of each other's on-line activity") |
| [S6] TUF spec | Version 1.0.37, last modified 8 October 2026; both quotes found (§1.5.2 freeze attacks, §4.6 timestamp) |
| [S10] C2SP tlog-cosignature | Quote found in the opening paragraph |
| [S12] RFC 9420 §16.6 | Quote found |
| [S14] RFC 9162 | Quote found in §1, and the fix is left out of scope. The note's **UNVERIFIED** CT claim is now verified: §4 "An SCT is the log's promise to append to its Merkle Tree an entry for the accepted submission", within the Maximum Merge Delay. Note updated (nit N-1) |
| [S7] Juels–Kaliski PoR PDF | Could not extract the quoted sentence from the PDF here; not checked. The D11 argument (a targeted audit names the audited records) is reasoning that does not depend on the quote |

## Core argument

It holds. Every secrecy loss in the threat table runs through one act: uploading under an epoch, or trusting revocation state, that the device cannot show is current. D3 (upload only on a fresh signed head showing no newer epoch) plus D4 (every rotation leaves an unlinkable marker in the append-only log) plus D5 (accept a new `k_data` only if it matches the logged commitment and arrives by re-pairing; alarm on any unmatched or doubled marker) turn a hidden rotation into delayed uploads, that is, availability loss. A thief's own rotation becomes visible. The all-keys-thief limit is stated honestly.

## Findings

**S-1 (should-fix, fixed).** D4 said a rotation "cannot be hidden" because the log is "witnessed [ADR-0038]". Witnesses arrive at M4 (D-019, ADR-0038); until then clients cross-check heads through two endpoints Zaru runs. In M3 a malicious operator that singles out one device can show it a split view without recent markers. Unlinkable tags mean it must target the device first (as R-4), so the gap is narrow, but the "impossible beyond `W`" claim held only from M4. Fixed: a *Limit before M4* line in D4, the residual-risk bullet in §4, short answer 1, plain Q1 option A and technical Q1.

**S-2 (should-fix, fixed).** Plain Q1 option B said a server can keep a thief reading "until the user re-pairs every device", which implied option A needs no re-pairing. Under D5 in M3 (before D6) the other devices must also re-pair after any key change and hold writes locally until then. Added to plain Q1 option A and technical Q1 so the options compare fairly.

**N-1 (nit, fixed).** [S14] and D7's CT inclusion-promise claim, marked UNVERIFIED, is now checked against RFC 9162 §4.

## Fit with decisions and approved primitives

D1, D2, D3, D4, D5 and D8(a) use only SHAKE256, AES-256-GCM-SIV, SLH-DSA-signed heads and hash-based Merkle structures (D-005, D-008, D-009, D-011). No number theory, no new primitive, no new dependency. The one conflict, D4 putting markers outside D-019's listed log contents, is raised as owner question Q2 rather than assumed; D8(b) export versus D-015 is Q4. Nothing contradicts an accepted ADR. The note decides nothing and edits no decision, ADR or plan row.

## Owner questions

They are fair, plain and answerable in one reply, each with a recommendation and its cost. After S-2 the Q1 options compare like for like.
