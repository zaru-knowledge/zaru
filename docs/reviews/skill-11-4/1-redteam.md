# Crypto red-team skill, checklist 11.4 (PR #21): red team 1

- **Change:** PR #21, branch `skill-11-4`, tip `5d3824e`, base `main`
  `d4aa87f`. Files: `.claude/skills/crypto-redteam/references/checklist.md`
  (item 11.4, lines 317-323), `docs/implementation-plan.md:97` (E1.2 marker),
  `docs/reviews/skill-hqc/0-change.md:32-39` (follow-up rows). Line numbers
  below are at `5d3824e`.
- **Task:** skill change, so the ★ gates apply (CLAUDE.md merge policy,
  HAG-82). This is one red-team brief.
- **Brief (from the dispatch):** can the new 11.4 wording let a flawed
  implementation pass a future crypto red team that uses the skill? For
  example a beta build that reaches production users, an unmarked
  ML-KEM-only id, a production build that accepts the test id, a downgrade
  from hybrid to the test id during negotiation. Each gap is a finding.
- **Method:** attack list written from the diff, `docs/decisions.md` D-007
  and the plan first; `0-change.md` read only after the findings. The owner's
  HAG-18 question and answer were read from the hive card itself (`q`, `a`,
  `chosen`, option text), not from any summary.
- **Covered:** the whole diff; checklist 11.1-11.4 as they bear on a
  single-KEM test id; `findings.md` verdict rules; D-007, D-041, D-044;
  plan M2, E1.2, E1.5, E8.10, E14.2.
- **Not covered (outside the brief):** every other checklist section; this
  change does not touch them.
- **Tools:** git, grep. No code exists yet for E1.2 or E1.5, so every test
  below is a hypothetical implementation checked against the text.

## 1. Test: 11.4 at `5d3824e` against flawed implementations

"Caught" means 11.4 (or 11.1-11.3) names the flaw; "partial" means a reader
could flag it but the wording also lets a reader excuse it; "missed" means no
item asks the question.

| # | Flawed implementation | What a reviewer following 11.4 does | Result |
|---|---|---|---|
| F1 | Hosted beta (plan M2, `implementation-plan.md:43`, production signing keys in custody) serves real developers' end users over the ML-KEM-only test id | 11.4 allows "a development or beta build" and only calls it a finding when "a production release" accepts it | Missed (RT-1) |
| F2 | Published `zaru_flutter` `1.0.0-beta` (E8.10, `implementation-plan.md:195`) carries the test id | First sentence: "a test configuration that can reach a release" is a finding; new sentence: a beta build is allowed. Both readings are open | Partial (RT-1, RT-2) |
| F3 | Production OHTTP gateway or vault server accepts the test id from any client | Trigger is "a production release can accept it"; a gateway is a deployment, not a release. The last clause "production must refuse it" helps but sets no test | Partial (RT-3) |
| F4 | Dev build uses ML-KEM-1024 alone under the hybrid id number, or under a generic "kem" id | 11.4 says a clearly marked build is allowed; it never says an unmarked one is a finding, or what "marked" means | Partial (RT-4) |
| F5 | Beta client offers hybrid and test id; a network attacker strips the hybrid offer and the session runs on ML-KEM alone | 11.3 asks about forcing "one family only", but 11.4 now says the test id "is not a finding by itself" in a beta build | Partial (RT-5) |
| F6 | Beta policy list that lists the test id is signed with the production SLH-DSA key (M2 has production keys); production clients accept any validly signed list | 11.4 asks about "the policy list" but not whether production refusal is independent of the list, or which key signs a beta list | Missed (RT-6) |
| F7 | After FIPS 207 is final, beta builds keep the test id | 11.4 grants the allowance "until FIPS 207 is final" but does not tell the reviewer to check the standard's status, or say the test id is a finding afterwards | Partial (RT-7) |
| F8 | Production refusal exists only as an argument in a design note, with no negative test | Nothing in 11.4 asks for an executable check | Partial (RT-8, note) |
| F9 | Test-id KDF shares the hybrid label, or an ML-KEM key pair made under the test id is reused under the hybrid id | 11.4 silent; 4.1 covers the hybrid combiner only | Missed (RT-9, note) |

## 2. Findings

### RT-1: "beta build" is not bounded, so a beta that reaches real users passes 11.4

