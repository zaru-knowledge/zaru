# Zaru crypto attack checklist

Each item is a question to answer *applies / does not apply (why) / cannot
tell (what is missing)*. *Cannot tell* counts against the verdict
(`findings.md`, "Verdict rules").
"Source" names the primary source to open; full entries are in `sources.md`
under the tag in brackets. Zaru rows (D-xxx, ADR-xxxx, OP-x) say why the item
matters here. Read every number from the source, never from this file.

## 1. Primitive set and the floor

1.1 **Banned math.** Does anything load-bearing use RSA, finite-field or
elliptic-curve DH or DSA, pairings, Groth16, KZG, BBS+ or a trusted setup,
including as a second layer, inside a library default, or in a test path that
can reach production? Zaru: D-004, ADR-0046, ADR-0076, architecture "Banned".
Watch HPKE (its standard KEMs are DH-based, [RFC9180] §7.1) and TLS (hygiene
only, D-010).

1.2 **Off-list primitive.** Is every primitive on the approved list? HQC-5 is
on it as half of the D-007 hybrid, but its code waits for the final FIPS 207
and a library that passes the ADR-0079 checks (3.1). ML-DSA (registered id
only, not built: D-008), Classic McEliece (registered id only, not built:
D-007), FrodoKEM, BIKE, SHA-2, HKDF, HMAC-SHA-256, ChaCha20-Poly1305 and
X25519 are all off the list. Source:
D-005 to D-009; architecture "Cryptographic baseline".

1.3 **Parameter set and the floor.** Is the exact parameter set pinned and
named: ML-KEM-1024 [FIPS203] §8 Table 2; HQC-5 [FIPS207] once final
([HQC-SPEC] until then, for reading only); SLH-DSA-SHAKE-256s [FIPS205] §11 Table 2; AES with 256-bit keys
[RFC8452]? Is every stated level counted against a quantum attacker (D-036)?
The floor's number is set by E0.9 (D-036, D-045); until then report any
parameter below the NIST category of the approved sets ([NIST-CFP] §4.A.5
defines the categories) as a finding for E0.9, and never offer a weaker
option to developers (D-045).

1.4 **Hand-rolled code.** Is any primitive implemented in-repo instead of
wrapped from the crates pinned in ADR-0079? Is the pinned version the one in
`Cargo.lock`? CLAUDE.md non-negotiables. The whole dependency graph is §17.1.

## 2. ML-KEM-1024

2.1 **Input checks.** Are the encapsulation-key check (modulus check) and
the decapsulation-key check (hash check) done where [FIPS203] §7.2 and §7.3
require them, and do failures abort without leaking which check failed?

2.2 **Implicit rejection.** Does decapsulation return the implicit-rejection
key on a bad ciphertext, in constant time, with no separate error path, log
line or timing difference? [FIPS203] §6.3 (ML-KEM.Decaps_internal).

2.3 **Binding.** ML-KEM's shared key is not bound to the encapsulation key
against a malicious key generator [SCHMIEG24], [CDM24]. Does every use that
needs that binding hash the public key and the ciphertext into the session
key or transcript? Zaru: the combiner (section 4). Ask it for the format
actually stored (2.4): [FIPS203] §3.3 lets the seed `(d, z)` be stored in
place of the expanded decapsulation key, and the binding question can differ
between the two.

2.4 **Seeds and randomness.** Are `d`, `z` and the encapsulation randomness
drawn from an approved RBG, never reused, never derived from public data?
[FIPS203] §3.3. Is the stored decapsulation key the seed form or the expanded
form, and is the choice consistent across platforms?

2.5 **Known timing bugs.** Is the pinned implementation free of the division
timing leak [KYBERSLASH] and of compiler-introduced branches [CLANGOVER] on
every target the build ships? ADR-0079's constant-time evidence covers aarch64
and x86_64 only; its graph was also resolved for `armv7-linux-androideabi` and
`wasm32-unknown-unknown` (web SDK at M4), so do not skip those.

