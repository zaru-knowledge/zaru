# H6 · Brief for counsel

Owner task H6: counsel covering (1) a trademark search in the US, EU and JP, (2) the EAR §742.15(b) notice before the first public release, and (3) a privacy and lawful-access review. Needed before the repo goes public.

Prepared 2026-12-09 by an agent. **This is not legal advice.** It collects the official texts counsel should start from, each with its URL, and the project facts counsel needs. Items marked UNVERIFIED were seen only in a search summary, or could not be read. Counsel confirms everything.

## Owner steps

1. **Choose and engage counsel.** The decision is at the end of this file. Engaging counsel is spending (stop condition 6) and outside contact, which only you do (H11).
2. **Send counsel the cover message** below, with this brief. [Owner choice: whether to also send `docs/decisions.md`, `docs/architecture.md` and `docs/product.md`, and on what terms. These are not public yet (step 5 keeps the repo private).]
3. **Answer H6-1** (who publishes and operates Zaru, and from where) before or with the engagement. Most answers below depend on it.
4. **Relay counsel's answers back.** Agents record them; lasting rules go to `decisions.md` through H7.
5. **Keep the repo private** until counsel has cleared items 1 and 2. Making it public is H12.

## Cover message (ready to send; fill the brackets)

> Subject: Engagement request: trademark clearance, US encryption export notice, privacy review for an open-source cryptography project
>
> Hello [name],
>
> I'm starting an open-source software project called Zaru: anonymous sign-in and end-to-end encrypted storage for app developers, built on post-quantum and hash-based cryptography. An optional compatibility mode also issues standard ES256 (elliptic-curve) tokens, documented as classical security only. It also includes a hosted service that stores only client-encrypted data and is designed to be unable to identify its users. Source code will be published under Apache-2.0 and AGPL-3.0. Packages will go to npm, pub.dev, crates.io and Docker Hub, and mobile apps through the Apple and Google stores. The planned domain is zaruknowledge.com.
>
> Before the repository goes public I need advice on three things:
> 1. trademark clearance for "Zaru" in the US, EU and Japan, and a filing recommendation;
> 2. US export controls: whether, when and how to send the 15 CFR §742.15(b) notification, and what the app-store export questions require;
> 3. a privacy and lawful-access review of the hosted service (GDPR, CLOUD Act, EU e-Evidence, UK IPA, Australia TOLA, CALEA).
>
> A short brief with the facts and the official sources is attached. The entity and jurisdiction are [answer to H6-1]. Could you tell me whether you can take this on, who would work on it, your rates and a rough timeline?
>
> Thanks,
> [owner]

## Facts counsel needs

- **What is published.** Source code in a public repo:
  - Apache-2.0 for the core, circuits and SDKs; AGPL-3.0 for the services (D-022);
  - compiled packages on npm (`@zaru`), pub.dev (`zaru_flutter`), crates.io (`zaru`) and Docker Hub (`zaruknowledge/emulator`) (D-001);
  - mobile builds through TestFlight and app stores (H3).
- **Cryptography used** (D-005 to D-009):
  - SHAKE256 (FIPS 202);
  - ML-KEM-1024 (FIPS 203) plus HQC-5 (FIPS 207, not yet final; D-007 as changed on HAG-18, replacing Classic McEliece), joined by a SHAKE256 combiner the project specifies;
  - SLH-DSA (FIPS 205) and ML-DSA-87 (FIPS 204);
  - AES-256-GCM-SIV (RFC 8452) and Argon2id (RFC 9106);
  - STARK zero-knowledge proofs built on published research;
  - lattice-based private information retrieval (PIR) from published research;
  - Oblivious HTTP (OHTTP, RFC 9458) with a custom post-quantum HPKE key encapsulation.
  - The compatibility mode also issues ES256 tokens.
- **Hosted service** (architecture.md):
  - stores padded ciphertext only, at random addresses;
  - sign-in is a zero-knowledge proof, so the service can't tell which user signed in;
  - IP addresses are hidden by an OHTTP relay, which is to be run by an independent organization by public launch (D-014);
  - in compatibility mode the issuer sees a per-app pseudonym, the app and the time (D-003);
  - the service holds no key that decrypts user data;
  - it runs on two cloud providers (D-021; see H2).
- **Recovery.** A printed kit only; the operator can't recover accounts (D-015).
- **Name.** From the three wise monkeys. D-001 records a known risk: in modern Japanese, ザル also means "colander" or "full of holes".

## Item 1 · Trademark search (US, EU, JP)

**Official search tools**

| Jurisdiction | Tool | URL |
|---|---|---|
| US | USPTO Trademark Search | https://tmsearch.uspto.gov/ (about: https://www.uspto.gov/trademarks/search) |
| EU | TMview (EUIPO and national offices; "no legal effect", per EUIPO) | https://www.tmdn.org/tmview/ ; https://www.euipo.europa.eu/en/trade-marks/before-applying/availability |
| JP | J-PlatPat (INPIT), English search | https://www.j-platpat.inpit.go.jp/s0000/en |

