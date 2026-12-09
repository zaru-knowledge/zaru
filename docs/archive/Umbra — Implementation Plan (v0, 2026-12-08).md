# Umbra — Implementation Plan

Dec 8, 2026 · @Tony Nghieu

## Goal and definition of done

The MVP is done when a developer can take an existing Flutter app, add one package, replace its login screen, and ship zero-knowledge, post-quantum sign-in plus encrypted storage in under one hour. Everything in this plan is ordered to reach that point first. Flutter is the proof of concept: every SDK is a thin layer over one shared Rust core and one language-neutral API spec, so JavaScript, React and other frameworks follow without redesign (E12). Private retrieval (Level 3) and enterprise features follow after.

**Definition of done for the MVP** (milestone M3 below)

- [ ] `flutter pub add umbra_flutter` works on iOS, Android and macOS, with web as a beta target
- [ ] `UmbraSignInButton` signs a user in with fingerprint or face, using a ZK proof underneath
- [ ] The app gets a standard OIDC token its existing backend can verify with no new server code
- [ ] `umbra.vault` stores and reads end-to-end encrypted records with three lines of code
- [ ] A second device pairs by QR, and recovery setup works from a drop-in screen
- [ ] The whole stack runs locally with `docker run umbra/emulator` for development and CI
- [ ] A new developer goes from zero to signed-in on a sample app in under 60 minutes, measured with three outside testers
- [ ] An external crypto audit of the core and the auth protocol has passed

**Out of MVP scope:** Private Query (PIR and ORAM), ZK attribute policies, marketplace listings, FIPS validation and multi-region. Each has an epic or task below so it isn't lost.

**How to read the tables.** Each task has an ID such as E5.3. The **Depends on** column lists the task IDs that must be finished before the task starts. Sizes are rough planning estimates: S is up to 1 week, M is 2–3 weeks, L is 4 or more weeks, for one engineer or agent-assisted engineer.

## Epic map and milestones

Thirteen epics, E0 to E12, stack in six layers. The shortest path to a working Flutter app runs through the crypto core, the proof system, the identity service and the Flutter SDK, so those get staffed first.

&#91;embedded content: Epic map · 12 epics in 6 layers, critical path highlighted\]

Arrows show which layer feeds the next. Exact task-level dependencies are in each epic's table.

**Milestones and the tasks that gate them**

| Milestone | What works | Gate tasks (all must be done) |
| --- | --- | --- |
| M0 · Walking skeleton | A Flutter sample app signs in against the emulator using stubbed crypto; the API is frozen | E0.5, E8.1, E8.2 |
| M1 · Real sign-in, local | ZK sign-in with hardware-bound keys, in the emulator | E1.7, E2.4, E3.2, E5.2, E8.4 |
| M2 · Hosted developer beta | OIDC tokens and encrypted vault from Flutter against hosted dev | E5.4, E5.5, E6.2, E8.5, E8.6, E9.1 |
| M3 · MVP (Flutter proof of concept) | The definition of done above, including pairing, recovery and the external audit | E3.4, E7.5, E8.7, E8.12, E10.1, E10.2 |
| M4 · Public launch with web | JavaScript and React SDKs pass conformance; witnesses, independent recovery operators, pentest and bug bounty live | E4.3, E7.4, E9.3, E10.3, E10.4, E10.5, E12.2, E12.3, E12.5, E12.11 |
| M5 · More frameworks | React Native, Swift, Kotlin, Vue and Angular SDKs pass conformance; server SDKs published | E12.7, E12.8, E12.9, E12.10 |
| M6 · Private Query | Level 3 private reads from every SDK | E11.4, E12.2 |

## E0 — Foundations

Set up the repositories, pipelines and cloud scaffolding everything else builds on. Nothing here is cryptographic, but every later task depends on it.