## 3. HQC

3.1 **Variant pinned, standard final.** Is the parameter set HQC-5, and does
the algorithm id say it? Was any HQC code written before FIPS 207 was final,
or with a library that has not passed the ADR-0079 checks? Either is a
finding (D-007). So is a placeholder, test or no-op HQC half behind the
hybrid id: a fixed or zero HQC shared secret, an empty HQC ciphertext, or an
HQC call that does nothing. Check the build flag that keeps stubs out of
production builds (CLAUDE.md "Stubs never reach production"). Does the
hybrid id name the parameter set of the final FIPS 207, and do its
known-answer vectors come from that standard (17.4)? Any pre-final HQC
version is a different id (D-007), and code that accepts it is a finding
(11.4). Encapsulation keys and ciphertexts keep their sizes across recent
revisions (v5.1 raised the weights ω and ω_r and kept n), so length checks
cannot tell those revisions apart; decapsulation-key formats did change
(v5.0, v5.1), and older revisions had other sizes again. [FIPS207]; [HQC-SPEC];
ADR-0079; `docs/research/mceliece-h4-2.md`.

3.2 **Constant-time sampling, multiplication and decoding.** Check each
sampler against the placement in the final standard. In [HQC-SPEC] v5.1 the
rejection sampler (`SampleFixedWeightVect$`) runs in Keygen and in Decrypt,
which recomputes `y` from the secret seed, so with a seed-form key it runs on
every decapsulation; Encrypt, which decapsulation re-runs on the attacker's
ciphertext, uses the non-rejection `SampleFixedWeightVect`. Is the rejection
loop over the secret seed free of timing that varies with the secret, and is
no rejection loop fed by `m′` or θ (the attack of [HQC-TIMING])? Is the
multiplication `u · y` with the secret sparse `y` (Decrypt) free of
secret-indexed memory access? Is the decoder (the concatenated Reed-Muller
and Reed-Solomon code) free of secret-dependent timing? These are the
places published attacks have used, not a complete list: 9.1 covers the
rest of the code.
Phones have no AVX2, so check the portable or NEON path, not only the
desktop one.

3.3 **Implicit rejection and re-encryption.** Does decapsulation of an
invalid ciphertext return the specified pseudorandom key without an error
path, and is the re-encryption comparison constant time? Does the code
follow the rejection key derivation of the final standard, not an earlier
revision's (v5.0 changed it)? [FIPS207]; [HQC-SPEC] (decapsulation).

3.4 **Public-key size handling.** The ~7 KB key (7,237 B; ciphertext
14,421 B) does not fit a QR code and travels by OHTTP and the rendezvous
mailbox (architecture "Pairing"). Is it authenticated end to end (QR
commitment, D-040 chain, or log) before use, and is truncation or a
substituted key detected before any secret is encapsulated to it?

3.5 **Classic McEliece not built.** Classic McEliece keeps a registered
algorithm id only (D-007). Any McEliece code, crate or accepted algorithm id
in a negotiation is a finding.

