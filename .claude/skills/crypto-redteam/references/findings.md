# Writing a crypto red-team finding

A finding is a claim another agent must be able to check without trusting
you. Write it so a reviewer can reproduce it, or show it wrong, from the text
alone.

## Format

```
### <ID>: <one-line claim>

- Severity: break | weakness | unspecified | note
- Where: <file:line at commit <sha>> or <spec file §section> or <ADR / D-row>
- Guarantee at stake: <G1..G5, L2, L3 (threat-model §6)>, <D-xxx>, <OP-x>
- Attacker: <threat-model §5 actor> controlling <what>
- Attack: numbered steps, concrete enough to run
- Result: what the attacker gains, stated as a broken property
- Evidence: <failing test path | vector | dudect output | model + lemma + trace
  | "argument only">
- Sources: <standard §section or table>, <paper (venue year) §section or
  theorem>, each with the exact version read (FIPS edition, RFC number,
  ePrint id and revision, library version and commit)
- Fix options: approved primitives only; for each, what it costs and which
  guarantee it keeps. If every fix needs a changed decision or a weaker
  promise, say so: the fix goes to the owner (stop conditions 3, 9)
- Not covered: what this finding did not check
```

## Severity

- **break**: a reproducible attack that defeats a stated guarantee or a D-row
  under the stated threat model. Blocks the merge (CLAUDE.md merge policy).
  Once fixed, the attack becomes a permanent regression test.
- **weakness**: a security argument that does not hold as written (a missing
  bound, an assumption the source does not give, a margin below the floor),
  with no full attack yet. Blocks until answered.
- **unspecified**: the docs do not settle a point the security depends on.
  Name who settles it (usually E0.9) and raise it per D-028 if no task owns it.
- **note**: hardening or clarity, no security claim depends on it.

## What a finding must cite

1. **The Zaru text it tests**: the exact file and line (code at a commit, or
   spec section), and the D-row, ADR or guarantee it puts at risk.
2. **A primary source for every technical claim**: the standard with section
   or table (FIPS 202, 203, 205; NIST SP 800-185, 800-227, 800-90A/B/C;
   RFC 8452, 9106, 9180, 9458, 9162), or the peer-reviewed paper with venue,
   year and the section or theorem used. Blog posts, vendor pages and model
   memory are not primary sources; they may point to one.
3. **Numbers quoted, not recalled.** A bound, limit or level is copied from
   the source with its location. If you could not open the source, write
   "not checked" next to the number.
4. **Assumptions matched.** When a paper's theorem is used, say which of its
   assumptions hold here (model, variant, parameter set, encoding), and which
   do not or were not checked.
5. **Reproduction.** For a break: the test, vector, script or model that
   shows it, committed under `redteam/` once E13.1 sets the layout, or
   attached to the review file until then.

## What a finding must not do

- Propose an off-list primitive, a weaker developer option or a "temporary"
  bypass (D-045; stop condition 9).
- Quote the implementer's notes as evidence that something is safe.
- Include secrets, keys, local paths, machine or person identifiers.
- Name the project or the owner in any request to an outside service.

## Report wrapper

Start the review file with: task id, commit reviewed, brief used, checklist
sections covered and not covered, tools and versions run. End it with a
verdict: **PASS** (no break, no open weakness), **FAIL** (at least one break
or weakness), or **BLOCKED** (unspecified points stop the review), and the
list of findings by ID.