| ID | Task | Depends on | Deliverable | Size |
| --- | --- | --- | --- | --- |
| E0.1 | Monorepo layout: `core/` (Rust), `services/`, `sdk/flutter/`, `infra/`, `docs/` | — | Repo with CODEOWNERS, branch protection, conventional commits | S |
| E0.2 | CI pipelines: Rust, Dart, service builds, signed artifacts, SBOM | E0.1 | Green CI on every PR; reproducible build check | M |
| E0.3 | AWS landing zone in Terraform: dev, staging and prod accounts, IAM, logging | E0.1 | `infra/` modules; agent sandbox account with no prod access | M |
| E0.4 | Service skeleton: Rust (axum) template with health, metrics, tracing | E0.2 | Template every service in E4–E7 starts from | S |
| E0.5 | Local emulator v0: docker-compose of service skeletons plus Postgres and MinIO | E0.4 | `docker run umbra/emulator` boots an empty stack | S |
| E0.6 | Threat model and architecture decision records (ADRs) | — | Signed-off threat model; ADR log in `docs/adr/` | S |

## E1 — Crypto core (Rust)

Build one audited Rust library that every client and service uses. It wraps proven implementations and never hand-rolls primitives.

| ID | Task | Depends on | Deliverable | Size |
| --- | --- | --- | --- | --- |
| E1.1 | Choose and pin libraries: AWS-LC or liboqs for ML-KEM, ML-DSA and SLH-DSA; RustCrypto for AEAD and KDFs | E0.6 | ADR with versions, licences and constant-time notes | S |
| E1.2 | X-Wing hybrid KEM (X25519 + ML-KEM-768) and ML-KEM-1024 wrapping | E1.1 | `umbra_core::kem` with known-answer tests | M |
| E1.3 | Signatures: ML-DSA-65, SLH-DSA, and a hybrid P-256 + ML-DSA mode | E1.1 | `umbra_core::sig` with test vectors | M |
| E1.4 | AEAD, KDF and padding: AES-256-GCM-SIV, HKDF, size buckets | E1.1 | `umbra_core::aead` and `::pad` | S |
| E1.5 | Algorithm suite IDs and the SLH-DSA-signed policy list | E1.2, E1.3 | Versioned envelope format and downgrade rejection | M |
| E1.6 | Envelope encryption API: per-object DEK, multi-recipient wrapping | E1.2, E1.4, E1.5 | `seal()` and `open()` used by E6 and E8 | M |
| E1.7 | Bindings: C ABI, Dart (flutter\_rust\_bridge), Swift and Kotlin (UniFFI), WebAssembly (wasm-bindgen) | E1.6, E0.2 | Builds for iOS, Android, macOS, Linux, Windows and web | M |
| E1.8 | Fuzzing, side-channel review, cross-implementation test vectors | E1.6 | Fuzzing in CI; test-vector suite published | M |

## E2 — Zero-knowledge proofs

Build the STARK that proves "I hold an enrolled credential" without revealing which one. Phone proving time is the main risk, so it is measured early.

| ID | Task | Depends on | Deliverable | Size |
| --- | --- | --- | --- | --- |
| E2.1 | Pick the proving stack (for example Plonky3, Winterfell or RISC Zero) after a 2-week spike | E1.1 | ADR with proof size and phone proving-time benchmarks | M |
| E2.2 | Membership circuit: SHAKE256 commitment in a Merkle tree, plus nullifier H(s ‖ challenge) | E2.1 | Circuit with property tests | L |
| E2.3 | Verifier service library, with batch verification | E2.2 | `umbra_core::zk::verify`, under 50 ms target | M |
| E2.4 | Mobile prover in Rust, exposed through E1.7 bindings | E2.2, E1.7 | Proves on a mid-range phone in under 1 s target | M |
| E2.5 | Rate-limit nullifier circuit, one per epoch slot (for apps like Murmur) | E2.2 | Optional circuit for spam limits | M |

## E3 — Device keys and pairing

Bind user keys to device hardware and pair new devices without the server seeing secrets.

**Hardware constraint to design around.** Today's Secure Enclave, StrongBox and most TPMs generate only classical keys (P-256), not ML-DSA. So each device uses a hybrid: a non-exportable P-256 key in hardware, plus an ML-DSA key sealed by a hardware-bound key and released only after a biometric unlock. Signatures carry both, and the ML-DSA half moves into hardware as vendors add support.

