# Docs sync 2: change record

- **Branch:** `docs-sync-2`, from `main` `453d641` (the rewritten history). Not pushed, not merged.
- **Task:** hive work `zaru-docs-sync-2`: (1) redo the six HAG-77 answers, which docs sync 1 applied after its check had started and which therefore did not merge; (2) sync `CLAUDE.md`, `docs/product.md` and `docs/threat-model.md` with the owner's answers; (3) re-sync ADR-0030 to ADR-0037 to `architecture.md`, leaving them Proposed; (4) add to `CLAUDE.md` that merges go through a pull request on GitHub, never a direct push.
- **Source of truth:** the `q`, `a` and `chosen` fields of hive cards HAG-51 to HAG-77 in the hive `tasks.json`. Every quoted owner answer added by this branch was checked by script against those fields; all match.
- **Binding status:** nothing here approves a row of `decisions.md`. Text that rests on a proposed row cites it as *(proposed D-0xx)*. ADR-0030 to ADR-0037 stay Proposed.
- **Review class:** every file touched is a protected path, so the branch needs the second review and the red team.

## 1. The six HAG-77 answers (ported by content)

The two commits were replayed from patches of the docs sync 1 commits (old ids `4e6f4d1` and `5975688`, never merged); both applied without conflict, because `main` holds the same files as docs sync 1 fix 1. Each answer is mapped to the lines it changed in [../docs-sync-1/3-ds-answers.md](../docs-sync-1/3-ds-answers.md); the line numbers there hold on this branch.

| Answer (word for word) | Main places |
|---|---|
| DS-1: "Move it to a new decision D-034" | `decisions.md` D-012 and D-034 source columns |
| DS-2: "Any two sign the middle key and master-key changes" | `decisions.md` D-040; `architecture.md:135`; plan definition of done, E0.9, E5.9; owner-queue E0.6-35 |
| DS-3: "Chip mode in M3; Zaru app after M4, once research sizes it and answers your questions about it" | plan E3.7 (M3, 2–3 agent-weeks, an agent estimate) and E3.8 (after M4, unsized); `architecture.md:84`; D-046 source |
| DS-4: "One combined number; developer chooses whether apps check it" | plan E4.5; `architecture.md:176`; D-019 source |
| DS-5: "Wait until M4 is near" | `architecture.md:205`; plan E4.3 and the witness risk row |
| DS-6: "Correct" | D-003 limit (4) and D-046 source columns; owner-queue E0.6-34 |

The same answers also show in the new text below wherever it touches those points.

## 2. `CLAUDE.md`

| Answer or rule | Lines |
|---|---|
| D-029, approved on HAG-51: the threat model is read after `architecture.md` and never outranks it | 9 |
| How a proposed `decisions.md` row binds (stop condition 10 where a doc and the table differ) | 14 |
| HAG-68, "No elliptic-curve signatures in Zaru at all. We must be quantum secure." (ADR-0076); HAG-67 Q1 (PLAN-3) drops the ES256 compat token; ADR-0046 (no hardware P-256) | 18 |
| HAG-67 Q2: SLH-DSA as the one signature, ML-DSA-87 removed from the primitive list (proposed D-008); swappable-algorithm rule (proposed D-044) | 19 |
| HAG-67 Q6 (PLAN-8) security floor (proposed D-045, D-036) | 25 |
| Strict mode the only mode (proposed D-034; HAG-77 DS-1) | 26 |
| HAG-76 note, "Ensure code and files committed are always secure from hereon out." | 27 |
| God's item (4): pull requests only; `main` is protected (HAG-76: the repo went public so GitHub enforces it) | 39 |

## 3. `docs/product.md`

