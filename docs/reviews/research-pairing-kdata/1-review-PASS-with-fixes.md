VERDICT: PASS, with 5 should-fix items to clear before the decision goes to the owner. No blockers. Reviewed docs/research/pairing-k-data.md at 68ca92a (one file, 188 lines). Line numbers refer to that file.

CONFIRMED
- Citations [A:*], [D:*], [P:*] (main 55fed50) and [TM:*], [OQ:*], ADR-0009:28 (e0.6-threat-model a5d9b5b): I read every cited line with git show. Each one says what the document claims. The owner's quote matches tasks.json HAG-33 humanQA "a", word for word.
- Outside sources, fetched and read: RFC 9180 section 9.5 ("at least 32 bytes of entropy", "not suitable for use with a low-entropy password", dictionary attack once the KEM shared secret is known) and mode_psk; RFC 8784 section 1 ("share a long secret key ... quantum secure", "stir"); WireGuard paper section 5.2 ("pre-share a single 256-bit symmetric encryption key", "more than sufficient protection"). The quotes are accurate, and line 143 correctly says that applying them to a post-quantum KEM is the author's own reasoning.
- The document decides nothing, uses only approved primitives, and puts every source it did not read under UNVERIFIED (section 4.2).

SHOULD-FIX
1. Line 103: "24 words, as the printed kit's word list does [P:155]". P:155 gives no word count, and the claim is not marked UNVERIFIED. The kit encodes k_id and k_data (512 bits), so 24 words cannot be its length. Line 60 also says the secret must come from a QR code and not be typed, which conflicts with this word-list fallback.
2. Option E misses that the kit goes stale. k_data rotates after a device compromise [A:82] and in recovery [A:154]. A kit printed earlier then holds an old k_data, so "add device from kit" fails, or forces a reprint, after any rotation.
3. Option C (the recommended one) misses two attacks:
   (a) Downgrade. If any path leaves the QR secret s out (a phone-to-web fallback, older clients, a mode chosen through the server mailbox), an attacker forces KEM-only and C falls back to A. The pairing mode and the presence of s must be bound into the transcript, with no KEM-only fallback. This should be listed in C's cons and added to the consultant questions. E13.5 already lists downgrade (P plan).
   (b) Correlated failure. In C the new device generates both s and the KEM ephemeral key with the same random generator, so a weak generator (for example in a browser) breaks both at once, and "both must fall" is not independent. In D the existing device generates s, which removes this; that is an extra pro for D the document does not give.
4. Line 168: A's con "conflicts with 'encrypted everywhere'" states the author's reading as fact. Under A the data is still encrypted, through the KEM. Line 76 handles this correctly ("suggests", "has not ruled"); the decision table should match it.
5. Phone-to-web: in C the browser shows the QR containing s. Screen sharing, remote desktop, browser extensions and video calls are everyday ways to expose it, a real cost under "photographed or screen observed" that the document does not mention.

NOTES
- Line 56: the "about 1 MB" key size comes from D-007 [D:15], not [A:142].
- Lines 39 and 144: [A:144] covers the public key going over OHTTP. That the key transfer also goes through OHTTP follows from D-014 [D:22]; cite that.
- The secret s must be regenerated whenever the QR code is shown again, not only "used once" (line 66).
- Consultant question 5 (how long the mailbox keeps messages) is a data-retention policy question and arguably the owner's call.
- Owner questions: both can be answered by a non-cryptographer, but ruling 2 (how D-009 is read) limits ruling 1 (which option), so ask ruling 2 first or present them together. The plain-language question on line 164 is yes/no and does not map to choosing among A to E. D also depends on the open owner entry E0.6-25; say so in the decision block.

NOT CHECKED
- Whether the SHAKE256 combiner is sound, and the KEM-combiner papers (marked UNVERIFIED in the document; for the consultants).
- QR capacity (ISO/IEC 18004).
- RFC 9180 sections other than 5.1 and 9.5; RFC 8784 beyond section 1 and the grep hits.
- How shipping products pair devices.
- The WireGuard text came from my own PDF stream extraction, not a rendered page; the quotes matched exactly.