3.6 **Stored decapsulation key.** Is the stored decapsulation key the seed
form or the expanded form, as E0.9 decides, the same on every platform, and
the form the final FIPS 207 specifies? ([HQC-SPEC] v5.1 makes the 32-byte
seed the default and says the decapsulation cost "can be mitigated by caching
expanded keys".) A cache of expanded keys is a stored secret like the seed:
is it wiped (10.1) and sealed at rest (10.3)? [FIPS207] once final.

3.7 **Canonical encoding.** n = 57,637 for HQC-5 is not a multiple of 8, so
the last byte of the key part `s` and of the ciphertext part `u` has unused
bits ([HQC-SPEC] v5.1 §4.2, Table 8). Are keys and ciphertexts with non-zero
unused bits or the wrong length rejected, as the final standard specifies,
and is the re-encryption check a comparison of the full byte strings, not of
parsed values? Otherwise several byte strings decapsulate to the same key,
and replay or transcript checks keyed on ciphertext bytes can be bypassed.

3.8 **Decryption-failure bound.** HQC-KEM's chosen-ciphertext security rests
on its decoding failure rate. Does the failure rate claimed for the pinned
set ([HQC-SPEC] v5.1 Table 8: "< 2^-256" for HQC-5, under the model of §6.1;
v5.1 changed the weights after a new analysis) meet the set's level, counted
as D-036 requires, under the final FIPS 207?

## 4. KEM combiner and transcript binding

4.1 **Combiner inputs.** Does the SHAKE256 combiner take both shared secrets
*and* both ciphertexts *and* both public keys, in a fixed order and
encoding, with its own label and the hybrid id (D-007)? Malicious-key binding
rests on the public keys [CDM24], [SCHMIEG24]. HQC's shared key takes the salt
(part of the ciphertext) and a hash of the encapsulation key, but not the
`cPKE` part of the ciphertext, which it binds only through re-encryption
([HQC-SPEC] v5.1 §3.7 Encaps steps 3 and 5), so the combiner's HQC ciphertext
input is load-bearing. Generic results: [GHP18]
(combiners), [BBFGS19] (hybrid KEM and AKE); NIST guidance: [SP800-227]. Omitting a ciphertext is safe
only under the conditions of [XWING]; Zaru keeps both (D-007).

4.2 **Unambiguous encoding.** Is every input length-prefixed or fixed-length,
so two different input tuples cannot hash to the same string? Concatenation
with `‖` of variable-length fields is ambiguous. [SP800-185] §2.3 (encodings:
`encode_string`, `left_encode`) and its TupleHash show the method; whether
Zaru adopts cSHAKE or TupleHash is a design choice for E0.9 (D-028).

4.3 **Transcript coverage.** Does the final key or the proof bind the whole
transcript: algorithm ids, both public keys, both ciphertexts, the backend
key chain (D-040), the challenge, `app_id`, and the channel the proof is tied
to (ADR-0048)? An element left out is a candidate for substitution or
downgrade [BBFGKZ16].

4.4 **Both families every time.** Does every renewal use both families (D-041,
HAG-65 Q2 "Always both")? Is there any path that falls back to one,
including a placeholder HQC half (3.1)?

4.5 **Independent randomness for each half.** Are HQC's `seedKEM`, `m` and
`salt` drawn from the approved RBG (8.1) separately from ML-KEM's `d`, `z`
and encapsulation randomness, and never derived from one another or from one
shared value? If one RBG output feeds both halves (for example ML-KEM gets
`r` and HQC gets `m, salt = SHAKE256(r)`), an attacker who breaks ML-KEM and
recovers its randomness recomputes HQC's key `G(H(ekKEM) ‖ m ‖ salt)`
([HQC-SPEC] v5.1 §3.7 Encaps step 3), and the hybrid falls with ML-KEM alone
(D-007 "both must break").

## 5. Domain separation and hashing

5.1 **Distinct labels.** Does every SHAKE256 use carry a unique, fixed label
("sub", "nf", "leaf", "addr", "rev" in architecture), with no label a prefix
of another after encoding? Are labels registered in one place?

5.2 **Output length.** 512-bit outputs for long-lived commitments and Merkle
trees (D-005; open conflict with architecture, ADR-0072, owner-queue
E0.6-26 (b)). Is each output length justified against quantum collision and
preimage search (D-036)? [FIPS202] §A.1 gives SHAKE256's security strengths.

5.3 **Merkle trees.** Are leaves and inner nodes domain-separated, so a node
cannot pass as a leaf (second-preimage on the tree)? [RFC9162] §2.1.1 uses
distinct prefixes for leaves and nodes.

5.4 **Key separation.** Is one key ever used for two jobs (encryption and
derivation, two record classes, two apps)? Each derived key needs its own
label and context.

## 6. AEAD: AES-256-GCM-SIV

6.1 **Nonce.** 96-bit nonce [RFC8452] §6 (N_MIN = N_MAX). Random or counter? Nonce reuse with
GCM-SIV leaks only equality of identical (nonce, AAD, plaintext) triples
[RFC8452] §9, but that equality is itself a linkability leak for vault records
(G3, G4). Is it acceptable for this use, and is it stated?

6.2 **Usage limits.** Is the number of messages and bytes per key below the
limits of [RFC8452] §6 (P_MAX, A_MAX) and §9, and the multi-user bounds of
[BHT18] and [IS17]? Who counts, and what happens at the limit (D-042 renewals)?

6.3 **AAD coverage.** Does the AAD bind the suite id, the record address,
epoch, collection and version, so a ciphertext cannot be moved to another
address, epoch or app and still decrypt?

6.4 **Key commitment.** GCM-SIV is not key-committing. Where a ciphertext can
be tried under more than one key (shared collections, kit passphrase, record
re-locking, multi-recipient), can an attacker build one ciphertext that
decrypts under two keys [LGR21], [DGRW18]? If yes, a committing construction
is a design question for E0.9.

6.5 **Error behaviour.** Is decryption failure a single, constant-time error,
with no plaintext released before the tag check?

## 7. Signatures: SLH-DSA-SHAKE-256s

7.1 **One variant.** Pure SLH-DSA or HashSLH-DSA (pre-hash), and is the choice
the same for every job? [FIPS205] §10. Is the context string used and
distinct per job (log heads, policy list, releases, witnesses)? [FIPS205]
§10.2.

7.2 **Randomness.** Hedged (fresh `opt_rand`) or deterministic signing?
[FIPS205] §9.2. Deterministic signing on a faultable device widens fault
attacks [CMP18], [GKPM18].

7.3 **Signature budget.** Is the number of signatures per key bounded below
the design limit of the parameter set? Read the limit from [FIPS205] §11.

7.4 **Verification.** Is the full signature length checked, and is
verification done before any field of the signed object is used? Is the
public key pinned (D-010) or logged (D-019), never taken from the message?

7.5 **No per-handshake signature.** The backend proves itself by
decapsulating, not by signing each handshake (D-008, gate from plan review 1;
`research/backend-key-vouching.md` §4). A design that adds one changes D-008.

## 8. Randomness

8.1 **Source.** OS CSPRNG only (`getrandom` in Rust, `SecRandomCopyBytes`,
Android `SecureRandom`, `crypto.getRandomValues` on web), never Dart
`Random()`, time, or a user-space PRNG seeded from them. [SP800-90A],
[SP800-90B], [SP800-90C] for what an approved RBG is.

8.2 **Reuse after fork, snapshot or restore.** Can a VM snapshot, an app
backup restore or a process fork replay RBG state, so two devices or two
sessions draw the same nonce or key? Recovery (architecture "Recovery") and
pairing are the places to check.

8.3 **Failure.** Does an RBG failure abort, never fall back?

8.4 **Independent draws for hybrid halves.** Where two primitives are joined
so that both must break (the D-007 KEM), does each draw its own randomness?
See 4.5.

## 9. Side channels and constant time

9.1 **Secret-dependent branches, indexes and divisions** in Rust code and in
generated assembly on each shipped target. Tools: dudect-style statistical
testing [DUDECT] (plan E13.2), valgrind-based secret tracking, binary
analysis (ADR-0079 "Terms"). Check the compiler output, not only the source
[CLANGOVER].

9.2 **Comparison of secrets** (tags, MACs, nullifiers, hashes of secrets):
constant-time equality only.

9.3 **Frequency and power.** Constant-time code can still leak through
frequency scaling [HERTZBLEED]. Note it as residual where the threat model has
a co-located or local attacker (threat-model §5.5, §5.6).

9.4 **Errors and logs.** Do error messages, log lines or metrics reveal which
check failed, a secret length, an identifier, a nullifier, a pseudonym, an IP
or per-user timing? Logging any of these is a non-negotiable violation
(CLAUDE.md).

## 10. Zeroization and secret lifetime

10.1 **Intermediate values destroyed.** [FIPS203] §3.3 requires destruction
of intermediate values; check [FIPS205]'s implementation requirements for
the same. Are secret buffers wiped on drop
(Rust `zeroize`), and is the wipe kept by the compiler (a plain memset can be
removed as a dead store)?

10.2 **Copies.** Do secrets get copied by moves and by-value returns (a Rust
move copies the bytes and leaves the old place unwiped), `Clone`, `Vec` growth, `String`
formatting, FFI marshalling into Dart, logging, panics or crash dumps? Dart's
heap cannot be wiped reliably: does any secret cross into Dart, and does the
design accept that (D-046 security-chip mode says `k_id` is unsealed in the
app's process while in use)?

10.3 **At rest.** Every key at rest is sealed under a hardware-bound symmetric
key (D-011); none sits in plain preferences, files or backups.

## 11. Downgrade and algorithm agility (D-044)

11.1 **Suite id everywhere.** Does every ciphertext, proof and key carry its
suite id (architecture "Crypto agility"), and is the id inside the
authenticated data or transcript, not beside it?

11.2 **Policy list.** Does the client reject any suite missing from the
SLH-DSA-signed policy list in the log? Can an old, still-valid list be
replayed to re-enable a removed suite (rollback of the policy itself)?
[RFC7696] §2.4 (selection SHOULD be integrity protected, or the protocol is
open to downgrade) and §2.3 (moving off weak algorithms). Rollback of the
signed list itself is not covered by RFC 7696; it is a Zaru requirement from
the log (D-019) and the freshness window (D-037).

11.3 **Negotiation.** Can a network or server attacker force a weaker or
different suite, or one family only? [BBFGKZ16] gives the definitions;
[LOGJAM] and [SMACK] (FREAK) are the classic examples.

11.4 **Registered but unbuilt or non-final ids** (ML-DSA-87, Classic
McEliece, any pre-final HQC id, any single-KEM id such as ML-KEM alone): is
there any code path that accepts them, in negotiation, a policy list or a
configuration that can reach production? For a single-KEM id:
- **Production.** A single-KEM id is a finding when anything in production
  can accept it: a production release of a client or SDK, a server, a gateway, a relay,
  or a signed policy list that production trusts. Production code refuses it
  in code, whatever a policy list or a peer says (D-007 "production refuses
  it"). Ask for a negative test: a production client, server and gateway
  each reject a handshake and an envelope carrying the test id.
- **Test builds.** Until FIPS 207 is final, a development or beta build,
  public betas included, may use ML-KEM-1024 alone, clearly marked (D-007).
  "Clearly marked" means its own suite id, carried and authenticated as in
  11.1; reusing the hybrid id is also a finding under 3.1. It still needs its
  own key-derivation label, and
  no ML-KEM key pair or data sealed under the test id may be reused in, or
  carried into, hybrid or production use.
- **Public betas** (D-007, contained): a beta that reaches real users is a
  finding if it is not labelled to them as using one key exchange, if it
  shares any key with production, or if it has no path that re-protects its
  data with the full ML-KEM + HQC pair when HQC ships.
- **Still a finding in any build:** a single-KEM id that is not marked as
  above; a negotiation in which a peer that offers the hybrid can end on the
  test id (11.3); a policy list naming the test id that is signed by a key
  production trusts; and any use of the test id once FIPS 207 is final.
  Record FIPS 207's status on the review date from the primary source
  ([FIPS207] in `sources.md`).

## 12. Zero-knowledge proofs

12.1 **Proven soundness ≥128 bits** (D-006): computed with a proven bound for
the low-degree test, not a conjectured one, from the pinned prover's actual
parameters (field, blowup, queries, grinding). Sources: [BCIKS20] (proximity
gaps), [ETHSTARK] (proven versus conjectured regimes), [HABOCK22] (FRI
summary). Grinding bits count only as the analysis allows.

12.2 **Quantum soundness.** The non-interactive argument must stay sound
against a quantum prover (D-036): [CMS19] gives the BCS transform's security
in the quantum random oracle model. Check that the Fiat-Shamir hash is
modelled as that analysis needs.

12.3 **Fiat-Shamir transcript.** Every public input, the statement, the
parameters and every commitment are absorbed before each challenge is drawn.
Missing items enable weak Fiat-Shamir forgeries [DMWG23].

12.4 **Under-constrained circuits.** Does every witness value the statement
needs have a constraint? Check range checks, bit decompositions, hash gadget
completeness, Merkle path direction bits and selector logic [CHALIASOS24].
Witness mutation and differential testing per plan E13.3.

12.5 **Hiding.** Is the proof system configured to be zero-knowledge, not
only succinct? Do not assume the pinned library hides by default: find its
hiding or zero-knowledge setting in its documentation and code, and check
that it is on in the build. Without hiding, G1 fails.

12.6 **Statement completeness.** Does the statement tie `k_id` to the leaf
(ADR-0040)? Does it include revocation non-membership (OP-1, E2.3)? Is `R`
checked against a log-consistent root (D-019)?

## 13. Linkability: nullifiers, pseudonyms, attributes

13.1 **Nullifier design.** `N = SHAKE256("nf" ‖ s_d ‖ challenge)` as written
lets a verifier who repeats a challenge link sessions, and two backends that
share one link a user across apps (ADR-0045). Does the change follow the
direction ADR-0045 records for E0.9? Read the owner's two answers there word
for word; the bound that `N` must not link sign-ins or apps beyond what `P`
already does is the ADR's agent reading ("How it is applied"), not owner
words.

13.2 **Pseudonym oracle.** `P = SHAKE256("sub" ‖ k_id ‖ app_id)`. Can a
hostile app or backend get the device to prove under another app's `app_id`
and so learn the user's pseudonym there (ADR-0061)? The device must bind
`app_id` to the backend key it verified (D-040) and to the calling app.

13.3 **Attribute proofs** (D-043, ADR-0077): can the issuing backend link a
proof to a user through per-user attribute values, issuance timing, tree
position or a group smaller than the minimum size?

13.4 **Metadata.** Are proof sizes, request sizes and timings uniform through
OHTTP (E14.3)? Does any field vary per user (padding bucket, epoch, version)?
Statistical indistinguishability of transcripts is the test (E13.4).

13.5 **Unlinkability claims need an equivalence proof**, not a reachability
lemma (`formal-models.md` §4).

## 14. Replay, rollback and split view

14.1 **Replay.** Is each challenge single-use and stored (F-09; E12.3), each
nullifier stored by the backend (architecture "Sign-in" step 4), each key
renewal and pairing message bound to fresh values? Is there a window between
check and store?

14.2 **Rollback.** Can a server serve an older log head, an older policy list,
an older backend key or older records (D-037 freshness window W: default 15
minutes, ceiling 24 hours)? Does the device keep high-water marks and refuse
to move back?

14.3 **Split view.** Does the client keep the last verified head, require
consistency proofs [RFC9162] §2.1.4, and refuse roots it cannot link (D-019,
E4.2)? Before M4, does the two-endpoint cross-check hold? After M4, are
witness cosignatures SLH-DSA only (D-008) and checked against a pinned
witness set? Related designs: [CONIKS], [SYTA16], [C2SP-TLOG].

14.4 **Log time as a clock.** Can a compromised log make valid backend keys
look expired (architecture residual risks)? That is denial of service, not
impersonation; check that it stays so.

## 15. Key custody and device keys

15.1 **Cryptographic biometric gating.** Unlock must release a key from
hardware (iOS Keychain `biometryCurrentSet`, Android Keystore with user
authentication through `CryptoObject`), never a `local_auth` yes or no
(D-011, E8.8). [APPLE-ACL], [ANDROID-KS]. A runtime hook that flips a boolean
must not unlock anything [MASTG].

15.2 **Custody mode stated.** Which D-046 mode applies, and does the code
match what that mode promises (security chip: sealing and wrapping keys stay
in hardware; `k_id` unsealed in process while in use)?

15.3 **Key hierarchy.** Do `k_data` epochs come from fresh randomness after
removal, compromise and recovery (D-042)? Do keys handed to another device
also depend on a secret that never crosses the network (D-009, ADR-0057)?

15.4 **Backend key chain** (D-040): three offline master keys, any two sign
each medium-term key and every master-key change; short-lived keys signed by
the medium-term key. Can one stolen master key do anything? Is there any
"trust on first use" path (banned, D-040, D-045)?

15.5 **Pairing.** Is the QR commitment checked against the key received
through the mailbox, the short authentication string compared by the user,
and the QR secret mixed into the key that wraps `k_id` and `k_data`
(architecture "Pairing", ADR-0057, ADR-0064)? [VAUDENAY05] for SAS bounds.

15.6 **Recovery kit.** Argon2id parameters and salt per [RFC9106] §4; does an
old kit open only data from before the renewal (D-015)? Can a kit holder
lock out the owner (ADR-0060)?

## 16. Traffic and server learning

16.1 **OHTTP.** Is every client request encapsulated ([RFC9458]) with HPKE
over the hybrid KEM, gateway keys pinned and checked against the log (E14.1)?
Is the HPKE sequence number bounded ([RFC9180] §5.2)? HPKE's Auth modes need
a KEM that provides `AuthEncap()` and `AuthDecap()`, which are optional; for a
KEM without them "only mode_base or mode_psk are supported" ([RFC9180] §5).
Neither ML-KEM nor HQC defines them, so any use of an Auth mode
is a finding.

16.2 **What the server learns.** Compare the change against architecture
"What each component learns". Any new field the server sees is a finding
unless the docs list it.

## 17. Implementation, API and supply chain

17.1 **Whole dependency graph** (D-038; threat-model §5.7, X-2; ADR-0079).
Resolve the graph for every target the build ships, transitive and
build-time crates included (`cargo tree` and `cargo metadata` per target),
and compare it with ADR-0079: the pins, the transitive lock targets, the
duplicate list (E1.1-8), the licence allow-list (E1.1-7), the 14-day release
age (E1.1-9) and the `RUSTFLAGS` cfgs that change security behaviour
("Build-time code"). A crate the ADR does not record (even one that appears
on a single target only), a yanked version or an unrecorded version change
is a finding. A new dependency goes to the owner (CLAUDE.md "Always ask").

17.2 **Id and type spoofing** (D-044, D-045). Can code outside the crate claim
an official algorithm id or build a key or parameter object? Look for public
traits that are not sealed (another crate implements one and reports an
official id), `pub` constructors or `pub const` ids, `Default` or `From`
impls, and any public path that builds an object below the floor. Is the
floor enforced by the types, not only by a runtime check or a doc comment?

17.3 **Resource ceilings and denial of service.** For every parameter an
attacker sets or influences (Argon2id memory, time and lanes; key,
ciphertext, proof and message sizes; counts and lengths in headers; nesting
depth), is there a ceiling as well as a floor, checked before allocating or
computing? Argon2id run with attacker-chosen memory cost is a memory
exhaustion attack. Are empty or zero-length inputs rejected where they would
yield a public constant (a key derived from an empty secret)?

17.4 **Test-vector provenance and test strength.** Do known-answer vectors
come from the primary source (the standard's or RFC's own vectors, or the
project that publishes them), with source, version and a SHA-256 hash
recorded? Re-fetch them and compare the hash. Does the parser assert the
expected record count, so a truncated or emptied file fails? Do the tests
fail when the code is mutated (flip an output byte, drop a check)? Tests that
cannot fail are not evidence.

17.5 **Doc claims against code.** Does every comment or document that
promises wiping, constant time, sealing or a floor match what the code, the
compiler and the language actually give (9.1, 10.1, 10.2, 17.2)?
