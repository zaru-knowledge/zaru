# E1.4 finalize: renames and owner answers

- **Task:** E1.4, PR #9, branch `e1.4-aead-kdf-pad` (base tip `db183b1`).
- **Merged:** `origin/main` at `438573f` (the secret-scan rules of #12), no conflicts.
- **Scope:** pure renames, owner answers recorded, comments updated. No code behaviour changes.

## Renames (vector-name rule of the secret scan)

| Before | After |
|---|---|
| `core/zaru/tests/vectors/nist-cavp/SHAKE256ShortMsg.rsp` | `core/zaru/tests/vectors/nist-cavp/shake256shortmsg.rsp` |
| `core/zaru/tests/vectors/nist-cavp/SHAKE256LongMsg.rsp` | `core/zaru/tests/vectors/nist-cavp/shake256longmsg.rsp` |
| `core/zaru/tests/vectors/nist-cavp/SHAKE256VariableOut.rsp` | `core/zaru/tests/vectors/nist-cavp/shake256variableout.rsp` |
| `core/zaru/tests/vectors/nist-cavp/SHAKE256Monte.rsp` | `core/zaru/tests/vectors/nist-cavp/shake256monte.rsp` |
| `core/zaru/tests/vectors/README.md` | `core/zaru/tests/VECTORS.md` |

File contents are unchanged (git records 100% renames for the four `.rsp` files; the SHA-256 values in `VECTORS.md` still hold). References fixed: `core/zaru/tests/shake_vectors.rs` (module doc and four paths), `core/zaru/tests/VECTORS.md` (paths now start with `vectors/`, plus a line saying the names are lower-cased from NIST's), `core/README.md`. Old names left on purpose: review reports under `docs/reviews/` (history) and `tools/test_pre_commit.py` (uses the old names as examples the rule must refuse).

## Owner answers recorded (card HAG-81, 2026-12-10)

Source for every answer: hive card HAG-81, `humanQA`, quoted word for word.

| Entry | Card question (asked / answered, UTC) | Answer | Recorded in |
|---|---|---|---|
| E1.4-1 padding: powers of two from 4,096 bytes, length in front | "Approve three small technical defaults…", item 1 (02:28:15.229Z / 05:26:57.765Z) | "Approve all three" | `docs/owner-queue.md` Answered; `zaru::pad` doc |
| E1.4-2 length-tagged KDF inputs | same card question, item 2 | "Approve all three" | owner queue; `zaru::kdf` doc |
| E1.4-3 wiping in `aes` and `polyval` | same card question, item 3 | "Approve all three" | owner queue; ADR-0079 table and "E1.4 follow-up"; `core/zaru/Cargo.toml` comment |
| E1.4-5 interim Argon2id bounds, and `libc 0.2.191` via `cpufeatures` | "Approve temporary limits for password hashing, and one extra library…" (02:55:22.886Z / 05:23:08.909Z) | "Approve both" | owner queue (E1.4-5, and E1.4-3's addition); ADR-0079 "Argon2id", graph, "E1.4 follow-up"; `zaru::kdf` comments |
| E1.4-4 key commitment ("key fingerprint") | "Should every stored record carry a short "key fingerprint"…" (02:55:22.886Z / 05:23:39.202Z) | "Add the key fingerprint" | owner queue; new row **D-049** in `docs/decisions.md`; `zaru::aead` doc |

"Agent default" markers on the approved Argon2id bounds (`core/zaru/src/kdf.rs`) now read "interim bound approved by the owner". The "pending the owner's answer" notes in `pad.rs` and `kdf.rs` and the "listed for owner approval" note in `Cargo.toml` are replaced by the answers.

## History and the secret scan: PR #17 replaces #9

The secret scan checks every commit from the base to the head, and every commit of PR #9 (and a merge of `main` into it) adds the upper-case `.rsp` names and `vectors/README.md`. Running `tools/git-hooks/pre-commit --range origin/main <tip>` on the finished branch failed on those old commits (11 commits checked, all the findings file-name findings), and the pre-push hook refuses the same commits. A rename on top cannot fix that, and the brief forbids a force push. So the finished tree (`688ea77`, local only, never pushed) is one commit on `main` in the new branch `e1.4-aead-kdf-pad-2` (PR #17), with the same tree; the commit message lists the squashed commits. The same range check on it: 1 commit, clean. `e1.4-aead-kdf-pad` and PR #9 are left as they were (tip `db183b1`); close #9 when #17 merges.

## Points for the integrator

- **D-049, not D-048.** The next free number on `main` is D-048, but open PR #10 (`consultants-replaced`) already uses D-048. The row says it is an owner answer; the words beyond "Add the key fingerprint" and its option detail (own KDF label, constant-time check before decrypting) come from the entry's recommended option and are marked as agent-written in the row.
- **E1.4-2's sub-question stays open.** The domain-separation sub-question (label registry, fixed KDF prefix, binding the algorithm id) was added after the card was asked and was not on it, so "Approve all three" does not answer it. It is split into an open entry, "E1.4-2 (sub-question)". It blocks E0.9 and the E1.8 vectors, not this merge.
- **E1.4-5 wording.** The card named 64 MiB, 3 passes, 2 GiB and 16 passes; the salt (16 B), output (32 B) and lanes (1 to 16) come from the entry. Reading "Approve both" as covering the entry's full list is marked as an agent reading in the queue and ADR-0079.

## Checks run locally

`cargo test` in `core/` (all suites pass, including the four CAVP tests on the renamed files), `cargo fmt --check`, and the commit-msg, pre-commit and pre-push hooks from `main` (gitleaks 8.30.1) on every commit.
