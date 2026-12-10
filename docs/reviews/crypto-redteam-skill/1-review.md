# Review 1 (second review): crypto red-team skill (PR #11, card HAG-82)

Review by worker-zaru-skill-review (temp), 2026-12-10, on `crypto-redteam-skill` at tip `2e46c4c`. Diff `b9f8e79..2e46c4c`: five new files under `.claude/skills/crypto-redteam/` (`SKILL.md` and `references/checklist.md`, `formal-models.md`, `findings.md`, `sources.md`). The path is protected by default (`.github/protected-paths`, rule M8 (b): a folder named `.claude`), so the heavy review applies.

Brief from god: check that every cited source exists and says what is claimed (at least 15 opened first-hand), that checklist items match the Zaru docs (D-rows, ADRs), that nothing weakens `CLAUDE.md`, the review policy or the security floor, that the triggers are sensible, and that no licensed text is copied. Read against: `CLAUDE.md`, `docs/decisions.md` (D-001 to D-047 at the tip), `docs/architecture.md`, `docs/threat-model.md`, `docs/implementation-plan.md`, `docs/owner-queue.md`, ADR-0045, 0048, 0061, 0072, 0079, `docs/research/backend-key-vouching.md`, the owner's answer on hive card HAG-82 (read from the hive tasks.json humanQA field, not from a paraphrase), and PR #10 (D-048, head fetched as `refs/pull/10/head`).

## Verdict: PASS

No finding blocks the merge. Five non-blocking notes follow (N1 to N5); each is a one-line wording fix the author may take in this PR or later.

## 1. Sources opened first-hand (30 of the 55 tags in `sources.md`, plus the two outside skill repositories)

Each was fetched from the publisher (NIST, RFC Editor, IACR ePrint, Crossref metadata, GitHub API) and compared with the citation and with every section number the skill quotes. No request carried the project name, its domain or the owner's details.

| Tag | Checked | Result |
|---|---|---|
| [FIPS203] | §3.3 (approved RBG, "Destruction of intermediate values"), §6.3 Internal Decapsulation, §7.2 "(Modulus check)", §7.3 "(Hash check)", §8 Table 2 parameter sets | Matches `checklist.md:23,37-43,50-52,203-204` |
| [FIPS205] | §9.2 (`opt_rand`; PK.seed for the deterministic variant), §10.2 (context string, max 255 bytes), §10.2.1 / §10.2.2 pure and HashSLH-DSA, §11 ("may be used to sign up to 2^64 messages"), §3.1 intermediate values | Matches `checklist.md:24,147-157,204-205` |
| [FIPS202] | Appendix A.1, Table 4 security strengths | Matches `checklist.md:111` |
| [SP800-185] | §2.3 Other Internal Functions (2.3.1 integer encoding, 2.3.2 string encoding), TupleHash | Matches `checklist.md:89-91` |
| [NIST-CFP] | 2016 call: "the categories given in section 4.A.5" | Matches `checklist.md:27-28` |
| [RFC8452] | §6 AEADs (K_LEN 32, P_MAX 2^36, A_MAX 2^36, N_MIN = N_MAX = 12 bytes); §9 ("the only security loss is that identical plaintexts will produce identical ciphertexts") | Matches `checklist.md:123-130` |
| [RFC9180] | §5.2 Encryption and Decryption (sequence number); §7.1 KEM identifiers (DHKEM entries); AuthEncap/AuthDecap optional, "some KEMs may not support" them | Matches `checklist.md:14-15,344-347` |
| [RFC9162] | §2.1.1 leaf `HASH(0x00 ‖ d)` and node `HASH(0x01 ‖ …)`; §2.1.4 consistency proofs | Matches `checklist.md:115,303` |
| [RFC9106] | §4 Parameter Choice | Matches `checklist.md:338` |
| [RFC7696] | §2 Algorithm Agility Guidelines, §3 Cryptographic Algorithm Specifications | Matches `checklist.md:227` |
| [RFC9458] | Title, January 2024 | Matches `sources.md:44` |
| [SCHMIEG24] | ePrint 2024/523, exact title, author | Matches |
| [CDM24] | ePrint 2023/1933 and ACM CCS 2024 proceedings; authors | Matches |
| [XWING] | ePrint 2024/039; IACR Communications in Cryptology 2024; seven authors | Matches |
| [KYBERSLASH] | ePrint 2024/1049, published TCHES 2025; Bernstein et al. | Matches |
| [DMWG23] | ePrint 2023/691; Dao, Miller, Wright, Grubbs | Matches |
| [ETHSTARK] | ePrint 2021/582, "ethSTARK Documentation" | Matches |
| [HABOCK22] | ePrint 2022/1216; Haböck | Matches |
| [GKPM18] | ePrint 2018/674; Genêt, Kannwischer, Pelletier, McLauchlan | Matches |
| [LGR21] | ePrint 2020/1491; Len, Grubbs, Ristenpart | Matches |
| [CMP18] | LNCS 2018; Castelnovi, Martinelli, Prest | Matches |
| [DGRW18] | LNCS 2018; Dodis, Grubbs, Ristenpart, Woodage | Matches |
| [IS17] | IACR ToSC 2017; Iwata, Seurin | Matches |
| [HERTZBLEED] | Six authors match; Crossref lists the 2023 IEEE Micro version, the skill cites the original USENIX Security 2022 paper | Matches |
| [BBFGKZ16] | IEEE S&P 2016; six authors | Matches |
| [BCIKS20] | FOCS 2020; five authors | Matches |
| [BBFGS19] | LNCS (PQCrypto) 2019; five authors | Matches |
| [MCBITS] | LNCS (CHES) 2013; Bernstein, Chou, Schwabe | Matches |
| [DUDECT] | DATE 2017; Reparaz, Balasch, Verbauwhede | Matches |
| [TLS13-TAMARIN] | ACM CCS 2017; five authors | Matches |
| Outside skills | GitHub API: `trailofbits/skills` licence CC-BY-SA-4.0, plugins `constant-time-analysis` and `zeroize-audit` exist; `hardenedlinux/crypto-protocol-review` licence AGPL-3.0 | Matches `SKILL.md:118-124` |

