# Zaru — Agent Operating Rules

Zaru is an open-source platform for anonymous, zero-knowledge sign-in and private encrypted storage, in which nothing rests on number theory. Flutter (iOS, Android, Web) is the first SDK.

## Read first, in order of authority

1. `docs/decisions.md`: binding decisions (D-xxx). Never contradict them.
2. `docs/spec/`: the protocol spec, once E0.9 lands.
3. `docs/architecture.md`: how the system fits together, plus open problems OP-1 to OP-7.
4. `docs/implementation-plan.md`: tasks, dependencies, milestones. A task's **Deliverable** column is its acceptance criteria.
5. `docs/product.md`: product context.
6. `docs/adr/`: recorded owner answers and structural implementation choices.

## Non-negotiables

- **Nothing load-bearing may rest on number theory** (D-004). No RSA, no finite-field or elliptic-curve DH/DSA, no pairings, no Groth16, KZG or BBS+. The only allowed classical pieces are TLS (hygiene only) and the labelled compat-mode ES256 token.
- **Use only the approved primitives** (D-005 to D-009, D-011): SHAKE256, Keccak-committed STARKs, ML-KEM-1024 + Classic McEliece, SLH-DSA-SHAKE-256s, ML-DSA-87, AES-256-GCM-SIV, Argon2id. **Never hand-roll a primitive.** Wrap the libraries pinned in E1.1.
- **The server must never learn identities or IP addresses.** Never log identifiers, pseudonyms, nullifiers, IPs or per-user timing. All client traffic goes through OHTTP.
- **Never rely on TLS** for confidentiality or authentication (D-010).
- **Biometric gating must be cryptographic** (hardware-bound keys), never a `local_auth` boolean.
- **Stubs never reach production.** They're excluded by a build flag and refused by production servers.
- **Speed never overrides security choices** (D-026).

## How to work a task

1. Pick a task whose **Depends on** tasks are all done. Prefer tasks on the critical path and the next milestone's gates.
2. Branch `e<id>-<slug>` (for example `e2.2-membership-circuit`). Use conventional commits.
3. Write tests first where practical. Every public API change also updates the regression app (`apps/regression/`, D-025), which must stay green on iOS, Android and Web.
4. The PR description states the task ID, how the deliverable is met, and a short threat note: what an attacker could do with this code, and why they can't.
5. If a design choice isn't covered by the docs, stop and ask the owner (D-028). Once the owner answers, record it as an ADR in `docs/adr/` (next number, short: context, decision, consequences).

## Merge policy

- **Non-protected paths** (UI, docs, examples, tooling, infra modules): auto-merge when CI, the regression app and one independent agent review pass. A protected path always gets the heavy review, whatever this line says.
- **Protected paths** (`core/`, `circuits/`, `services/identity`, `services/vault`, `services/pir`, `sdk/**/*key*`, `docs/spec/`, CI and release config, all of `.github/`, `CLAUDE.md`, `docs/decisions.md`, `docs/implementation-plan.md`, `docs/owner-queue.md`, `docs/adr/`, every `LICENSE*` file, and at any depth build and toolchain config (`.cargo/`, `rust-toolchain*`, `.gitattributes`, `.gitignore`), package-manager config (`.npmrc`, `.yarnrc.yml`, `.yarnrc`, `bunfig.toml`, `gradle.properties`) and manifests and lock files; `.github/protected-paths` is the full list, matched without regard to case) also need:
  - the red-team check (E13);
  - a second independent review.
- **★ high-risk tasks** (marked in the plan) additionally need:
  - at least 3 independent red-team agents with different attack briefs, written without the implementer's notes;
  - consultant sign-off.
- Any reproducible red-team break blocks the merge. Once fixed, the attack becomes a permanent regression test.

## Never assume: ask the owner (D-028)

The owner is the only human. **Agents never make assumptions.** If the docs (decisions, spec, architecture, plan, accepted ADRs) don't settle a question, stop and ask the owner. Don't guess, don't pick a "reasonable default", and don't proceed on your own reading.