| ID | Task | Depends on | Deliverable | Size |
| --- | --- | --- | --- | --- |
| E3.1 | Platform key stores: iOS and macOS Secure Enclave, Android StrongBox or TEE Keystore, Windows TPM | E1.3, E1.7 | Native plugins with one Dart interface | L |
| E3.2 | Hybrid device identity: hardware P-256 plus sealed ML-DSA, biometric-gated | E3.1 | `DeviceIdentity` with enroll, sign, rotate | M |
| E3.3 | Account root key hierarchy and per-device wrapping | E1.6, E3.2 | Root key, collection keys, DEKs | M |
| E3.4 | QR pairing: X-Wing ephemeral channel plus short authentication string | E3.3 | Phone-to-laptop pairing in under 30 s | M |
| E3.5 | Separate app PIN, idle lock, and timed hold on risky actions | E3.2 | Stolen-device protections from the design | M |

## E4 — Key transparency

Publish every device public key in an append-only log so key substitution is detected.

| ID | Task | Depends on | Deliverable | Size |
| --- | --- | --- | --- | --- |
| E4.1 | Merkle log service (Trillian-style or a Rust equivalent) with SLH-DSA tree heads | E1.3, E0.4 | Log API: append, inclusion proof, consistency proof | L |
| E4.2 | Client auditing: check own entries on launch, alert on unknown keys | E4.1, E1.7 | `umbra_core::kt::audit` | M |
| E4.3 | Witness protocol and a reference witness others can run | E4.1 | Co-signed tree heads from at least 2 independent witnesses | M |

## E5 — Identity service and OIDC

Run enrollment and sign-in, and issue tokens that existing backends already understand. This is the epic that makes a Flutter app's backend work unchanged.

| ID | Task | Depends on | Deliverable | Size |
| --- | --- | --- | --- | --- |
| E5.1 | Enrollment API: register commitment, device key and log entry | E2.2, E3.2, E4.1 | `POST /enroll` | M |
| E5.2 | Sign-in API: TLS-bound challenge, proof plus signature check, nullifier store | E2.3, E5.1 | `POST /challenge`, `POST /signin` | M |
| E5.3 | Capability tokens: macaroon-style, ML-DSA signed, proof of possession | E5.2, E1.3 | 15-minute tokens with caveats | M |
| E5.4 | OIDC provider: discovery, JWKS, dual-signed ID and access tokens, pairwise `sub` | E5.3 | Passes the OpenID conformance suite | L |
| E5.5 | Token-signing keys in CloudHSM, with rotation | E5.4, E0.3 | Keys never leave the HSM; rotation runbook | M |
| E5.6 | Projects and tenants: per-app config, redirect URIs, API keys | E5.4 | Multi-tenant isolation | M |
| E5.7 | Passkey and social-login enrollment bridges | E5.1 | Migration paths from the platform plan | M |

## E6 — Encrypted vault

Store end-to-end encrypted records and files. The server keeps ciphertext only.

| ID | Task | Depends on | Deliverable | Size |
| --- | --- | --- | --- | --- |
| E6.1 | Vault API: put, get, list, delete ciphertext by random ID, authorized by capability token | E5.3, E0.4 | Service on S3 plus a metadata DB | M |
| E6.2 | Client collections: typed records, encrypted names and indexes | E1.6, E3.3, E6.1 | `vault.collection("notes")` in the core | M |
| E6.3 | Multi-device sync and conflict handling | E6.2, E3.4 | Changes reach every paired device | L |
| E6.4 | Sharing and revocation: wrap DEK to a recipient, re-key on revoke | E6.2, E4.2 | `share()` and `revoke()` | M |

## E7 — Recovery

Let users recover without any single party able to do it for them.

| ID | Task | Depends on | Deliverable | Size |
| --- | --- | --- | --- | --- |
| E7.1 | Shamir 3-of-5 split and combine on the client | E3.3 | `umbra_core::recovery` | S |
| E7.2 | Printed recovery kit: PDF with a QR code and a checksum | E7.1 | Kit generator | S |
| E7.3 | Guardian invites and share delivery over X-Wing | E7.1, E5.3 | Guardian flow | M |
| E7.4 | Recovery HSM service: deployable by independent operators | E7.1, E0.3 | Operator package plus first two operator agreements | L |
| E7.5 | Recovery flow on a new device | E7.2, E7.3, E7.4 | End-to-end recovery test | M |

## E8 — Flutter SDK and drop-in UI

Ship `umbra_flutter`, a single pub.dev package that hides every key, proof and protocol behind a few widgets and a small Dart API. This epic is the product the MVP is judged by, so its API is designed first and the epics above build toward it.

