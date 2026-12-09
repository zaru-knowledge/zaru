# H1 · Names and registrations

Owner task H1: register `zaruknowledge.com` (plus `.dev`), the GitHub org `zaru-knowledge`, the npm org `@zaru`, Docker Hub `zaruknowledge`, a pub.dev verified publisher (through the domain), and the crates.io name `zaru`. Needed by week 1.

**Already done:** the GitHub org `zaru-knowledge` was created on 2026-12-09 and has no repos yet. Steps 2 below only secure it.

Prepared 2026-12-09 by an agent from each registry's official documentation (URLs inline). Nobody checked whether the names are available, and nothing was registered. Prices are as published on the date checked.

## Names, exactly as D-001 gives them

| Registry | Register exactly | Notes |
|---|---|---|
| Domain | `zaruknowledge.com` and `zaruknowledge.dev` | `.dev` comes from the H1 row of the plan; D-001 lists only `.com` |
| GitHub | `zaru-knowledge` | Done |
| npm | org `zaru`, which gives the scope `@zaru` | npm: "Your organization name will also be your organization scope." |
| Docker Hub | namespace `zaruknowledge` | Permanent once created |
| pub.dev | verified publisher `zaruknowledge.com`; package `zaru_flutter` | See H1-1 for the package name |
| crates.io | crate `zaru` (not `zaru-core`, which belongs to another project) | See H1-1 |

## Steps, in order

### 1. Domains (do first: pub.dev and GitHub domain verification depend on them)

1. Choose a registrar that offers all of the following. These are criteria only; this pack recommends no registrar.
   - **Contact-data redaction in WHOIS/RDAP.** ICANN's Registration Data Policy (in force since 21 Aug 2025) requires redacting some registrant data where the law requires it. Check whether the registrar redacts by default and whether privacy costs extra. https://www.icann.org/resources/pages/registration-data-policy-2024-02-21-en
   - **Transfer, update and delete locks**, and ideally **Registry Lock** for both `.com` and `.dev`. https://www.icann.org/resources/pages/epp-status-codes-2014-06-16-en
   - **DNSSEC**: the registrar must pass your DS records to the registry. Check whether it also hosts signed DNS. https://www.icann.org/resources/pages/faqs-2013-11-26-en
   - Hardware-key or app-based multi-factor authentication (MFA) on the registrar account. (Common, but UNVERIFIED per registrar.)
2. Register both names. Turn on every lock and auto-renew.
3. Know that `.dev` is on the HSTS preload list: "HTTPS required on all connections", and a site "needs an SSL certificate before it will load". https://www.registry.google/domains/dev/
4. **DNS changes later go through H12.** Step 4 below adds verification TXT records; they are part of this task.

### 2. GitHub org `zaru-knowledge` (exists; secure it)

1. Org → Settings → Authentication security: tick **Require two-factor authentication for everyone** and **Only allow secure two-factor methods**. https://docs.github.com/en/organizations/keeping-your-organization-secure/managing-two-factor-authentication-for-your-organization/requiring-two-factor-authentication-in-your-organization
2. After step 1, verify `zaruknowledge.com`: Settings → Verified and approved domains → Add a domain, then add the TXT record GitHub shows and click Verify (allow up to 72 h). https://docs.github.com/en/organizations/managing-organization-settings/verifying-or-approving-a-domain-for-your-organization
3. Plan choice. On GitHub Free, rulesets, code owners and secret-scanning push protection cover **public repos only**. GitHub Team ($4 per user per month) adds them for private repos. https://github.com/pricing and https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets
   - This matters because the repo stays private until H6 and H12. The merge policy in E0.2 ("enforced by checks") needs protected branches while it is private.
   - This is spending, so it is raised as **H1-2**.
4. Create the repo `zaru` only when E0.1 asks. That task pushes the monorepo; making it public is H12.

### 3. npm org `@zaru`

1. Create an npm user account with 2FA on.
2. Avatar → **Add an Organization** → name `zaru` → plan **Free** ("Unlimited public packages") → Create. https://docs.npmjs.com/creating-an-organization
3. The paid plan ("seven (7) dollars a month per user") is only needed for private packages. https://docs.npmjs.com/upgrading-to-a-paid-organization-plan
4. Facts the agents will need later (E12.3 and onwards):
   - Scoped packages publish as **private by default** and need `npm publish --access public`. https://docs.npmjs.com/creating-and-publishing-an-organization-scoped-package
   - Each package can require 2FA and disallow tokens. https://docs.npmjs.com/requiring-2fa-for-package-publishing-and-settings-modification
   - Trusted publishing (OIDC from GitHub Actions) avoids long-lived tokens. https://docs.npmjs.com/trusted-publishers
5. Creating the org publishes nothing. Each first package publish is H12.

### 4. Docker Hub namespace `zaruknowledge`

1. Create a Docker ID with 2FA on. 2FA uses an authenticator app and gives **one** recovery code; store it offline. https://docs.docker.com/security/2fa/
2. Docker Home → **Create new organization** → plan, billing, seats → namespace `zaruknowledge` → **Purchase**. https://docs.docker.com/admin/organization/orgs/
   - The namespace is permanent. https://docs.docker.com/admin/faqs/organization-faqs/
   - **Creating an organization goes through a paid checkout.** Organizations start at Team: $15 per user per month billed annually, or $16 monthly. https://www.docker.com/pricing/ A minimum seat count ("from 2 seats") is not on that page: UNVERIFIED.