**Classes to consider**
- Nice Classification, 13th edition, version 2026:
  - Class 9: downloadable software;
  - Class 42: software as a service and software design.
  - https://nclpub.wipo.int/enfr/?class_number=9 and https://nclpub.wipo.int/enfr/?class_number=42
- Classes 38 and 45: whether they apply is for counsel.

**Official fees**
- USPTO: $350 per class, base application. https://www.uspto.gov/learning-and-resources/fees-and-payment/uspto-fee-schedule
- EUIPO: €850 for one class, €50 for the second, €150 for each further class. UNVERIFIED (page not fetched directly). https://www.euipo.europa.eu/en/trade-marks/before-applying/fees-payments
- JPO: application ¥3,400 + ¥8,600 per class; registration ¥32,900 per class. UNVERIFIED. https://www.jpo.go.jp/e/system/process/tesuryo/hyou.html
- Madrid Protocol: basic fee 653 CHF, plus a fee per designated member. https://www.wipo.int/en/web/madrid-system/how_to/file/fees

**Questions for counsel**
1. Is "Zaru" clear to use and register for classes 9 and 42 in the US, EU and JP?
2. Should the filing be the word mark alone, or "Zaru Knowledge" too?
3. National filings, or a Madrid filing?
4. Does the Japanese "colander" meaning affect registrability or risk in JP?

## Item 2 · EAR §742.15(b) notice

**What the current text says** (eCFR, read 2026-12-09)
- Source: https://www.ecfr.gov/current/title-15/subtitle-B/chapter-VII/subchapter-C/part-742/section-742.15
- (b)(1): publicly available encryption source code classified 5D002 "is not subject to the EAR", subject to (b)(2).
- (b)(2): notification is required only for source code "that provides or performs 'non-standard cryptography'".
  - The notice gives "the internet location (e.g., URL or internet address) of the source code", or a copy.
  - It goes to **crypt@bis.doc.gov** and **enc@nsa.gov**.
  - It is sent again each time the location changes.
- That narrowing to non-standard cryptography came from the 2021 rule, 86 FR 16482: https://www.govinfo.gov/content/pkg/FR-2021-03-29/html/2021-05481.htm
- **Timing:** the current text states no explicit deadline. UNVERIFIED whether guidance sets one.