| ID | Task | Depends on | Deliverable | Size |
| --- | --- | --- | --- | --- |
| E8.1 | Cross-SDK API spec: define auth, tokens, vault and drop-in screens once, language-neutral, then write the Flutter app code against it first (see "Your Flutter app after integration") and freeze it | E0.6 | API doc plus a stubbed package other teams code against | S |
| E8.2 | Package scaffold: federated plugin (iOS, Android, macOS, web), Rust core via flutter\_rust\_bridge | E1.7, E8.1 | `umbra_flutter` builds on all targets | M |
| E8.3 | `Umbra.init()` and config: project ID, region, emulator mode | E8.2, E5.6 | One-line setup; switches to the emulator with a flag | S |
| E8.4 | Auth API: `signIn()`, `signOut()`, `currentUser`, `authStateChanges` stream | E8.3, E5.2, E2.4, E3.2 | Feels like `firebase_auth`, on purpose | M |
| E8.5 | Token API: `oidcToken()` with auto-refresh, plus an http and dio interceptor | E8.4, E5.4 | Backend calls carry valid tokens automatically | S |
| E8.6 | Vault API: `collection()`, `put()`, `get()`, `query()`, `watch()` | E8.3, E6.2 | Encrypted records in three lines | M |
| E8.7 | Drop-in widgets: `UmbraSignInButton`, `UmbraSignInScreen`, `UmbraPairDevice`, `UmbraRecoverySetup`, `UmbraSecurityCenter` | E8.4, E3.4, E7.5 | Themeable widgets that follow Material 3 and Cupertino | L |
| E8.8 | Biometric and PIN prompts using local\_auth, with the separate app PIN | E8.4, E3.5 | Consistent unlock UX on each platform | M |
| E8.9 | Migration helpers: `UmbraMigration.fromFirebaseAuth()` and a generic OIDC bridge | E8.4, E5.7 | Signed-in users move over without re-registering | M |
| E8.10 | Example apps: minimal sign-in, notes with vault, and the Murmur social demo | E8.6, E8.7 | `example/` folder that runs against the emulator | M |
| E8.11 | Tests: widget tests, integration tests on device farms, a fake enclave for CI | E8.7 | 90% coverage of the public API | M |
| E8.12 | Docs and pub.dev release with a quickstart, API reference and migration guides | E8.10, E9.4 | Published package, 1.0.0-beta | S |

## E12 — Multi-framework SDKs

Every SDK is a thin layer over the same Rust core and the same API spec, so adding a framework means writing an adapter, not new cryptography. Flutter proves the pattern first; this epic repeats it for the web, mobile-native and server stacks.

**Four layers, shared from the bottom up**

1. **Rust core (E1, E2, E3 logic):** all cryptography, proofs, envelope format and protocol state. Written once, audited once.
2. **Platform bindings (E1.7):** WebAssembly for browsers and Node, UniFFI for Swift and Kotlin, Dart FFI for Flutter, and a C ABI for everything else.
3. **Language SDKs:** TypeScript, Swift, Kotlin, Dart. Each exposes the same calls from the API spec, with idiomatic names: `signIn()`, `oidcToken()`, `vault.collection()`.
4. **Framework adapters:** React hooks and components, Vue, Angular, Next.js helpers, React Native, SwiftUI, Jetpack Compose. These are mostly UI and state glue.

A shared conformance suite (E12.2) keeps the SDKs honest: one SDK can't quietly drift from another's security behaviour.

