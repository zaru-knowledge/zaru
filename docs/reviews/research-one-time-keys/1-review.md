VERDICT: PASS. No blockers. Reviewed docs/research/one-time-keys.md at 08519fb (one file, 203 lines). Light review (rule M9). The 4 should-fix items and 2 notes below are fixed in the note in the same branch.

CONFIRMED (read first-hand, 2026-12-09)
- Zcash protocol spec, `protocol/protocol.tex` at 12f2f0ef2d99 (fetched from raw GitHub):
  - No key rotation: "rotat" occurs 0 times in the file.
  - Z-a: "an ephemeral JoinSplitSig key pair is generated for each transaction" (line ~7205).
  - Z-b: "For each Spend description or Action description, the signer chooses a fresh spend authorization randomizer" (line 7702); "To ensure that the validating key cannot be linked" (7679); "so that it cannot be replayed in other transactions" (7684).
  - Z-c: "each Sapling... output note is encrypted by a fresh ephemeral public key" (8659).
  - Z-d: "does not increase the cost of scanning" (3695); unlinkability "depends on the Decisional Diffie–Hellman Problem" (17595).
  - Z-e: Orchard nullifier "aims to provide defence in depth"; unique values "without any cryptographic assumption" (16046–16053).
- ZIP 212: Status Final; purpose "to avoid an assumption on zk-SNARK soundness for preventing diversified address linkability"; `esk` and `rcm` from `PRF^expand_rseed`.
- ZIP 2005: Status Final; "via quantum computers or otherwise ... would be able to steal or forge funds"; "does not by itself make the protocol secure against quantum adversaries".
- Zaru docs on main a381b6b: [A:51], [A:81] to [A:83], [A:86], [A:126], [A:128], [A:130], [A:154], [A:186], [A:187] say what the note claims. `k_data` is one 256-bit root for collection keys, record keys and addresses [A:82]; per-app `P = SHAKE256("sub" ‖ k_id ‖ app_id)` [A:81]; delete preimage links only that record [A:130]; kit encodes `k_id` and `k_data` (D-015, [A:86]). ADR-0047 line 35: own `k_id` and `k_data` per app. ADR-0071: key-destruction level exists, burst-link warning (line 22), marker-only option text "a future key leak opens deleted records" (line 42). ADR-0033: `k_data` rotates after compromise, `k_id` never. Threat model T-5, T-6 as cited. All 13 ADR links resolve.
- Owner quote checked against tasks.json HAG-65 humanQA "a".

RECOMMENDATIONS C1, C2, C5
- Primitives: only SHAKE256, AES-256-GCM-SIV, the D-007 pair and fresh randomness. No number theory (D-004).
- No conflict with decisions.md or the ADRs: C2 specifies the rotation [A:82] and ADR-0033 already name; keeps `k_id` fixed (ADR-0033, D-003 (3)); distribution not on the KEM alone matches D-009 as read in ADR-0057. C1 is the mechanism for ADR-0071's key-destruction level and adds nothing new to the D-013 append-only conflict already queued (E0.6-26). C5 is post-MVP and correctly says E6.5 needs its own rule beside D-009. The D-015 kit tension is raised as Q1, not decided. The note proposes no change to binding docs.

SHOULD-FIX (fixed)
1. Line 7: the "word for word" owner quote dropped the opening "Note: I believe". Now exact, with the chosen option it was attached to.
2. Line 51 (§2, Z-b row) gave Zcash's reason for re-randomised keys as "hardware wallets that cannot prove". That contradicts the note's own Z-b table row (the spec's reason is unlinkability) and was not sourced. Reworded; the proof/signature split reason is marked UNVERIFIED.
3. ADR-0047 gives each app install its own `k_data` and kit. The note never said so, which matters for C2 and Q1: a re-key and a kit reprint are per app. Added to §3 and to plain Q1.
4. Plain Q2, option A, said slow migration means "the server cannot tell the records belong together". Spreading lowers the burst-link risk (ADR-0071), it does not remove it. Softened.

NOTES (fixed)
- C1 shape (b), the SHAKE256 key tree: added that it must follow a published construction with consultant review, not be invented here (CLAUDE.md, never hand-roll).
- C1 attributed the ADR-0071 quote to "the card"; it is the option text recorded in ADR-0071. Re-attributed.

OWNER QUESTIONS
Fair and plain. Each plain option states its cost; recommendations are given with reasons; Q1 option B is stated bluntly ("protects nothing") but correctly, since the device holds what the kit holds. Q3 cross-references the HAG-49 delete-level answer correctly.

NOT CHECKED
- ZIPs 32, 316, 320 and the rest of ZIP 2005; spec sections other than the quoted lines.
- Whether a puncturable SHAKE256 tree or a wrap record is the better C1 shape (for the consultants).
- Agent-week estimates (marked as estimates).