Not checked (not looked up in this review, or the lookup failed): GHP18, CMS19, CHALIASOS24, BHT18, VAUDENAY05, SYTA16, CONIKS, LOGJAM, SMACK, PQXDH24, LOWE97, BAF08, BDS15, CLANGOVER, SP800-227, SP800-90A/B/C, MCE-SPEC, C2SP-TLOG, the tool manuals and the mobile documentation (APPLE-ACL, ANDROID-KS, MASTG). `sources.md:5-7` already tells every reader to open each source before relying on it, and `findings.md:50-52` requires "not checked" next to any unread number, so an unchecked entry cannot become a quoted bound without being read.

## 2. Zaru docs: every D-row, ADR and plan reference

All match the tip:

- D-004, D-005 (512-bit, with the open conflict as `architecture.md:43` itself states it), D-006 (proven ≥128 bits), D-007 (both secrets *and* both ciphertexts; mceliece6960119 or 6688128), D-008, D-009, D-010, D-011 (`biometryCurrentSet`, Keystore AES via `CryptoObject`), D-015, D-019, D-024 (three agents), D-028, D-029 (authority order, `SKILL.md:27-29` = `CLAUDE.md` "Read first"), D-036, D-037 (W 15 minutes, ceiling 24 hours), D-040 (three offline masters, any two sign; no trust on first use), D-041 (HAG-65 Q2 "Always both"), D-042, D-043, D-044, D-045, D-046 (chip runs only AES and HMAC; `k_id` unsealed in process).
- ADR-0040, 0045, 0046, 0048, 0057, 0060, 0061, 0064, 0072, 0076, 0077 and 0079 (KEM pins wait on H4-2; "Terms" names dudect, ctgrind, cargo-checkct) exist and say what is cited.
- Architecture headings and labels: "Cryptographic baseline", "Banned", "Crypto agility", "Keys on the device", "Pairing a second device", "What each component learns", Sign-in step 4 (backend stores `N`), labels "sub", "nf", "leaf", "addr", "rev".
- Threat model §5 actors (§5.5 stolen device, §5.6 malicious client), §6 G1 to G5, L2, L3; F-09 exists.
- Plan rows E0.9 ★, E1.5, E2.3 ★, E4.2 ★, E8.8 ★, E10.1 ★, E12.3 ★, E13.1 to E13.5, E14.1 ★, E14.3 exist with the content cited. `research/backend-key-vouching.md` §4 holds the "no per-handshake signature" gate (`checklist.md:163-165`).
- Off-list items in `checklist.md:17-20` agree with the docs. HMAC-SHA-256 as a hardware KDF already awaits an owner ruling (`research/host-app-trust.md:40`), so flagging it as off-list is right.
- The HAG-82 quote at `SKILL.md:20-22` matches the humanQA answer word for word (only the paragraph break is folded), answered 2026-12-10T02:22Z. It agrees with D-048 in PR #10.