| ID | Task | Depends on | Deliverable | Size |
| --- | --- | --- | --- | --- |
| E12.1 | Public spec repo: OpenAPI for services, wire-format spec, cross-SDK naming guide, drop-in screen designs | E1.5, E8.1 | Versioned spec that every SDK cites | M |
| E12.2 | Conformance suite: shared test vectors plus scenario tests against the emulator | E12.1, E9.1 | Test kit every SDK must pass in CI | M |
| E12.3 | TypeScript core SDK `@umbra/sdk` on WebAssembly, for browsers and Node | E1.7, E5.4, E6.2, E12.1 | npm package with the full auth, token and vault API | L |
| E12.4 | Web key protection: WebAuthn passkeys (PRF extension) gate a non-extractable WebCrypto wrapping key in IndexedDB | E12.3, E3.2 | Browser keys labelled as lower assurance than native hardware | M |
| E12.5 | React adapter `@umbra/react`: `UmbraProvider`, `useUmbraAuth`, `useVault`, drop-in components | E12.3, E12.4 | npm package plus a React example app | M |
| E12.6 | Next.js and server-rendering helpers: middleware and server-side token checks | E12.5 | `@umbra/nextjs` | S |
| E12.7 | Vue and Angular adapters | E12.5 | `@umbra/vue`, `@umbra/angular` | M |
| E12.8 | React Native SDK: native bindings to the Rust core, reusing E3 key-store plugins | E1.7, E3.1, E12.3 | `@umbra/react-native` with hardware-backed keys | L |
| E12.9 | Native Swift (SwiftUI) and Kotlin (Jetpack Compose) SDKs | E1.7, E3.1, E12.1 | Swift Package and Maven artifact | L |
| E12.10 | Server SDKs for Node, Python, Go and Java: capability-token checks and ciphertext storage helpers | E5.3, E12.1 | Optional; Level 1 backends need only OIDC | M |
| E12.11 | Signed web bundle delivery: subresource integrity plus release-log entries for the web SDK | E10.5, E12.3 | Web SDK verifiable like native binaries | M |

**Rollout order:** Flutter (MVP, M3) → TypeScript and React (M4) → React Native, Swift, Kotlin, Vue, Angular and server SDKs (M5). Each new SDK ships only once it passes the conformance suite.

## E9 — Developer platform

Give developers a console, a CLI, a complete emulator and docs, so integration takes minutes rather than a support ticket.

| ID | Task | Depends on | Deliverable | Size |
| --- | --- | --- | --- | --- |
| E9.1 | Full local emulator: every MVP service, test users, fake devices | E0.5, E5.4, E6.1, E7.5 | `docker run umbra/emulator` matches production APIs | M |
| E9.2 | CLI: `umbra init`, `umbra project create`, `umbra keys audit` | E5.6 | Signed binaries for macOS, Linux and Windows | M |
| E9.3 | Developer console: projects, redirect URIs, usage, the ciphertext-only request view | E5.6, E6.1 | Web console | L |
| E9.4 | Docs site: quickstart, concepts, threat model for developers, migration guides | E8.1 | docs.umbra.dev (placeholder domain) | M |
| E9.5 | Terraform provider for Umbra projects and policies | E9.2 | Published provider | M |

## E10 — Security assurance

Run independent checks before anyone trusts the system with real users. Each check gates a milestone.

| ID | Task | Depends on | Deliverable | Size |
| --- | --- | --- | --- | --- |
| E10.1 | Formal model of enrollment, sign-in and pairing in Tamarin or ProVerif | E5.2, E3.4 | Machine-checked proofs of authentication and secrecy | L |
| E10.2 | External crypto audit of E1 and E2 | E1.8, E2.3 | Audit report with all high findings fixed | L |
| E10.3 | External pentest of services, the SDK and the emulator | E8.11, E9.3 | Pentest report with all high findings fixed | M |
| E10.4 | Public bug bounty | E10.2, E10.3 | Bounty programme live | S |
| E10.5 | Reproducible builds and the signed release log | E0.2, E4.1 | Anyone can verify SDK binaries | M |

## E11 — Private Query (after the MVP)

Add PIR and ORAM retrieval for features that must hide access patterns, such as feeds and directories.

| ID | Task | Depends on | Deliverable | Size |
| --- | --- | --- | --- | --- |
| E11.1 | PIR library spike: SimplePIR or YPIR-family cost benchmarks | E1.1 | ADR with cost per query at target table sizes | M |
| E11.2 | PIR service with sharded tables and autoscaling | E11.1, E6.1 | `POST /pir/query` | L |
| E11.3 | Path ORAM for hot vaults | E6.3 | Optional ORAM mode per collection | L |
| E11.4 | Flutter API: `query(private: true)` | E11.2, E8.6 | Private reads from Dart | M |

## Your Flutter app after integration

This is the target developer experience that task E8.1 freezes. The API shown is the design target, not shipped code yet. Moving an existing app over takes five steps.

1. **Create a project:** `umbra project create my-app` prints a project ID.
2. **Add the package:** `flutter pub add umbra_flutter`.
3. **Initialize it** in `main()`.
4. **Swap the login screen** for `UmbraSignInScreen`, or put `UmbraSignInButton` on your own screen.
5. **Point your backend** at Umbra's OIDC issuer URL. No other server change is needed.

