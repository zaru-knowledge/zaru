# Zaru Cloud — Product Plan

2026-12-08 · Tony Nghieu · Supersedes "Umbra Cloud — Developer Platform Plan" (Claude Docs). Binding decisions are in [decisions.md](decisions.md).

**Docs sync 2 (2026-12-09).** Edited to match the owner's answers on hive cards HAG-51 to HAG-77, as `architecture.md` was in docs sync 1. Text that rests on a row of the proposed batch in `decisions.md` cites it as *(proposed D-0xx)*; until the owner approves that row, the table in `decisions.md` stays binding. Change list: [reviews/docs-sync-2/0-change.md](reviews/docs-sync-2/0-change.md).

## Product

Zaru Cloud is a managed identity and data service, used the way developers use Firebase Auth, Cognito or Auth0, with one difference: **the provider can't see who signs in, what they store, or what they read.** Developers add an SDK and a sign-in screen. Their users get passwordless anonymous sign-in, end-to-end encrypted storage and cryptography that doesn't rely on number theory, and the developer writes no cryptographic code.

The promise in one line: **see no user, hear no query, speak no secret.** The three wise monkeys (Mizaru, Kikazaru, Iwazaru) give Zaru its name.

Three things make it a product rather than a protocol:

- **It drops into existing apps.** A Flutter app changes its sign-in screen and adds one package. The backend adds a small server SDK and verifies a proof at sign-in (strict mode, the only mode; proposed D-034, pending owner approval). Zaru issues no OIDC tokens: compatibility mode is dropped for good (HAG-67 Q1; proposed D-012 removal, pending owner approval).
- **Privacy is the default, not a tier.** Every app gets anonymous sign-in, encrypted storage and private reads.
- **Zaru runs the hard parts.** The transparency log, PIR servers, algorithm rotation and audits are operated for the developer, with no access to plaintext or identities.

## Integration

There is one integration mode, strict (proposed D-034). The backend adds the server SDK (Rust or Node in the MVP), issues a challenge and verifies the proof itself. Zaru is not contacted and learns nothing about the sign-in. Compatibility mode, with its OIDC tokens, is dropped for good (HAG-67 Q1: "Drop compatibility mode for good"), and Zaru makes no elliptic-curve signature anywhere (HAG-68: "No elliptic-curve signatures in Zaru at all. We must be quantum secure.").

The developer chooses, per app, among options that all meet one security floor (proposed D-045):

| Choice | Default | Options | Source |
|---|---|---|---|
| How the app trusts its backend's key | Unlisted: the developer builds their own root keys into the app; Zaru vouches for nothing | Listed: Zaru also records each new backend key in its public log, and never signs it | Proposed D-040 |
| Where users' keys live | In the app, sealed by device hardware; the app can read its own users' data in that app | Security-chip mode (M3); a separate Zaru app (after M4) | Proposed D-046, D-003 (4) |
| Freshness window W for uploads | 15 minutes | Up to 24 hours | Proposed D-037 |
| Delete level | Set by E0.9, which designs the levels (ADR-0071) | Several levels; at erase-everything, each record has its own key, destroyed on delete | ADR-0071, proposed D-042 |
| Out-of-band channel secret | None | A secret handed over outside the network (a QR code at a desk, a code in a letter) | Proposed D-041 |

Example: a clinic app chooses Listed, the security-chip mode and a W of 15 minutes; a notes app keeps every default. Both meet the same security floor (proposed D-045). They differ in what the host app can read (proposed D-003 (4)) and in whether the backend's keys appear in Zaru's log.

## Services

| Service | Familiar analogue | Developer gets | Zaru can see |
|---|---|---|---|
| **Zaru Identity** | Firebase Auth, Cognito, Auth0 | Anonymous STARK sign-in, per-app pseudonymous user IDs, verified by the app's own backend | That a leaf was enrolled or revoked; never which member signed in, or to which app (a strict-mode sign-in never reaches Zaru) |
| **Zaru Vault** | Firestore, S3 | Encrypted records with private reads (PIR) and anonymous writes | Padded ciphertext and aggregate load |
| **Zaru Log** | Certificate Transparency | Public, auditable roots, keys, release hashes, anonymous key-change marks (M3) and, for listed apps, backend keys | Public data only; that *some* account changed keys at a time |
| **Zaru Recovery** | Account recovery | Printed recovery kit and restore flow (MVP) | Nothing |
| Zaru Policy (M3) | IAM, Cedar | Zero-knowledge attribute checks: a user proves a role to the app's backend without revealing which user. In the MVP only the app's own backend issues attributes (proposed D-043) | Nothing: the proof goes to the app's backend |

## Developer experience

Target: a developer goes from zero to anonymous sign-in plus a first encrypted record in under 60 minutes. Three outside testers confirm it before the MVP ships.

**SDK rollout.** Flutter first (iOS and Android; Web is released at M4 with signed bundles, proposed D-016) → TypeScript and React → React Native, Swift, Kotlin, Vue, Angular. Server SDKs: Rust and Node in the MVP; Python, Go and Java later. Every SDK wraps the same Rust core and passes one conformance suite.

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
// (`mode: ZaruMode.strict` above has one value now that strict is the only mode; E8.1 decides whether the parameter stays.)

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

- **From firebase_auth.** The Auth API mirrors its shapes (`authStateChanges`, `currentUser`, `signOut`). The backend adds the server SDK; there is no token-only shortcut, because compatibility mode is dropped. Migration helpers come post-MVP (E8.11).
- **Passwords in your own database.** At each user's next password login, the SDK creates a Zaru account. The password table is deleted after a cut-over window.
- **Social login or passkeys.** Used once, as an enrollment step only. After that, daily sign-in is the anonymous proof (E5.7, post-MVP).
- **Existing OIDC providers.** Zaru is not an OIDC provider. During a transition the old provider and Zaru's strict sign-in run side by side in the backend.

## Provider architecture

- **Multi-cloud.** Cloud-neutral deployment; one cloud for the beta, active-active on two by public launch (D-021).
- **Independent parties.** An independent operator runs the OHTTP relay (D-014). Independent witnesses co-sign the log, each signing with SLH-DSA (D-019, proposed D-008); recruiting them is taken up when M4 is near (HAG-77 DS-5). Both are required for public launch. Copies of vault data at independent storage operators are planned for after M4 (proposed D-047).
- **No tenant data in Zaru's hands.** Tenants share the global membership tree, which enlarges every user's anonymity set. Ciphertext namespaces are per tenant, and keys exist only on users' devices.

## Pricing

No meter is designed yet. Zaru attributes no read, write or sign-in to a tenant (D-030, approved on HAG-51), so the earlier meters (active pseudonyms counted from nullifiers, storage and reads per developer) are withdrawn. E0.9 designs the meters under one rule: no meter tells a component more than `architecture.md` allows (ADR-0042, ADR-0068). Figures come from cost modelling after that.

## Trust

- **Open source everything** (D-022): core, circuits, SDKs and services, with reproducible builds.
- **Signed releases** in the transparency log, signed with SLH-DSA only (proposed D-008), including signed web bundles at M4. No web release before them (proposed D-032).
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
| Default key custody read as protecting data from the host app | Overclaiming | The SDK and docs state the limit: by default the embedding app can read its own users' data in that app (proposed D-003 (4)); stronger custody is a developer option |
| A server withholds or rolls back records | Availability only in the MVP (proposed D-037) | Freshness window, key-change marks and device-side checks in M3; the residual risks are stated in `architecture.md` |