- Severity: unspecified
- Where: `.claude/skills/crypto-redteam/references/checklist.md:320-323` at
  `5d3824e`; D-007; `docs/implementation-plan.md:43` (M2 "hosted beta ...
  with production signing keys in custody"), `:195` (E8.10 deliverable
  "Published 1.0.0-beta"), `:263` (E14.2 "dev and beta may use ML-KEM-1024
  alone").
- Guarantee at stake: D-007 ("nothing ships with only one key exchange";
  "production refuses it"), D-041 stated limit (channel traffic confidential
  while at least one of ML-KEM-1024 and HQC-5 holds).
- Attacker: a harvest-now-decrypt-later adversary (threat-model §5 network
  observer) recording beta traffic, plus any future break of ML-KEM alone.
- Attack: 1. Ship the M2 hosted beta, or the pub.dev `1.0.0-beta`, before
  FIPS 207 is final, using the test id. 2. Real end users enroll and write
  vault data through it. 3. A reviewer applies 11.4: the build is "beta",
  "clearly marked", production gateways are not involved, so 11.4 records no
  finding. 4. The recorded traffic rests on ML-KEM alone.
- Result: real users' traffic and keys are protected by one KEM family,
  which D-041 and "nothing ships with only one key exchange" exclude for
  anything that ships.
- Evidence: argument only (no code yet).
- Sources: D-007 row; HAG-18 card. The question the owner answered said:
  "Either way, real releases would refuse to run with only one key
  exchange." The answer was "Yes, test builds only", option detail "dev/beta
  use ML-KEM alone, clearly marked; production refuses it"
  (2026-12-10T07:32:27Z). Neither D-007 nor the plan says whether the M2
  hosted beta or a published `1.0.0-beta` is a "test build" or a "real
  release".
- Closed by: the owner's written answer (D-028; stop condition 1), recorded
  in the docs, then a re-check of 11.4 by a red-team agent at the fix commit.
- Fix options: (a) ask the owner whether a build that reaches people outside
  the team (pub.dev, app stores, the M2 hosted beta, anything using
  production signing keys) counts as production for D-007; (b) until the
  owner answers, 11.4 tells the reviewer to mark such a build *unspecified*,
  never "allowed". Both keep every guarantee. Recommended: (a) with (b) as
  the interim wording.
- Not covered: whether M2 is expected before FIPS 207 is final (the plan
  gives no date).

### RT-2: 11.4 contradicts itself on "release"

- Severity: weakness
- Where: `checklist.md:319-320` ("a test configuration that can reach a
  release") against `:321-323` ("a development or beta build ... is allowed").
- Guarantee at stake: D-007.
- Attacker: an implementer (or a reviewer) choosing the lenient reading.
- Attack: a published beta is a release. Sentence one makes the test id in
  it a finding; sentence three makes it allowed. The reviewer picks either.
- Result: the same implementation passes or fails depending on the reader;
  the verdict is not reproducible, which `findings.md` requires.
- Evidence: the text.
- Closed by: re-check by a red-team agent at the fix commit.
- Fix options: one trigger word, defined: "production" as D-007 uses it, with
  RT-1's boundary once the owner settles it.

### RT-3: "a production release" is narrower than D-007's "production refuses it"

- Severity: weakness
- Where: `checklist.md:320-321`; D-007; plan E1.5 (`implementation-plan.md:100`:
  "production clients and servers refuse it").
- Guarantee at stake: D-007; D-044 downgrade rejection.
- Attacker: anyone who can reach a production endpoint with a dev or
  modified client.
- Attack: a production gateway, vault server or relay accepts the test id.
  It is not "a release", so the trigger sentence does not name it.
- Result: production traffic on one KEM family.
- Evidence: the text.
- Closed by: re-check by a red-team agent at the fix commit.
- Fix options: name every party: "any production client, server, gateway or
  relay, or any policy list production trusts, that accepts a single-KEM id
  is a finding".

### RT-4: an unmarked single-KEM id is not called a finding, and "clearly marked" has no test

- Severity: weakness
- Where: `checklist.md:321-323`; checklist 11.1 (`:301-303`).
- Guarantee at stake: D-007 ("clearly marked"), D-044 (one algorithm per id).
- Attacker: implementer error, or a peer that cannot tell what it negotiated.
- Attack: ML-KEM-1024 alone runs under the hybrid id number, or a generic id
  shared with the hybrid. Nothing on the wire or in the build tells a peer or
  a production build to refuse it.
- Result: production cannot refuse what it cannot distinguish; RT-3's refusal
  becomes impossible to implement.
- Evidence: the text.
- Closed by: re-check by a red-team agent at the fix commit.
- Fix options: 11.4 says a single-KEM use that is not marked is a finding in
  any build, and that the marking at least includes a distinct suite id,
  carried and authenticated as 11.1 asks. Whether a user-visible label is
  also needed is not settled by D-007; leave it to the plan, not the skill.

### RT-5: "not a finding by itself" can be read as excusing a downgrade from hybrid to the test id

- Severity: weakness
- Where: `checklist.md:322-323`; checklist 11.3 (`:313-315`).
- Guarantee at stake: D-007, D-044, D-041 ("every renewal uses both
  families").
- Attacker: network attacker or malicious server (threat-model §5) able to
  edit the negotiation.
- Attack: a beta build that supports both ids (after FIPS 207, or one talking
  to a hybrid-capable server) offers both; the attacker removes the hybrid
  offer; the build settles on the test id. The reviewer reads 11.4: test id
  in a beta build, allowed.
- Result: hybrid-capable peers run on one family without noticing.
- Evidence: argument only.
- Sources: [BBFGKZ16] and [RFC7696] §2.4 as already cited in 11.2-11.3
  (not re-opened for this review; no number depends on them here).
- Closed by: re-check by a red-team agent at the fix commit.
- Fix options: 11.4 says the allowance never covers negotiation: a build
  that can select both the hybrid id and the test id is a finding unless 11.3
  holds (the offer is bound into the transcript and a hybrid-capable peer
  never ends on the test id); a production party refuses the test id
  whatever the peer offers.

### RT-6: a beta policy list signed with a production key re-enables the test id

- Severity: weakness
- Where: `checklist.md:319` ("the policy list"); `implementation-plan.md:43`
  (M2 production signing keys), `:100` (E1.5 "never on a production policy
  list").
- Guarantee at stake: D-007; D-044; 11.2 policy-list integrity.
- Attacker: anyone who obtains or replays a beta policy list.
- Attack: the M2 beta's policy list includes the test id and is signed with
  the production SLH-DSA policy key. A production client that accepts any
  validly signed, fresh list accepts the test id.
- Result: production accepts a single-KEM id through a genuine signature.
- Evidence: argument only.
- Closed by: re-check by a red-team agent at the fix commit.
- Fix options: 11.4 asks (i) that production builds refuse the test id in
  code, independent of any list, and (ii) that no list naming the test id is
  signed by a key production trusts. How keys are split is an E1.5 / E15
  design point; the checklist only asks the question.

### RT-7: no sunset check

- Severity: weakness
- Where: `checklist.md:321` ("Until FIPS 207 is final").
- Guarantee at stake: D-007 (the allowance lasts only until FIPS 207 is
  final).
- Attack: after FIPS 207 is final, dev and beta builds keep the test id; a
  reviewer who does not check the standard's status records it as allowed.
- Closed by: re-check by a red-team agent at the fix commit.
- Fix options: 11.4 tells the reviewer to record FIPS 207's status on the
  review date, from the primary source (`sources.md` [FIPS207]), and says the
  test id is a finding in any build once it is final.

### RT-8: no executable evidence asked for production refusal (note)

- Severity: note
- Where: `checklist.md:323` ("production must refuse it").
- Fix: ask for a negative test (a production build, gateway and client each
  reject a handshake and an envelope carrying the test id), in line with
  SKILL.md workflow step 4.
- Closed by: re-check at the fix commit, or left as hardening.

### RT-9: no domain or key separation asked between the test id and the hybrid (note)

- Severity: note
- Where: `checklist.md:317-323`; checklist 4.1 covers the hybrid combiner only.
- Fix: ask that the test-id key derivation has its own label and id, and that
  an ML-KEM key pair or data sealed under the test id is not reused or carried
  into hybrid or production use.
- Closed by: re-check at the fix commit, or left as hardening.

## 3. The other two files

- `docs/implementation-plan.md:97`: the added "pending review" marker matches
  E1.5 (`:100`) and E14.2 (`:263`). No finding.
- `docs/reviews/skill-hqc/0-change.md:32-39`: the rows describe the diff
  correctly. No finding.

## 4. Suggested wording (for the fix pull request; this review does not edit the skill)

> 11.4 **Registered but unbuilt or non-final ids** (ML-DSA-87, Classic
> McEliece, any pre-final HQC id, any single-KEM id such as ML-KEM alone): is
> there any code path that accepts them in negotiation, a policy list or a
> configuration? A single-KEM id is a finding when any production client,
> server, gateway or relay, or any policy list production trusts, can accept
> it; production refuses it in code, whatever a list or a peer says. Until
> FIPS 207 is final (record its status on the review date), a development or
> test build may use ML-KEM-1024 alone only under its own suite id, carried
> and authenticated as in 11.1, with its own key-derivation label (D-007).
> It is still a finding if it is unmarked, if a peer offering the hybrid can
> end on it (11.3), if a list naming it is signed by a key production
> trusts, or if FIPS 207 is final. Whether a build that reaches people
> outside the team (the M2 hosted beta, a published beta package) is a test
> build is not settled: mark it *unspecified* and raise it to the owner.

## 5. Verdict

**FAIL.** Open weaknesses RT-2 to RT-7; open unspecified point RT-1 (also
BLOCKED until the owner answers).

| ID | Severity | State | Closed by |
|---|---|---|---|
| RT-1 | unspecified | open (blocker) | owner's written answer, then re-check |
| RT-2 | weakness | open (blocker) | re-check at fix commit |
| RT-3 | weakness | open (blocker) | re-check at fix commit |
| RT-4 | weakness | open (blocker) | re-check at fix commit |
| RT-5 | weakness | open (blocker) | re-check at fix commit |
| RT-6 | weakness | open (blocker) | re-check at fix commit |
| RT-7 | weakness | open (blocker) | re-check at fix commit |
| RT-8 | note | open (should fix) | re-check, or left as hardening |
| RT-9 | note | open (should fix) | re-check, or left as hardening |