3. Facts on the name and the alternatives:
   - **Hyphens:** the docs say Docker IDs "can only contain letters and numbers". They don't state the rule for org namespaces (UNVERIFIED), but `zaruknowledge` complies either way. https://docs.docker.com/accounts/create-account/
   - **Enforcing 2FA:** the 2FA page says "Organization and company settings do not include 2FA. To control how members sign in across an organization, use single sign-on." https://docs.docker.com/security/2fa/ The pricing page lists Single Sign-On (SSO) as included only in Business ($24 per user per month). https://www.docker.com/pricing/ Whether SSO can force 2FA is not stated on either page: UNVERIFIED.
   - **Docker-Sponsored Open Source (DSOS):** free benefits for projects with "no pathway to commercialization". https://docs.docker.com/docker-hub/repos/manage/trusted-content/dsos-program/ Zaru Cloud is a managed service (product.md), so eligibility is doubtful. Only Docker can answer that, and asking is outside contact (H11).
4. The plan is spending, so it is raised as **H1-2**.

### 5. pub.dev verified publisher `zaruknowledge.com`

1. Sign in to pub.dev with a Google Account (use a dedicated one with 2FA).
2. User menu → **Create Publisher** → enter `zaruknowledge.com`. Complete verification in Google Search Console with a DNS record, which can take hours. https://dart.dev/tools/pub/publishing#create-verified-publisher
3. Facts:
   - Ownership is checked once, at creation. https://dart.dev/tools/pub/verified-publishers
   - Creating a publisher publishes no package.
   - A new package **can't be published straight to a publisher**. It is published from a Google Account, then transferred: Admin tab → Transfer to Publisher, which "You can't reverse". https://dart.dev/tools/pub/publishing
   - Names follow `lowercase_with_underscores`; `zaru_flutter` complies. https://dart.dev/tools/pub/pubspec

### 6. crates.io `zaru`

1. Log in to crates.io with **GitHub** ("required for now") and verify an email address. https://doc.rust-lang.org/cargo/reference/publishing.html
2. **A name is claimed only by publishing a crate.** Names are first come, first served, and a published version can never be deleted, only yanked. Same source.
3. crates.io policy forbids content that "exists only to reserve a name for a prolonged period of time". https://rust-lang.github.io/rfcs/3463-crates-io-policy-update.html
4. The first release needs a manual API token; trusted publishing (GitHub OIDC) can be set up after that. https://blog.rust-lang.org/2025/07/11/crates-io-development-update-2025-07

## What this pack leaves out (and why)

- **How to hold `zaru` on crates.io and `zaru_flutter` on pub.dev before there is real code.** Both registries forbid publishing only to reserve a name. Any publish is public and, in practice, permanent (stop condition 4): crates.io code "cannot be deleted"; pub.dev packages "typically cannot be unpublished or deleted", with narrow exceptions (see H1-1). The docs don't settle it. Raised as **H1-1**.
- **Paid plans** for Docker Hub (needed for any org) and GitHub Team (needed for protected branches on private repos). Spending is stop condition 6. Raised as **H1-2**.

## Decision for the owner

**Decision 1 (H1-1): how to secure the crates.io and pub.dev names.**

| Option | Pros | Cons |
|---|---|---|
| **Wait.** Claim both names at the first real release (E12.3 crate, E8.10 package), each approved under H12 | Within both registries' policies; nothing public before the repo is ready; no stub ever published | Someone else could take a name first. That would change D-001 handles, which is H7 |
| Publish a minimal but genuine first version early (for example, the published spec types, once E0.9 exists) | Holds the names sooner while staying "real content" | Still a permanent public release before H6 counsel review. Content thin enough to look like squatting risks moderator removal. A stub must never reach users (CLAUDE.md) |
| Publish placeholders now | Holds the names at once | Both policies prohibit this; risks removal and reputation damage; it is a public stub |

**Recommendation: wait.** It is the only option within both registries' policies, and it keeps every public action behind H6 and H12. The risk of losing a name is real but small, and it is recoverable through H7.

**Decision 2 (H1-2): paid plans.**

| Option | Pros | Cons |
|---|---|---|
| GitHub Team now; Docker Team when the first image publish (E0.5 emulator) is approaching | Protected branches and code owners on the private repo from day one, as E0.2 requires; no Docker spend until an image needs it | Docker namespace not held until then |
| **GitHub Team and Docker Team both now** | All names held in week 1, as the H1 row says | Pays for Docker seats months before the first image |
| Stay on free plans until the repo is public | No spend | Merge policy can't be enforced on a private repo; Docker namespace can't be created at all |

**Recommendation: GitHub Team and Docker Team both now.** The H1 row asks for every handle in week 1, D-023 makes budget a non-issue, and the Docker namespace is permanent once taken, so holding it early costs little. Each subscription still needs your explicit approval (stop condition 6).
