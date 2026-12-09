VERDICT: FAIL (1 blocker, 6 should-fix, 6 notes). Branch owner-pack-week1 against main. I changed nothing and contacted nobody. Plain public reads only, without the project name.

BLOCKER
1. docs/owner/H4-crypto-consultants.md:99, 103 and docs/owner/H5-external-audits.md:96, 100. The H4 recommendation rests on a false statement. Line 99 says neither zkSecurity nor PQShield "is on the shortlist as a STARK auditor for H5", but zkSecurity is row 1 of H5 Shortlist A (H5:13) and in the H5 recommendation (H5:96). So H4 recommends zkSecurity as consultant, H5 recommends it as auditor, and owner-queue H4-1 (line 51) recommends strict separation. These conflict. H4:103 ("keep Trail of Bits free for H5") also assumes an H4-1 answer the owner has not given. How I confirmed: read all three files side by side.

SHOULD-FIX
2. owner-queue.md:62-71 (H4-2) and H4:9-13: the BSI summary leaves out facts the owner needs for D-007. I read the PDF. The date (29 Sep 2026) and the quote "should currently no longer be used in new developments" are correct. Not carried over: (a) BSI's literature list cites [Wei26], which claims key recovery at 2^99 to 2^102 for the recommended parameter sets. That is below BSI's own 120-bit target, though not yet peer reviewed. (b) BSI's hybrid statement is about a hybrid with a CLASSICAL scheme ("provides at least the security of the classical scheme"). The draft turns this into "the other scheme's security", and queue line 68 says "keeps ML-KEM security". That reasoning may hold for Zaru's combiner, but it is not what BSI wrote. (c) BSI will revise TR-02102-1 in early 2027.
3. H4:39 and H5:26: the Symbolic Software evidence URL https://symbolic.software/blog/2026-03-07-cryptographic-hygiene/ returns 404. The blog index has no such post. The "Rust PQ audit work" claim is unsupported as cited. This firm is in the H4 recommendation.
4. owner-queue.md:31 (H1-2) and H1:58, 61: money claims stated as fact that I could not find at the cited sources. "From 2 seats" is not on docker.com/pricing; the Team $15 annual / $16 monthly and Business $24 prices ARE there. "Docker orgs can't enforce 2FA without SSO" is not on docs.docker.com/security/2fa/. The npm paid plan at "$7 per member per month" (H1:46) is not on the cited npm page. Confirmed: GitHub Team is $4 per user per month, and rulesets on private repos need Pro, Team or Enterprise; organizations need a Docker Team plan or higher; the namespace is permanent.
5. H6:21, the cover message: "using only post-quantum and hash-based cryptography" is wrong. Compatibility mode issues ES256 tokens (D-012), and the brief's own line 47 says so. This matters for the export question.
6. H4:66 and H5:51, the ready-to-send messages. They offer to share "our architecture and decision log under NDA or publicly" (H5: "now"). The owner has not decided to share docs before H6/H12 (H6:13 says keep the repo private), and an NDA is a commitment. H4:56 also discloses that "Engineering is done by AI agents"; the owner has not chosen to tell outsiders that. Make both bracketed owner choices.
7. owner-queue.md:20 (H1-1): "Published versions are permanent" overstates pub.dev. pub.dev/policy allows exceptions, including unpublishing a package published by mistake if asked within 48 hours. crates.io is accurate: the Cargo docs say a publish "is generally permanent" and "cannot be deleted".

NOTES
8. H1:77: the quote "currently required" does not appear; the Cargo page says "(required for now)". Same meaning.
9. H4:19: the paper (2024/1161) says the PROVABLE security is 21 to 63 bits below the conjectured security. The draft says the deployed parameters were "below their conjectured security".
10. H5:18: the OSV page names Cantina (an audit of SP1 v1.0.0) but not Zellic. The row is already marked UNVERIFIED.
11. H6:153: fcc.gov/calea returned 403 and is not marked UNVERIFIED. EUIPO, JPO and Scaleway (also 403) are marked.
12. H5:24: the Open Quantum Safe page dates the Trail of Bits liboqs review to 2024. The publications list gives the report as Apr 2025. Consistent enough.
13. Structure is OK. All five H files end with a "Decision for the owner" block that has options, pros, cons and a recommendation. Names match D-001 exactly; `.dev` is correctly attributed to the plan row.

VERIFIED AT THE SOURCE (correct as drafted)
- BSI date and quote.
- pub.dev rule: "may not be published solely to reserve a name".
- crates.io RFC 3463: "exists only to reserve a name for a prolonged period of time ... without having any genuine functionality".
- Cargo: names are first come, first served; a crate cannot be deleted. The Rust blog says the first release must be published manually before trusted publishing works.
- GitHub $4 Team plan and rulesets.
- Docker Team and Business prices, organizations need Team, namespace permanent, one recovery code, the DSOS "no pathway to commercialization" rule.
- npm: the org name becomes the scope. Dart: transfer to a publisher can't be reversed. .dev is on the HSTS preload list.
- AWS KMS: ML_DSA_44/65/87, FIPS 140-3 Level 3 HSMs, RAW up to 4 KB, EXTERNAL_MU differs from HashML-DSA, no SLH-DSA.
- Google Cloud KMS: PQ_SIGN_ML_DSA_87 and SLH_DSA_SHA2_128S (plus the pre-hash variant) are listed under the "software" tab only, not "hsm". The blog post dated July 28, 2026 announces general availability. Only standalone (non-hybrid) signatures are supported.
- Azure Managed HSM supports only RSA, EC and AES keys; Key Vault key types are RSA, EC and oct-HSM.
- EAR §742.15(b)(1) and (b)(2) as quoted, including crypt@bis.doc.gov and enc@nsa.gov and re-notifying when the location changes. The §772.1 definition matches. §740.17 self-classification report due February 1.
- eprint titles and authors: 2025/1993 is Garreta (Nethermind), Mohnblatt (zkSecurity) and Wagner. 2023/1071 is as stated. 2025/2046 disproves the up-to-capacity conjectures. 2026/782 and 2026/2424 are proximity-gap counterexamples. 2024/039 is X-Wing.
- Firm evidence: zkSecurity Stwo-Cairo (Aug 6 2025) and OpenVM 2.0 (Jun 9 2026, includes the recursive verifier). Veridise RISC Zero (96 person-weeks). Trail of Bits Miden blog (Sep 18 2026), the SLH-DSA post, and go-qrllib (Jul 2026) and StarkEx diff (Aug 2025) in its publications list. Quarkslab CVE-2024-54137. pereq ProVerif/CryptoVerif work. Symbolic crucible repo. PQShield NCSC page. Nethermind ZK audit page.
- Link check: 133 cited URLs. 126 returned 200 or 202, 1 returned 404 (Symbolic), 6 returned 403 (EUIPO x2, JPO, Scaleway, FCC: all marked UNVERIFIED except FCC).

NOT CHECKED
- Page contents (only that the link loads) for: OCI, IBM, Alibaba and OVH KMS; Least Authority, Cure53, X41 and NCC report PDFs; PQShield CRYPTREC PDF; the GDPR, e-Evidence, IPA, TOLA and CALEA texts; ICANN pages; USPTO and WIPO fees; Apple and Google Play export pages.
- The Trail of Bits QRL PDF: I could not extract its text, so "ML-DSA and XMSS" is unconfirmed.
- Name availability: I made no availability lookups, by design.