| Answer | Lines |
|---|---|
| Docs-sync note and how proposed rows bind | 5 |
| HAG-67 Q1, "Drop compatibility mode for good": one mode, no OIDC tokens | 15, 19–23, 88, 91 |
| Developer choices, all at the floor: backend key listing (HAG-64, proposed D-040), key custody (HAG-63, HAG-77 DS-3 and DS-6, proposed D-046, D-003 (4)), window W (HAG-70, proposed D-037), delete levels (ADR-0071, HAG-75), out-of-band secret (HAG-65, proposed D-041), with an example | 25–33 |
| What Zaru sees in strict mode: no proof or nullifier (ADR-0041 wording, now proposed D-034) | 39 |
| Log contents: key-change marks, listed backend keys (HAG-70, HAG-64; proposed D-019) | 41 |
| ZK authorization in M3, app's own backend only (HAG-69, HAG-70, HAG-67 Q4; proposed D-043) | 43 |
| Web at M4 with signed bundles (HAG-67 Q3, HAG-51; proposed D-016, D-032) | 49, 106 |
| `ZaruMode.strict` has one value; E8.1 decides whether the parameter stays (flagged, not decided) | 65 |
| Witnesses sign with SLH-DSA, recruiting near M4 (HAG-64, HAG-77 DS-5); independent operators after M4 (HAG-70 Q5, proposed D-047) | 96 |
| D-030, approved on HAG-51, with ADR-0042 and ADR-0068: per-tenant meters withdrawn; E0.9 designs them | 99–101 |
| Risks: the host-app limit replaces the compat-misuse row; availability only (proposed D-037) | 126–127 |

## 4. `docs/threat-model.md`

The threat model records what the docs said; its `[A:n]` citations point at the earlier `architecture.md`. Rows that described compatibility mode or ML-DSA-87 are struck through and marked superseded rather than deleted, so findings and owner answers keep their history.

| Answer | Lines |
|---|---|
| Docs-sync note; `[A:n]` now cite `c53b4a0`, because `edb7400` no longer exists after the history rewrites (same `architecture.md` and `product.md` content, checked by `git diff`) | 5 |
| New section 1a: each answer, where it lives now, and the rows here it changes or qualifies | 35–51 |
| HAG-67 Q1 (compat dropped): terms, AS-8, AS-15, TB-9, S-2, S-8, S-11, B-5, section 6.7, the third non-goal, the compat residual-risk row | 33, 67, 102, 109, 132, 150, 156, 159, 195, 399, 498, 506, 519 |
| HAG-68 / ADR-0076: TLS is the only classical piece | 87 |
| HAG-67 Q2 and HAG-64: one signature row, ML-DSA-87 superseded | 78–79 |
| HAG-63, HAG-77 DS-6 ("Correct"), DS-3: TB-2 answered | 125 |
| HAG-70 (proposed D-037): S-13 narrowed; E0.6-37 answered with the three stated residual risks | 161 |
| ADR-0043 now in `architecture.md`; availability non-goal narrowed | 500, 506 |
| Web rows (ADR-0078) and the residual risks `architecture.md` added: host app, recorded channel traffic, freshness window, log time, colluding witnesses | 518–524 |

`docs/owner-queue.md:17` gets the same commit-id fix.

## 5. ADR-0030 to ADR-0037

Each Decision section is now the matching `architecture.md` section, copied by script so the two agree word for word (relative links adjusted for `docs/adr/`; fix 1 aligned the two lines that differed). ADR-0032 adds one framing line, "What each holds and learns:", between its two copied sections. Each record:

- stays **Proposed**; its status line says it records `architecture.md` as edited on 2026-12-09, and that text marked *(proposed D-0xx)* binds only once the owner approves that row;
- replaces its "Changed by" list with a "Folded in by the re-sync" line naming the answers now in the text;
- updates its Consequences: findings now answered, task ids (E2.7, E3.7, E3.8, E4.5, E5.9), and E5.2 and E5.4 out of scope.

What moves them to Accepted: the merge of this branch plus consultant review (ADR-0054); under proposed D-029 (addition), also `architecture.md` matching, which it now does. God accepts them after review.

ADR-0034 and ADR-0035 get new titles to match (no longer "the two flows"; withholding added), and `docs/adr/README.md` follows.

## 6. Checks

- Owner quotes: every quoted string added under `CLAUDE.md`, `product.md`, the threat model and the ADRs was checked against the card fields; all owner quotes match (the one other quoted string, "a valid user, within quota", is architecture text).
- `tools/spdx_headers.py`: passed.
- Local links in the changed files: all resolve.
- No absolute local paths in the changed files.
- `docs/reviews/docs-sync-1/3-ds-answers.md` loses the SPDX comment line that no other review file carries (a nit from docs sync 1).

## 7. Not done, and why

- **D-005 hash lengths:** unchanged; ADR-0072 leaves them to E0.9's table (owner-queue E0.6-26 (b)).
- **The `mode:` parameter in the quickstart:** left in place and flagged; the API freezes in E8.1.
- **Threat-model citations:** the `[A:n]` line citations were not renumbered to the new `architecture.md`; section 1a and the superseded marks carry the changes instead. A full re-cite would be a separate pass.
- **No new owner questions** came out of this pass.