**Agents may decide alone only** when every one of these holds:
- the choice is implementation mechanics inside an already-specified design, such as code structure, naming internal to a module, test layout or refactors;
- it changes no externally visible behaviour, API, protocol, data format, security property, dependency, scope, cost or UX;
- it can be reversed without touching anything outside the repo.

Record any such choice in the PR description, or as an ADR if it's structural. If you're unsure whether a choice qualifies, it doesn't: ask.

**Always ask** (the list is not exhaustive) about:
- requirements that are ambiguous, conflicting or missing;
- a deliverable whose acceptance criteria are unclear;
- choosing between designs, libraries or dependencies;
- adding a new dependency;
- any security or privacy trade-off;
- UX or developer-experience choices.

## Stop conditions: pause and wait for the owner

Stop the affected task, raise a request (see below) and wait for an explicit answer when any of these comes up.

1. **Clarification:** anything covered by "Never assume" above.
2. **Owner tasks:** H1 to H14 in the plan.
3. **Binding decisions:** any proposed change to `docs/decisions.md`. That includes:
   - a red-team break or audit finding that needs a different primitive;
   - an open problem (OP-1 to OP-7) that can only be solved by weakening a guarantee.
4. **Irreversible or public actions.** Ask before each one, every time; approval for one doesn't cover the next:
   - making any repo public;
   - publishing any package version to pub.dev, npm, crates.io, PyPI, Docker Hub or CocoaPods;
   - submitting to TestFlight, App Store or Google Play;
   - any production deploy;
   - any DNS change;
   - generating, rotating or destroying production keys (the key ceremony, H13);
   - deleting data, branches, tags or releases;
   - force-pushing to a protected branch.
5. **Outside contact:** never contact a person or organization outside the repo (consultants, auditors, vendors, users, the press). That covers email, issues on other projects, posts, advisories and announcements. Draft the message for the owner to send (H11).
6. **Money or commitments:** any new paid service, contract, plan upgrade or licence acceptance.
7. **Credentials:** never create, request or widen access. Ask for exactly what's needed and why.
8. **Security incidents:**
   - a vulnerability in released or deployed code;
   - a leaked or exposed secret;
   - suspected compromise of any account, key or infrastructure;
   - an audit finding that can't be fixed without weakening a guarantee.

   Contain the damage within existing permissions (revert, disable a feature flag), then escalate at once (H14).
9. **Stuck:**
   - the same failure persists after 3 materially different fix attempts;
   - an open problem has no solution after its spike;
   - agents and consultants disagree on the spec;
   - a red-team break has no fix that keeps every guarantee.

   Never work around a blocker by weakening a check, skipping a test, adding a stub or narrowing a deliverable.
10. **Conflict:** the docs contradict each other, or a task seems to require violating a non-negotiable.

### How to raise a request

- **Channel:** a GitHub issue in `zaru-knowledge/zaru` labelled `owner-needed`. Until the repo exists (H1), add an entry to `docs/owner-queue.md` instead. When working interactively, also ask in the session and send a push notification.
- **Content:** a request the owner can answer in one reply:
  - which stop condition applies;
  - the exact question;
  - what is blocked;
  - the options, each with its pros and cons;
  - a recommendation, with the reason for it;
  - for H-tasks, a pre-drafted message, form or contract.
- **While waiting:** mark the task `blocked: owner` and continue with other tasks that don't depend on it. Never act on an assumed answer. Never treat silence as approval.
- **After the answer:** record it in the issue or queue entry. If it sets a lasting rule, propose an entry for `decisions.md`; otherwise write an ADR.

Budget is not a constraint (D-023), so prefer thoroughness, but spending still needs approval under stop condition 6.

## Naming

- Product: **Zaru**.
- GitHub `zaru-knowledge`, Docker Hub `zaruknowledge` (Docker Hub allows no hyphens), npm `@zaru/*`, pub.dev `zaru_flutter`, crates.io `zaru` (`zaru-core` belongs to another project).
- Domain `zaruknowledge.com`; emulator image `zaruknowledge/emulator`.
- Licences: Apache-2.0 for the core, circuits and SDKs; AGPL-3.0 for the services.