**Definition of "non-standard cryptography"** (§772.1, https://www.ecfr.gov/current/title-15/subtitle-B/chapter-VII/subchapter-C/part-772/section-772.1)
- "proprietary or unpublished cryptographic functionality, including encryption algorithms or protocols that have not been adopted or approved by a duly recognized international standards body (e.g., IEEE, IETF, ISO, ITU, ETSI, 3GPP, TIA, and GSMA) and have not otherwise been published."

**Published software and object code**
- §734.3(b)(3) and its Note: https://www.ecfr.gov/current/title-15/part-734/section-734.3
- §734.7: https://www.ecfr.gov/current/title-15/part-734/section-734.7
- §734.17(b): https://www.ecfr.gov/current/title-15/part-734/section-734.17
- Together they say: object code is not subject to the EAR when its source meets §742.15(b).

**License Exception ENC** (§740.17, https://www.ecfr.gov/current/title-15/part-740/section-740.17)
- Mass-market items need classification or self-classification first.
- The annual self-classification report is due by **February 1**.
- BIS overview: https://www.bis.gov/learn-support/encryption-controls

**Hosted service**
- BIS advisory opinions on cloud computing: https://www.bis.gov/learn-support/advisory-opinions (2009, 2011 and 2014 opinions).
- Their holdings are UNVERIFIED: the PDFs are scans this pack could not read.

**App stores**
- Apple:
  - limited to encryption in the operating system: "No documentation required";
  - industry-standard algorithms not provided by the operating system: a French encryption declaration, needed only for distribution in France;
  - "proprietary encryption algorithms not accepted by international standard bodies": a US CCATS plus the French declaration.
  - https://developer.apple.com/help/app-store-connect/reference/app-information/export-compliance-documentation-for-encryption/
  - Info.plist key `ITSAppUsesNonExemptEncryption`: https://developer.apple.com/documentation/bundleresources/information-property-list/itsappusesnonexemptencryption
- Google Play treats downloads outside the US as exports. Wording UNVERIFIED. https://support.google.com/googleplay/android-developer/answer/113770

**Questions for counsel**
1. Do any parts of the code count as "non-standard cryptography"? Candidates:
   - the project-specified SHAKE256 KEM combiner;
   - the custom HPKE key encapsulation;
   - the STARK circuits;
   - lattice PIR.
   NIST FIPS documents are not from a listed international body; do they count as "otherwise been published"?
2. If a notice is needed: when, and with what URL? Before the first push of the public repo, or at the same time?
3. What classification and reporting apply to the compiled packages, the Docker image and the mobile apps under §740.17? What should the answers to Apple's and Google's export questions be?
4. Does running the hosted service, or the OHTTP relay arrangement, raise export questions?

## Item 3 · Privacy and lawful-access review

**Sources** (all for counsel to confirm)
- **GDPR Recital 26:** pseudonymised data that can be re-linked is personal data; anonymous data is out of scope. https://eur-lex.europa.eu/eli/reg/2016/679/oj/eng
- **EDPB Guidelines 01/2025 on pseudonymisation.** https://www.edpb.europa.eu/system/files/2025-01/edpb_guidelines_202501_pseudonymisation_en.pdf
- **CJEU C-413/23 P, EDPS v SRB** (4 Sept 2025): data may not be personal for a recipient who cannot reasonably re-identify it. https://curia.europa.eu/site/upload/docs/application/pdf/2025-09/cp250107en.pdf
- **EDPB draft guidelines 02/2026 on anonymisation.** Status UNVERIFIED. https://www.edpb.europa.eu/system/files_en?file=2026-09%2Fedpb_guidelines_202602_anonymisation_v1_en_0.pdf
- **US CLOUD Act:** disclosure "regardless of where the company stores the data". https://www.justice.gov/criminal/criminal-oia/regarding-cloud-act-executive-agreements
- **EU e-Evidence Regulation 2023/1543:** applies from 18 August 2026. https://eur-lex.europa.eu/eli/reg/2023/1543/oj/eng
- **UK Investigatory Powers Act:**
  - s.253, technical capability notices, including "removal of electronic protection": https://www.legislation.gov.uk/ukpga/2016/25/section/253
  - Code of practice, which limits this to protection "applied by or on behalf of" the operator: https://www.gov.uk/government/publications/notices-regime-code-of-practice/notices-regime-code-of-practice-accessible
  - 2024 amendments: https://www.legislation.gov.uk/ukpga/2024/9
- **Australia TOLA Act:** s.317ZG bars requiring a "systemic weakness". https://www.homeaffairs.gov.au/about-us/our-portfolios/national-security/lawful-access-telecommunications/assistance-and-access-limitations-safeguards
- **US CALEA:**
  - 47 U.S.C. §1002(b): the requirements do not apply to "information services"; carriers are not responsible for decrypting customer-encrypted traffic unless the carrier provided the encryption and holds the means to decrypt. https://www.govinfo.gov/content/pkg/USCODE-2023-title47/html/USCODE-2023-title47-chap9-subchapI-sec1002.htm
  - FCC page: https://www.fcc.gov/calea (UNVERIFIED: returned 403, could not be read)

**Questions for counsel**
1. Under GDPR, is the operator a controller or processor for:
   - per-app pseudonyms;
   - nullifiers;
   - ciphertext;
   - compatibility-mode logs?
   Do the C-413/23 P reasoning and the planned design make any of these non-personal for the operator? What privacy notice and records are still needed?
2. What must the operator do when served under the CLOUD Act, e-Evidence, the UK IPA or TOLA, given that it holds no decryption keys and cannot identify users? Could a technical capability notice require changing the design?
   - This is an existential risk to D-002. Any such risk must come back to the owner. It is not for agents to decide.
3. Is any part of the service a CALEA "telecommunications carrier", or is it an information service?
4. What do the AGPL services and the planned relay agreement (H9) need in privacy terms?
5. Which jurisdiction should the operating entity and the servers be in, given the above? (Links to H6-1.)

## What this pack leaves out (and why)

- **Who the publishing and operating entity is, and in which jurisdiction.** No doc says. It changes every answer above. Raised as **H6-1**.
- **Which law firm to use.** That is your decision. This pack lists no firms: the task asked for a brief, not a shortlist.

## Decision for the owner

**Decision: how to source counsel for the three items.**

| Option | Pros | Cons |
|---|---|---|
| **One firm with IP, export-control and privacy practices in the US, with EU and JP associates** | One engagement, one consistent view; trademark, export and privacy answers interact (entity, jurisdiction) | Higher rates; generalists may know less about cryptography export details |
| Specialists per item (a trademark firm, an export-control lawyer, a privacy counsel) | Deepest expertise per item | Three engagements to run through H11; answers may not line up on entity and jurisdiction |
| Trademark search only now; export and privacy later | Fastest, least spend now | The EAR question must be settled before the repo goes public anyway; privacy answers may change the design, so late is costly |

**Recommendation: one firm with all three practices.** The three answers depend on the same H6-1 facts. One firm keeps them consistent, and you have one channel to manage under H11. Ask for a cryptography export specialist on the team.
