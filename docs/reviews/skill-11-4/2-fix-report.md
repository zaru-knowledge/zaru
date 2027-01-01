# Fix report 1: PR #21 (checklist 11.4 follows the D-007 test-build rule, card HAG-18)

Fixes for `1-review.md` (second review, PASS) and `1-redteam.md` (crypto red team 1, FAIL), both merged into `skill-11-4` first. Item 11.4 was rewritten from the red team's suggested wording (section 4) and the orchestrator's list of what it must cover. `C` is `.claude/skills/crypto-redteam/references/checklist.md`. Item 11.4 runs `C:317-343` at this fix commit.

| Finding | Fix | Where |
|---|---|---|
| RT-1 is a public beta a test build? | Decided by the owner on HAG-18 (2027-01-01T20:41:41Z): "Betas allowed, contained" (option detail "betas may use ML-KEM alone, labelled to users, with separate keys from production, and their data is re-protected with the full pair when HQC ships"). The test-build bullet now says "public betas included". A new bullet makes a beta reaching real users a finding if it is unlabelled to them, shares any key with production, or has no path that re-protects its data with the full pair. The same rule is added to D-007 (a binding row), `CLAUDE.md:19`, owner-queue `:226` and plan E1.2 (`:97`), whose mechanics stay marked "agent reading of the HAG-18 answer, pending review". (Fix 2; first written as a pending marker in fix 1.) | `C:327-328`, `C:334-337` |
| RT-2 / S-1 "release" contradicts itself | The stem asks about "a configuration that can reach production". The production bullet says "a production release of a client or SDK". No sentence says "a release" without qualification. | `C:319-322` |
| RT-3 trigger narrower than D-007 | The production bullet names every party: a production release of a client or SDK, a server, a gateway, a relay, or a signed policy list that production trusts. | `C:321-323` |
| RT-4 unmarked id; "clearly marked" | "Clearly marked" means its own suite id, carried and authenticated as in 11.1. Reusing the hybrid id is also a finding under 3.1 (review N-1). An unmarked single-KEM id is a finding in any build. | `C:329-331`, `C:338` |
| RT-5 downgrade to the test id | A finding in any build: "a negotiation in which a peer that offers the hybrid can end on the test id (11.3)". | `C:339-340` |
| RT-6 beta list signed with a production key | Production refuses the test id in code, "whatever a policy list or a peer says". A policy list naming the test id and signed by a key production trusts is a finding. | `C:323-324`, `C:340-341` |
| RT-7 / S-2 sunset | Any use of the test id once FIPS 207 is final is a finding. The reviewer records FIPS 207's status on the review date from [FIPS207]. | `C:341-343` |
| RT-8 negative test | The reviewer asks for a negative test: a production client, server and gateway each reject a handshake and an envelope carrying the test id. | `C:325-326` |
| RT-9 key and domain separation | The test build needs its own key-derivation label. No ML-KEM key pair, and no data sealed under the test id, is reused in or carried into hybrid or production use. | `C:331-333` |
| N-1 reference to 3.1 | Added: reusing the hybrid id is a finding under 3.1. | `C:330-331` |

Sources: D-007 only. The plan's mechanics, which are marked as agent reading pending review, are not cited. What the checklist now asks (own suite id, own label, refusal in code, negative test) are review questions that follow from D-007's "clearly marked; production refuses it". They do not bind the design: E1.2 and E1.5 still decide how.

The change record row in `docs/reviews/skill-hqc/0-change.md` (Follow-up) points here.
