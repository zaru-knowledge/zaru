# Zaru Cloud — Product Plan

2026-12-08 · Tony Nghieu · Supersedes "Umbra Cloud — Developer Platform Plan" (Claude Docs). Binding decisions are in [decisions.md](decisions.md).

## Product

Zaru Cloud is a managed identity and data service, used the way developers use Firebase Auth, Cognito or Auth0, with one difference: **the provider can't see who signs in, what they store, or what they read.** Developers add an SDK and a sign-in screen. Their users get passwordless anonymous sign-in, end-to-end encrypted storage and cryptography that doesn't rely on number theory, and the developer writes no cryptographic code.

The promise in one line: **see no user, hear no query, speak no secret.** The three wise monkeys (Mizaru, Kikazaru, Iwazaru) give Zaru its name.

Three things make it a product rather than a protocol:

- **It drops into existing apps.** A Flutter app changes its sign-in screen and adds one package. Backends either verify proofs with a small server SDK (strict mode) or accept standard OIDC tokens (compatibility mode).
- **Privacy is the default, not a tier.** Every app gets anonymous sign-in, encrypted storage and private reads.
- **Zaru runs the hard parts.** The transparency log, PIR servers, algorithm rotation and audits are operated for the developer, with no access to plaintext or identities.

## Integration modes

| Mode | Backend change | What Zaru learns | Security level | Use when |
|---|---|---|---|---|
| **Strict** (default) | Add the server SDK (Rust or Node in the MVP) and verify a proof at sign-in | Nothing about the sign-in | Full (D-004) | New apps, and any app that wants the full guarantee |
| **Compatibility** | None. Point the backend's OIDC config at Zaru | Per-app pseudonym, app, time | Classical only: the ES256 tokens can be forged by the D-004 attacker | Migrating existing apps quickly; backends that can't add an SDK yet |

Vault storage and private reads work the same in both modes.

## Services

| Service | Familiar analogue | Developer gets | Zaru can see |
|---|---|---|---|
| **Zaru Identity** | Firebase Auth, Cognito, Auth0 | Anonymous STARK sign-in, per-app pseudonymous user IDs, strict and compatibility modes | Valid proofs and nullifiers; in compat mode, pseudonym and time |
| **Zaru Vault** | Firestore, S3 | Encrypted records with private reads (PIR) and anonymous writes | Padded ciphertext and aggregate load |
| **Zaru Log** | Certificate Transparency | Public, auditable roots, keys and release hashes | Public data only |
| **Zaru Recovery** | Account recovery | Printed recovery kit and restore flow (MVP) | Nothing |
| Zaru Policy (post-MVP) | IAM, Cedar | Zero-knowledge attribute checks | Proven predicates only |

## Developer experience

Target: a developer goes from zero to anonymous sign-in plus a first encrypted record in under 60 minutes. Three outside testers confirm it before the MVP ships.

**SDK rollout.** Flutter first (iOS, Android, Web) → TypeScript and React → React Native, Swift, Kotlin, Vue, Angular. Server SDKs: Rust and Node in the MVP; Python, Go and Java later. Every SDK wraps the same Rust core and passes one conformance suite.

**Quickstart (Flutter).** This is the design target, frozen in E8.1:

```dart
await Zaru.init(projectId: 'proj_123', mode: ZaruMode.strict,
    useEmulator: const bool.fromEnvironment('ZARU_EMULATOR'));

// Sign-in screen: biometric unlock + background STARK proof
home: StreamBuilder<ZaruUser?>(
  stream: Zaru.auth.authStateChanges,
  builder: (c, s) => s.data == null ? const ZaruSignInScreen() : const HomePage(),
);

// Strict mode: your backend sends a challenge, Zaru returns a proof it can verify
final proof = await Zaru.auth.proveFor(challenge: await api.getChallenge());

// Encrypted storage, private reads
final notes = Zaru.vault.collection('notes');
await notes.put({'text': 'hello'});
final all = await notes.query();
```

**Server side (strict mode, Node):**

```ts
import { verifySignIn } from "@zaru/server";
const { pseudonym } = await verifySignIn({ proof, challenge, appId: "proj_123" });
```

**Tooling:**
- CLI: `zaru init`, `zaru project create`, `zaru log verify`.
- Local emulator: `docker run zaruknowledge/emulator`.
- Regression app: in the repo, as a working reference.
- Docs: zaruknowledge.com.

## Migration

- **From firebase_auth.** The Auth API mirrors its shapes (`authStateChanges`, `currentUser`, `signOut`). Compatibility mode allows a same-day switch, with a move to strict mode later. Migration helpers come post-MVP (E8.11).
- **Passwords in your own database.** At each user's next password login, the SDK creates a Zaru account. The password table is deleted after a cut-over window.
- **Social login or passkeys.** Used once, as an enrollment step only. After that, daily sign-in is the anonymous proof (E5.7, post-MVP).
- **Existing OIDC providers.** Run Zaru as an extra OIDC provider in compatibility mode during the transition.

## Provider architecture

- **Multi-cloud.** Cloud-neutral deployment; one cloud for the beta, active-active on two by public launch (D-021).
- **Independent parties.** An independent operator runs the OHTTP relay (D-014). Independent witnesses co-sign the log (D-019). Both are required for public launch.
- **No tenant data in Zaru's hands.** Tenants share the global membership tree, which enlarges every user's anonymity set. Ciphertext namespaces are per tenant, and keys exist only on users' devices.

## Pricing (meters only; figures come from cost modelling)

| Meter | Applies to | Notes |
|---|---|---|
| Monthly active pseudonyms | Identity | Counted from nullifier volume, never from identities. Free tier for small apps |
| GB-month stored (padded) | Vault | Developers see padded sizes in the console |
| Private reads | Vault (PIR) | Compute-heavy; metered separately, with a cost estimator |

## Trust

- **Open source everything** (D-022): core, circuits, SDKs and services, with reproducible builds.
- **Signed releases** in the transparency log, including signed web bundles at M4.
- **Independent relay and witnesses,** so Zaru can't de-anonymize users or show split views on its own.
- **Public assurance:** formal model, external audits, red-team reports and a bug bounty.

## Compliance and legal

- **FIPS 140-3.** Classic McEliece isn't a FIPS-approved algorithm, so a FIPS mode would need an approved-only suite as a separate policy-list entry. That's post-MVP, and it's an explicit trade-off against D-007.
- **Export control.** Open-source encryption needs an EAR §742.15(b) notification before publication (an owner task, drafted by agents).
- **Lawful access.** Zaru can hand over ciphertext and the little metadata it holds, but has no technical means to decrypt content or identify users. Legal review is needed per market before launch.

## Risks

| Risk | Why it matters | Mitigation |
|---|---|---|
| Users lose all devices and the kit | Account loss by design | Kit creation is part of onboarding; reminders; guardians post-MVP |
| Slow proving on older phones | Sign-in up to ~60 s | Background proving and progress UI (D-026); benchmarked in E2.1 |
| PIR cost at scale | Compute-heavy | Sharding with minimum shard sizes (OP-4); separate metering |
| Small early anonymity set | Weak anonymity at launch | One global tree across tenants; published set-size metrics |
| Developers expect server-side search and analytics | Encrypted data breaks familiar features | Client-side query; clear docs |
| Name read as "colander" in Japanese | Branding | Lead with the three-monkeys story |
| Compatibility mode misused as "fully secure" | Overclaiming | Labelled in the SDK, console and docs; strict is the default |