## 3. Floor, review policy and `CLAUDE.md`

Nothing weakens them. The skill:

- refuses to be called consultant sign-off until `CLAUDE.md` and D-023 change through their own PR (`SKILL.md:23-26`);
- keeps "never assume" (`SKILL.md:56-57`), "no weaker developer option" (`SKILL.md:48-51`, `findings.md:62-63`), "no outside contact and no project name in queries" (`SKILL.md:52-54`, `sources.md:9-11`), and "no secrets or local paths" (`SKILL.md:55`);
- makes a reproducible break block the merge and become a regression test (`SKILL.md:79-81`, `findings.md:31-33`), and a weakness block until answered (`findings.md:34-36`);
- sends new tools (Tamarin, ProVerif) to the owner as a new dependency (`formal-models.md:10-12`);
- vendors no outside skill and explains why in licence terms (`SKILL.md:112-124`).

## 4. Licensed text

An 8-word shingle comparison of the five files against the Trail of Bits `constant-time-analysis` SKILL.md and `references/compiled.md`, `zeroize-audit` README, `constant-time-testing` SKILL.md, and the hardenedlinux SKILL.md and README found **0** shared 8-word runs. Against the RFC and NIST texts above, the only shared runs are document titles in `sources.md`. No path, account name or email found in the five files.

## 5. Notes (non-blocking)

- **N1. `SKILL.md:10-11` is looser than `CLAUDE.md:46`.** "Do not read the implementer's notes before you have written your own attack list" implies the notes may be read afterwards. `CLAUDE.md` asks for ★ red-team briefs "written without the implementer's notes", and `SKILL.md:89` says to give agents "the code and spec, not the implementer's notes". Suggest: "Do not read the implementer's notes. For a ★ task you are given the code and spec only (CLAUDE.md merge policy)." `findings.md:64` (notes never count as evidence) already limits the harm.
- **N2. `SKILL.md:23-26` will go stale when PR #10 merges.** Once D-048 is in the table and `CLAUDE.md:47` names this skill, "consultant sign-off stays written there" is no longer true. Whichever PR merges second should change the paragraph to cite D-048 and keep the rule that a review made with this skill is not by itself the full D-048 check (items 1, 3 and 4 remain).
- **N3. `checklist.md:57`, "(ADR-0079 covers aarch64 and x86_64 only)".** This is true of ADR-0079's shipped-graph list (`adr/0079…:60`), but ADR-0079 also resolved the graph for `armv7-linux-androideabi` and `wasm32-unknown-unknown` (`:21`), and the web SDK follows at M4. Suggest: "check every target the build ships (ADR-0079's shipped graph lists aarch64 and x86_64; armv7 Android and wasm32 were resolved too)", so a reviewer does not skip a target.
- **N4. `checklist.md:270-272` calls "across apps too" the owner's direction.** ADR-0045 records the owner's words ("do what ZCash does … Otherwise, go with the option that is always the most secure from all ends"). The statement "the verifier cannot force two nullifiers to match" comes from the question and from the ADR's "How it is applied (agent reading, not owner words)". Suggest: "the direction ADR-0045 records for E0.9".
- **N5. Trigger word "red team" (`SKILL.md:3`) is broad.** It will also load the skill for non-crypto red teams (CI, docs sync). That costs tokens but changes no rule. Optionally narrow it to "crypto red team" and keep the primitive names, which are specific.

## Findings

None blocking. Notes: N1, N2, N3, N4, N5.
