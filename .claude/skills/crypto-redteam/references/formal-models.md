# Formal protocol models: Tamarin and ProVerif

Plan task E10.1 ★ asks for a model in Tamarin or ProVerif covering
authentication, secrecy and unlinkability (observational equivalence) for
enrollment, strict sign-in and its channel, attribute proofs, pairing and
recovery. The owner's HAG-82 answer makes such models one of the four
replacements for consultant sign-off. This file says how to write one that a
reviewer can trust, and what a result does and does not prove.

Which tool, where models live in the repo, and any tool version pin are not
settled by the docs. Adding either tool is a new dependency (CLAUDE.md
"Always ask"), so the first model's pull request asks the owner.

## 1. What a symbolic model proves

Both tools work in the symbolic (Dolev-Yao) model: messages are terms,
primitives are perfect black boxes defined by equations, and the attacker
controls the network. A proof says: *no attack exists at the level of message
flow, under these equations and this threat model.* It says nothing about
computational bounds, parameter sizes, side channels or implementation bugs.
Those stay with sections 1 to 10 of `checklist.md`. Say this in every model
report.

## 2. Modelling Zaru's primitives honestly

The failure mode of protocol models is a primitive stronger in the model
than in reality. Model each one no stronger than its standard:

- **KEM (ML-KEM-1024, Classic McEliece).** `encaps(pk, r)` returns a
  ciphertext and a key; `decaps(sk, ct)` returns the key. Do not model the key
  as bound to `pk` or to `ct` unless the construction makes it so: ML-KEM is
  not MAL-BIND-K-CT or MAL-BIND-K-PK [SCHMIEG24], and [CDM24] gives the
  binding notions with Tamarin models of each. Model implicit rejection:
  decapsulating a forged ciphertext yields some key, not failure.
- **Hybrid.** Give the attacker a rule that reveals each family's secret key
  separately (a "break" oracle), and prove each property under "one family
  broken" (D-007 and D-041 promise confidentiality while at least one holds).
- **Hash (SHAKE256).** A free function per domain label; never let two labels
  share a function symbol. If the encoding is ambiguous (checklist 4.2), model
  the ambiguity.
- **AEAD (AES-256-GCM-SIV).** `senc(m, k, n, ad)` with decryption that checks
  `ad`. Not key-committing: if the property depends on key commitment, add an
  equation or attacker rule that builds a ciphertext opening under two keys
  [LGR21] and see whether the property survives.
- **Signature (SLH-DSA).** Standard `sign/verify` with `pk(sk)`. Add a
  context-string argument if the design uses one (checklist 7.1).
- **STARK proof.** Model as a function `prove(statement_public, witness)`
  with a verification equation that succeeds only when the witness satisfies
  the relation. Reveal only the public inputs (`R`, `P`, `N`, `app_id`, the
  challenge, and the channel binding). This assumes soundness and hiding;
  checklist section 12 must hold for that assumption to be fair.
- **Hardware-sealed keys.** Model as keys the attacker obtains only through an
  explicit compromise rule (stolen device, threat-model §5.5).

## 3. Threat model in the model

Mirror the actors of `docs/threat-model.md` §5 as attacker capabilities:
malicious server (controls identity service, vault, PIR, log), relay, app
backend, network, stolen device, malicious client. Give each its own
compromise rule and prove every property both with and without each one,
so the report shows which property survives which compromise. Mark the
D-004 attacker by giving it no help on symmetric or hash primitives but
letting it break any number-theory primitive (there should be none).

## 4. Properties and how to state them

- **Secrecy.** The attacker never learns `k_id`, `k_data`, `s_d`, a session
  key, or the QR secret unless a named compromise happened.
  Tamarin: a lemma `All x #i. Secret(x)@i ==> not (Ex #j. K(x)@j) | Compromised...`.
  ProVerif: `query attacker(x)` on a private name.
- **Authentication.** Injective agreement [LOWE97]: each accepted sign-in
  matches exactly one proof made by the device for this backend, this
  challenge and this channel; no replay. Use injective correspondence in
  both tools (`inj-event` in ProVerif).
- **Channel binding.** A proof accepted on channel A cannot be accepted on a
  channel B the device did not open (ADR-0048).
- **Unlinkability and anonymity.** Use observational equivalence, never
  reachability. ProVerif: `choice[a, b]` biprocesses (diff-equivalence)
  [BAF08]. Tamarin: `--diff` mode [BDS15]. Typical experiment: two sign-ins by
  the same device versus by two devices; two apps of one user versus two
  users (ADR-0045, ADR-0061). Diff-equivalence is stronger than
  observational equivalence, so a failed proof can be a false alarm: inspect
  the trace before reporting.
- **Forward and post-compromise security.** Lemmas with time-ordered
  compromise: a key revealed after the session ends does not reveal that
  session (D-041 fresh exchange per session); after a renewal (D-042) the old
  key does not open new data.

## 5. Writing the model

1. Start from the spec text (E0.9), quoting the section each rule models, so a
   reviewer can check rule against text line by line.
2. One rule per protocol step; name facts after the spec's message names.
3. Add sanity lemmas (`exists-trace`) proving every honest run completes. A
   model in which the honest run cannot finish proves everything vacuously.
4. Add the properties of section 4, each with the compromise variants.
5. Run with a stated tool version and command line; keep the output.
   Tamarin may need oracles or helper lemmas for termination; ProVerif may
   answer "cannot be proved". Neither is a pass. Report them as open.
6. Each attack trace found is a finding (`findings.md`), with the trace
   attached and the spec line it comes from.

## 6. Worked examples to learn from

- Hybrid post-quantum key agreement analysed in ProVerif and CryptoVerif:
  [PQXDH24].
- KEM binding properties with Tamarin models: [CDM24].
- A large Tamarin model of a real protocol with many modes: [TLS13-TAMARIN].
- Tool manuals: [TAMARIN-MANUAL], [PROVERIF-MANUAL].

## 7. What a model review checks

- Every primitive is no stronger than its standard (section 2).
- Every spec message has a rule, and every rule cites its spec line.
- Sanity lemmas pass.
- Every property is proved under each compromise rule, or the report says
  which compromise breaks it and whether the docs accept that (D-003, D-037,
  D-039, D-041 list accepted limits).
- The report states what the symbolic model does not cover (section 1).