```dart
import 'package:flutter/material.dart';
import 'package:umbra_flutter/umbra_flutter.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await Umbra.init(
    projectId: 'proj_123',
    useEmulator: const bool.fromEnvironment('UMBRA_EMULATOR'),
  );
  runApp(const MyApp());
}

class MyApp extends StatelessWidget {
  const MyApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      home: StreamBuilder<UmbraUser?>(
        stream: Umbra.auth.authStateChanges,
        builder: (context, snap) => snap.data == null
            ? const UmbraSignInScreen()   // fingerprint + ZK proof
            : const HomePage(),
      ),
    );
  }
}

// Calling your existing API: the interceptor attaches a fresh OIDC token.
final api = Dio()..interceptors.add(UmbraTokenInterceptor());

// Encrypted storage: plaintext never leaves the device.
final notes = Umbra.vault.collection('notes');
await notes.put({'text': 'hello'});
final all = await notes.query();
```

**Coming from firebase\_auth.** The Auth API mirrors firebase\_auth's shapes (`authStateChanges`, `currentUser`, `signOut`), so most changes are find-and-replace. `UmbraMigration.fromFirebaseAuth()` (E8.9) enrolls each already-signed-in user in the background, with no new sign-up screen.

**What you get without writing crypto:** passwordless ZK sign-in, post-quantum keys, QR device pairing, recovery and a security center, all as widgets you can theme.

## Execution notes

Build a walking skeleton first, then swap real cryptography in behind a frozen API. That way the Flutter experience can be tested months before the crypto is audited.

**Walking skeleton (milestone M0).** Right after E0.5 and E8.1, ship a stub `umbra_flutter` and emulator where the "proof" is a placeholder and keys are software-only. The developer API and widgets are real. Every later epic replaces a stub without changing app code. Stubs are blocked from production by a build flag and a server check.

**Parallel tracks**

| Track | Epics | Can start after |
| --- | --- | --- |
| Crypto | E1 → E2 | E0.6 |
| Devices and logs | E3, E4 | E1.3 |
| Services | E5, E6, E7 | E0.4, then their crypto dependencies |
| Flutter | E8 | E8.1 immediately; real wiring after E1.7 |
| Platform | E9 | E0.5 |
| Assurance | E10 | E10.1 once E5.2 exists |

**Agent workflow**

- Agents write code, tests, Terraform and docs, and open pull requests. Humans review and merge.
- Agents work in the sandbox AWS account with full rights, and get read-only access to staging and production.
- Every task's "Deliverable" column doubles as the agent's acceptance criteria: it is done when that artifact exists and CI is green.
- Humans own the crypto design decisions (ADRs), audit responses, HSM setup and recovery-operator agreements.
- Good agent-sized tasks: E0.x, E1.4, E3.4 UI, E5.4 conformance fixes, E8.3–E8.12, E9.x. Higher-risk tasks that need close human review: E1.2, E1.3, E2.2, E3.2, E5.2.

**Smallest team that can do this:** two cryptography or Rust engineers (E1, E2, E4), one backend and infrastructure engineer (E0, E5–E7), one Flutter engineer (E3 plugins, E8), and part-time security and product leads. Agents multiply this team's output; they do not replace the crypto reviewers.

**Key decisions and risks**

| Item | Decision or mitigation | Task |
| --- | --- | --- |
| Phone hardware lacks ML-DSA | Hybrid hardware P-256 plus sealed ML-DSA; move into hardware when vendors support it | E3.2 |
| STARK proving too slow on older phones | Benchmark in the E2.1 spike; fall back to a server-assisted proving mode that still reveals nothing | E2.1, E2.4 |
| Backends only verify classical JWTs | Dual-signed tokens with a 15-minute lifetime | E5.4 |
| Flutter web cannot reach hardware keys | Web is beta: WebAuthn passkey plus a WASM core, clearly labelled lower assurance | E8.2 |
| Users lose devices and recovery pieces | Recovery setup is part of onboarding in the drop-in UI | E8.7, E7.5 |
| Audit finds a design flaw late | Formal model (E10.1) runs early, before services harden | E10.1 |
