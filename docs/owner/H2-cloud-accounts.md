# H2 · Cloud accounts and billing

Owner task H2 (plan, "Owner tasks"): open accounts and billing on two cloud providers and grant agents the sandbox account. Needed by week 1; the second cloud is needed by M4.

Binding decisions: D-020 (signing keys live in each cloud's KMS where it supports ML-DSA-87 or SLH-DSA, confirmed per provider by an ADR) and D-021 (cloud-neutral, one cloud for the M2 beta, active-active on a second cloud by M4). D-008 says log heads, the policy list and releases are signed with **SLH-DSA-SHAKE-256s**, and tokens with **ML-DSA-87**.

Prepared 2026-12-09 by an agent. Every provider fact below comes from that provider's own documentation, checked on **2026-12-08/09**. Re-check before you decide, because these services change. This pack is an input to the E15.2 ADR, not a replacement for it.

## 1. What the KMS documentation says

KMS means a cloud provider's managed key service, which keeps private keys inside the provider's systems.

| Provider | ML-DSA-87 | Key protection | SLH-DSA | SLH-DSA-SHAKE-256s (D-008) |
|---|---|---|---|---|
| AWS KMS | Yes, generally available | FIPS 140-3 Level 3 hardware security modules (HSMs) | None | **No** |
| Google Cloud KMS | Yes, generally available | **Software only**; Cloud HSM does not offer it | SLH-DSA-SHA2-128s only | **No** |
| Azure Key Vault / Managed HSM | None | — | None | **No** |
| Oracle Cloud (OCI) Vault | None | — | None | **No** |
| IBM Key Protect / Hyper Protect Crypto Services | None (Hyper Protect offers only pre-standard Dilithium, round 2) | — | None | **No** |
| Alibaba Cloud KMS | Yes, but needs the post-quantum module; HSM keys also need a firmware upgrade done by Alibaba engineers | Software or HSM | None in KMS | **No** (a beta Chinese-mainland-only machine names SLH-DSA without naming parameter sets: UNVERIFIED) |
| OVHcloud KMS | None | — | None | **No** |
| Scaleway Key Manager | UNVERIFIED: a search snippet claims ML-DSA-44/65/87, but the docs page returned HTTP 403 | UNVERIFIED | UNVERIFIED | UNVERIFIED |

**Result: no provider offers SLH-DSA-SHAKE-256s in a managed KMS today.** The D-020 approach therefore covers ML-DSA-87 (tokens) at best, and not the D-008 long-lived signatures. That gap is raised as owner-queue entry **H2-1**.

### Details and sources

**AWS KMS**
- Key specs: `ML_DSA_44`, `ML_DSA_65`, `ML_DSA_87`. Signing algorithm: `ML_DSA_SHAKE_256` for every ML-DSA key spec.
  - https://docs.aws.amazon.com/kms/latest/developerguide/symm-asymm-choose-key-spec.html
  - https://docs.aws.amazon.com/kms/latest/developerguide/mldsa.html
- The docs say AWS "creates and protects all ML-DSA keys and signature operations in FIPS 140-3 Security Level 3 validated hardware security modules" (mldsa.html).
- Signing is pure ML-DSA:
  - `RAW` messages can be up to 4 KB;
  - for larger messages the client computes the 64-byte μ itself and sends it as `EXTERNAL_MU`;
  - the docs say the result is the same signature as `RAW`, and that this mode is "different from the pre-hash ML-DSA or HashML-DSA".
- The key-spec list has no SLH-DSA.

**Google Cloud KMS**
- ML-DSA algorithms: `PQ_SIGN_ML_DSA_87` and `PQ_SIGN_ML_DSA_87_EXTERNAL_MU`, plus the 44 and 65 variants. https://docs.cloud.google.com/kms/docs/algorithms
- SLH-DSA algorithms: only `PQ_SIGN_SLH_DSA_SHA2_128S` and the pre-hash variant `PQ_SIGN_HASH_SLH_DSA_SHA2_128S_SHA256`. Same page.
- Protection level: the algorithms page lists only `software` for these algorithms. The HSM column is empty.
- Google's announcement dated July 28, 2026 states that ML-DSA and SLH-DSA are generally available. https://cloud.google.com/blog/products/identity-security/future-proofing-data-integrity-quantum-safe-digital-signatures-in-cloud-kms
- Hybrid signatures: "only the standalone implementations are supported". https://docs.cloud.google.com/kms/docs/digital-signatures

**Microsoft Azure**
- Managed HSM "supports RSA, Elliptic Curve, and symmetric (AES) keys" (page updated 2026-06-12). https://learn.microsoft.com/en-us/azure/key-vault/managed-hsm/about-keys-details
- Key Vault key types are RSA, EC and oct-HSM (page updated 2026-11-17). https://learn.microsoft.com/en-us/azure/key-vault/keys/about-keys

**Oracle Cloud (OCI) Vault**
- Supports "AES, RSA, and ECDSA" on FIPS 140-2 Level 3 HSMs. https://docs.oracle.com/en-us/iaas/Content/KeyManagement/Concepts/keyoverview.htm

**IBM**
- Key Protect offers symmetric root keys only. https://cloud.ibm.com/docs/key-protect?topic=key-protect-about
- Hyper Protect's GREP11 API offers `CKM_IBM_DILITHIUM`: "only the strength of Dilithium 4 round 2 is supported". That is not FIPS 204 ML-DSA. https://cloud.ibm.com/docs/hs-crypto?topic=hs-crypto-grep11-api-ref
- The page was only partly read (about 12k of 212k characters), so treat this as partly checked.

**Alibaba Cloud**
- KMS lists `ML_DSA_87` with signing algorithm `ML_DSA_SHAKE_256`, and says it "requires the post-quantum module". For HSM keys: "You must also contact Alibaba Cloud engineers to upgrade the instance image and the HSM firmware." https://help.aliyun.com/en/kms/key-management-service/user-guide/key-types-and-specifications
- A beta post-quantum machine, Chinese mainland only, names FIPS 205 without naming parameter sets. https://alibabacloud.com/help/en/kms/cloud-hardware-security-module/product-overview/gvsm-post-quantum-cipher-machine-beta

**OVHcloud**
- KMS key types are oct, RSA and EC. The page was only partly read. https://docs.ovhcloud.com/de/guides/manage-and-operate/kms/kms-usage

**Scaleway**
- UNVERIFIED (HTTP 403). https://www.scaleway.com/en/docs/key-manager/reference-content/cryptographic-details-key-manager/

## 2. The D-021 building blocks

D-021 requires containers, Kubernetes, OpenTofu, S3-compatible storage and Postgres. All three large providers (AWS, Google Cloud, Azure) are widely known to sell managed Kubernetes, object storage and managed Postgres. **This pack did not check those offerings against provider documentation, so they are UNVERIFIED here.** E0.3 confirms them when it writes the infra modules.

## 3. Owner steps

Do these after you make the decision in section 5. Nothing here is done by agents (stop conditions 6 and 7: money and credentials).

1. **Create two organization-level accounts**, one per chosen provider: an AWS Organization, a Google Cloud organization, or an Azure tenant.
   - Use a dedicated email address, kept separate from personal accounts.
   - Turn on hardware-key or app-based multi-factor authentication on the root or owner account.
   - Store the root credentials offline.
2. **Add billing** and set a budget alert. D-023 says budget is unlimited; the alert is to detect abuse, not to cap spending.
3. **Create separate accounts or projects** under each organization, matching E0.3 and D-014:
   - `sandbox`: the only one agents get;
   - `dev`, `staging` and `prod`: no agent access until E0.3 and E15.1 ask for it, each time;
   - `relay`: a separate account for the self-run OHTTP relay (D-014, E14.2).
4. **Grant agents the sandbox only.**
   - One identity, scoped to the sandbox account or project.
   - No organization-level rights, no billing rights, no access to prod.
   - Short-lived credentials where the provider supports them.
   - Hand the credential over through the app's Settings → Keys and secrets. Never paste it into chat or into the repo.
   - The exact permission set an agent asks for is drafted by E0.3 when it needs it (CLAUDE.md: "Ask for exactly what's needed and why").
5. **Do not create production KMS keys.** Production keys are created only at the key ceremony (H13).

## 4. What this pack leaves out (and why)

- **Which provider to choose:** that is your decision (section 5). It is not decided here.
- **How to sign SLH-DSA-SHAKE-256s material when no KMS supports it:** not settled by the docs. Raised as **H2-1** in `docs/owner-queue.md`.

## 5. Decision for the owner

**Decision: which provider is cloud A (hosted beta, M2) and which is cloud B (active-active by M4)?**

| Option | Pros | Cons |
|---|---|---|
| **A = AWS, B = Google Cloud** | AWS has ML-DSA-87 inside FIPS 140-3 Level 3 HSMs today. Google Cloud has ML-DSA-87 (software keys) and is the only provider with any SLH-DSA, even though it is not the D-008 parameter set. So both clouds can hold ML-DSA-87 keys for D-020. | Neither cloud offers SLH-DSA-SHAKE-256s (H2-1 still needed). Google's post-quantum keys are software-protected, not HSM-protected. |
| A = Google Cloud, B = AWS | Same pair. Starts on the cloud that has some SLH-DSA, if a future ADR found SHA2-128s acceptable for some use. | SHA2-128s does not satisfy D-008, so that advantage doesn't apply today. The beta's ML-DSA keys would be software-protected rather than HSM-protected. |
| A = AWS, B = Azure | Azure is a large, independent third provider. | Azure's KMS has no ML-DSA or SLH-DSA today, so D-020 can't be met on cloud B without a new decision. |
| Any pair that includes OCI, IBM or OVHcloud | More independence from the largest providers. | No ML-DSA-87 or SLH-DSA in their KMS today. |

**Recommendation: A = AWS, B = Google Cloud.** These are the only two documented providers that hold ML-DSA-87 in a managed KMS without special arrangements. AWS holds those keys in validated HSMs, which fits the beta, where the first production keys will live. This choice does **not** settle SLH-DSA; H2-1 must be answered before E4.1 and E15.2 can sign log heads.
