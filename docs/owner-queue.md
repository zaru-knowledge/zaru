# Owner queue

Use this file for requests to the owner until the GitHub repo exists (H1). After that, use issues in `zaru-knowledge/zaru` labelled `owner-needed`, and move any open entries from here into issues.

Each entry needs:
- a number;
- the date;
- the stop condition (see `CLAUDE.md`);
- the question;
- what it blocks;
- options with pros and cons;
- a recommendation;
- once answered, the answer and its date.

## Open

### H1-1 · How to hold the crates.io `zaru` and pub.dev `zaru_flutter` names
- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification) and 4 (public, irreversible action).
- **Question:** Both registries claim a name only by publishing, and both forbid publishing only to reserve a name (https://pub.dev/policy, https://rust-lang.github.io/rfcs/3463-crates-io-policy-update.html). Publishing is hard to undo: on crates.io a publish "is generally permanent" and the code "cannot be deleted" (https://doc.rust-lang.org/cargo/reference/publishing.html); on pub.dev a package "typically cannot be unpublished or deleted", with exceptions at the moderators' discretion, such as a package published by mistake and reported within 48 hours (https://pub.dev/policy). Should we wait for the first real release, publish a minimal genuine version early, or publish placeholders?
- **Blocks:** H1 completion for those two handles.
- **Options:**
  - Wait for E12.3 and E8.10. Pro: within policy, nothing public early. Con: a name could be taken.
  - Minimal genuine early release. Pro: holds the names sooner. Con: public before H6, and it may look like squatting.
  - Placeholders. Pro: immediate. Con: violates both policies, and it is a public stub.
- **Recommendation:** wait. Details in `docs/owner/H1-registrations.md`.

### H1-2 · Paid plans for Docker Hub and GitHub
- **Date:** 2026-12-09
- **Stop condition:** 6 (money).
- **Question:** A Docker Hub organization needs at least the Team plan ($15 per user per month annual, $16 monthly; https://www.docker.com/pricing/; a minimum seat count is UNVERIFIED). GitHub rulesets and protected branches on private repos need GitHub Team ($4 per user per month; https://github.com/pricing). Approve both now, GitHub only now, or neither?
- **Blocks:** the Docker Hub namespace `zaruknowledge` (H1); merge-policy enforcement on the private repo (E0.2).
- **Options:**
  - Both now. Pro: all handles held in week 1. Con: Docker spend before any image exists.
  - GitHub now, Docker later. Pro: no early Docker spend. Con: the namespace is not held.
  - Neither. Pro: no spend. Con: E0.2 enforcement impossible while private; no Docker namespace.
- **Recommendation:** both now. Details in `docs/owner/H1-registrations.md`.

### H2-1 · No managed KMS supports SLH-DSA-SHAKE-256s
- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification); possibly 3 (binding decisions D-008 and D-020).
- **Question:** As of 2026-12-09, no provider's KMS documentation offers SLH-DSA-SHAKE-256s. Google Cloud offers only SLH-DSA-SHA2-128s, in software. AWS and Google offer ML-DSA-87. D-020 says keys live in KMS "where it supports" these algorithms, and E5.5 says "otherwise an ADR", but no doc says where SLH-DSA-SHAKE-256s keys (log heads, policy list, releases) live instead. Where should they live?
- **Blocks:** E15.2 (KMS adapters ADR), E4.1 (log head signing in production), H13 (key ceremony design).
- **Options:**
  - Cloud HSMs that customers program themselves, running a vetted SLH-DSA implementation. Pro: hardware protection, keeps D-008. Con: an HSM to operate, which D-020 tried to avoid; library vetting needed.
  - Offline or air-gapped signing machines for rarely signed items (policy list, releases), plus a separate solution for frequent log heads. Pro: strongest isolation for long-lived keys. Con: operational burden; log heads are signed often.
  - KMS-wrapped keys: the KMS encrypts the SLH-DSA key and signing runs in an isolated workload. Pro: managed key storage. Con: the private key leaves the KMS in use, which weakens "keys never leave KMS" (E5.5).
  - Wait for providers to add support. Pro: matches D-020 as written. Con: unknown timeline; blocks E4.1 in production.
- **Recommendation:** none yet. This is a security trade-off. Ask the PQ/protocol consultant (H4) for input, then decide; E15.2 records the result as an ADR. Details in `docs/owner/H2-cloud-accounts.md`.

### H4-1 · May one firm both consult (H4) and audit (H5)?
- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification).
- **Question:** CLAUDE.md and D-023 require independent review, but don't say whether a retained consultant's firm may also run the external audit. Seven firms appear on both the H4 and H5 shortlists: zkSecurity, Nethermind, Least Authority, Veridise, Trail of Bits, Quarkslab and Symbolic Software.
- **Blocks:** final choice of firms in H4 and H5.
- **Options:**
  - Strict separation. Pro: an independent audit of designs the consultant shaped. Con: shrinks an already small pool.
  - Allowed, with different teams inside the firm. Pro: larger pool. Con: weaker independence.
  - Allowed without conditions. Pro: simplest. Con: the auditor reviews its own advice.
- **Recommendation:** strict separation. The audit should test the design the consultants helped shape.

### H4-2 · BSI advises against Classic McEliece in new designs (D-007)
- **Date:** 2026-12-09
- **Stop condition:** 3 (binding decision D-007).
- **Question:** BSI's notes dated 29 Sep 2026 say Classic McEliece "should currently no longer be used in new developments". Source: https://www.bsi.bund.de/SharedDocs/Downloads/EN/BSI/Crypto/Notes_Classic_McEliece.pdf?__blob=publicationFile&v=2. The same notes also say (exact quotes):
  - BSI reports that [Wei26] (https://eprint.iacr.org/2026/1984) stated key recovery at "between 2^99 and 2^102 operations" for the parameter sets TR-02102-1 recommends, below "the security level of at least 120 bits recommended in TR-02102"; "the most recent publications in particular have not yet completed a full peer-review process"; "So far, the results do not enable a practical attack".
  - Hybrid: McEliece combined "with a further key negotiated using a classical scheme" ... "At present, such a hybrid combination with Classic McEliece therefore still provides at least the security of the classical scheme."
  - "The recommendation on Classic McEliece will be revised in the next version of TR-02102-1 ... expected to be published in early 2027."

  Not from BSI: The cited paper was revised after those notes: its eprint page shows "2026-09-11: received" and "2026-10-06: last of 5 revisions" (read 2026-12-09, version 0.5). Its current abstract says (exact; exponents written as 2^n): "First, we lower the cost of a run to 2^89 to 2^98 bit operations. If every operation is charged for the memory that it addresses, at square-root cost, a run costs 2^107 to 2^117. This is our best estimate, and it is below the cost of generic decoding with free memory. The Classic McEliece security guide charges every operation for the whole memory. Under that rule a run costs 2^117 to 2^128, against 2^159 to 2^316 for generic decoding." On key recovery: "One rests on a theorem that we prove and needs 100 to 1400 runs. The other builds on the key recovery of GIJS26 and needs a single run." And: "None of this is close to practical, and a run at full size cannot be tested." Source: https://eprint.iacr.org/2026/1984

  This queue's own reading, not BSI's: D-007 pairs McEliece with ML-KEM-1024, not with a classical scheme, so BSI's hybrid sentence does not cover D-007 directly. Should D-007 be reviewed?
- **Blocks:** nothing yet. It affects E1.1, E1.2 and E3.3 (QR pairing is designed around McEliece key size) and the E0.9 spec.
- **Options:**
  - Keep D-007 unchanged. Pro: D-007's combiner is designed so that "both must break" (D-007 rationale); whether that holds for this combiner is for the PQ consultant to confirm, and BSI did not say it. Con: goes against a national agency's current advice; BSI will revise its guidance in early 2027.
  - Ask the H4 PQ consultant for an opinion before E1.1 pins libraries. Pro: expert input before any code depends on it. Con: needs H4 first.
  - Replace or add a second code-based KEM, such as HQC once standardized. Pro: follows BSI's preference. Con: changes a binding decision; HQC standard timing unverified.
- **Recommendation:** ask the PQ consultant (option 2) before E1.1 pins libraries, then decide under H7.

### H5-1 · Will external audit reports be published?
- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification).
- **Question:** D-022 says open source everything, but doesn't cover audit reports. Firms ask about publication when quoting. Publish every report in full, publish after fixes, or keep private?
- **Blocks:** the H5 first message and contracts.
- **Options:**
  - Publish in full after fixes. Pro: fits "verify, don't trust". Con: findings stay visible.
  - Publish a summary only. Pro: less exposure. Con: weaker public assurance.
  - Keep private. Pro: no exposure. Con: at odds with the product's promise.
- **Recommendation:** publish in full once high findings are fixed. It matches D-022's reasoning and product.md.

### H6-1 · Which entity publishes and operates Zaru, and in which jurisdiction?
- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification).
- **Question:** No doc names the legal entity (the owner personally or a company) or its jurisdiction. Counsel needs it for trademark ownership, the EAR notice, GDPR roles and lawful-access exposure.
- **Blocks:** the H6 engagement, and the trademark filings' owner field.
- **Options:**
  - Owner personally. Pro: fastest. Con: personal liability, and IP not held by an entity.
  - A new company, jurisdiction chosen with counsel. Pro: limited liability, clean IP ownership. Con: setup time and cost.
  - An existing entity. Pro: no setup. Con: unknown fit.
- **Recommendation:** ask counsel to advise on entity and jurisdiction as part of H6, before the trademark filing.

## Answered

### E0.1-12 · Protected by default, or keep adding to the list?

- **Date:** 2026-12-09 (hive card HAG-59, raised by red team 2)
- **Stop condition:** 1 (clarification: security property)
- **Question (as the card shows it):** Should the merge policy flip to "everything is protected unless listed as light-review"? Three review rounds have each found more files outside the protected list that can run code or change the rules. The latest round found these, none protected today:
  - **Agent and editor config:** `.claude/`, any `CLAUDE.md` in a subfolder, `AGENTS.md`, `.mcp.json`, `.vscode/`, `.devcontainer/`, `.envrc`. A nested `CLAUDE.md` can tell agents working in that folder to skip the rules.
  - **Scripts CI will run:** `tools/`, which holds the commit check.
  - **Licence files under other names:** `LICENCE`, `NOTICE`, `COPYING`, `REUSE.toml`.
  - **More build files:** the Gradle wrapper, `.gitmodules`, `Makefile`, `Dockerfile`, Dart `build.yaml`.
  - **Docs and services:** `docs/architecture.md`, `services/common`, `services/log`.

  A list of dangerous files will keep having gaps. The alternative is to protect everything and list only what is safe. Either way, agents make the matching edit to `CLAUDE.md` under second review and red team, as its own merge policy requires for a protected path; say so if you want to make that edit yourself.
- **Blocks:** the remaining protected-path gaps of the E0.1 reviews (second review S3; red team 2 S1, S2, the S4 list, N2, N6). E0.1 is not done until this is answered and applied in its own change.
- **Options (as the card shows them):**
  - A. "Flip: protected by default": "Every change gets the second review and red team, except a short light-review list: docs prose that is not a binding or record doc, the regression app own source, and READMEs. Closes the whole class of gaps. More review work per change."
  - B. "Keep the list; add all five groups": "Closes every gap found so far. The next round may find more."
  - C. "Keep the list; add only what runs code or steers agents": "Agent and editor config, CI scripts, build files and licence names. Leaves `docs/architecture.md` and the other services under light review."
  - D. "Leave the list as it is": "No more review load. The gaps found stay open until CI (E0.2) or a later round."
- **Recommendation:** A (the card's recommended option). Each round has found a new class of file; only a default closes the class.
- **Answer (2026-12-09, owner's words):** "Flip: protected by default". The chosen option as the card showed it: label "Flip: protected by default", detail "Every change gets the second review and red team, except a short light-review list: docs prose that is not a binding or record doc, the regression app own source, and READMEs. Closes the whole class of gaps. More review work per change."
- **Agent reading:** this is option A above. Not applied on branch `e0.1-monorepo`: the flip is applied in its own follow-up change after this branch merges. That sequencing was decided by god (the hive orchestrator), not by the owner: this branch only makes `main` stricter than it is today, and the flip has to define the exact light-review list, a protected edit to `CLAUDE.md` that needs its own red team. Until that change merges, `.github/protected-paths` is unchanged and the gaps listed above stay open.

### E0.1-13 · `CLAUDE.md`'s non-protected bullet now overlaps the protected list

- **Date:** 2026-12-09
- **Stop condition:** 10 (conflict: the docs contradict each other)
- **Question:** `CLAUDE.md`'s Merge policy now lists the protected paths your answers E0.1-5, E0.1-8, E0.1-9 and E0.1-10 added, and names `.github/protected-paths` as the full list. The bullet above it still reads "**Non-protected paths** (UI, docs, examples, tooling, infra modules): auto-merge when ...". Read alone, "docs" covers `docs/implementation-plan.md`, `docs/owner-queue.md` and `docs/adr/`; "tooling" covers `.cargo/`, `rust-toolchain*`, package-manager config and manifests; "infra modules" and "UI" cover any `LICENSE*`, `.gitignore` or manifest inside `infra/` or `apps/regression/`. All of those are now protected. The agents that fixed E0.1 were told not to reword that line. How should it read?
- **Blocks:** nothing in E0.1's files; the protected bullet names the full list. Until answered, an agent that reads only the first bullet can treat a protected path as light review.
- **Options:**
  - A. Reword the bullet to "**Non-protected paths** (any path not in `.github/protected-paths`, for example UI, docs prose, examples, infra modules)". Agents make the edit under second review and red team. Pro: one rule, no overlap. Con: another protected edit to `CLAUDE.md`.
  - B. Add one sentence: "A path in the protected list is protected even if it fits a non-protected example." Pro: smallest change. Con: two bullets that still read as overlapping.
  - C. Answer it together with E0.1-12: if you flip to protected by default, both bullets are rewritten anyway. Pro: one edit. Con: the overlap stays until E0.1-12 is applied.
  - D. You make the edit yourself. Pro: your wording. Con: waits for you.
- **Recommendation:** C if you choose E0.1-12's flip, otherwise A. The flip rewrites this bullet anyway; without it, A removes the overlap in one line.
- **Answer (2026-12-09, owner's words):** "Add one sentence now". The chosen option as the card showed it: label "Add one sentence now", detail (in a code span, because it holds its own quotation marks) `"A protected path always gets the heavy review, whatever this line says." It goes into the next change on the branch.`
- **Agent reading:** this is option B above, with the card's wording of the sentence, not the wording option B shows here. Done in `CLAUDE.md`: the sentence "A protected path always gets the heavy review, whatever this line says." is added at the end of the **Non-protected paths** bullet of the Merge policy; nothing else in that file changed. E0.1-12 has since been answered ("Flip: protected by default") and is not applied on this branch; its own follow-up change may rewrite both bullets.

### E0.1-11 · Who owns the licence files and the planning records in CODEOWNERS?

- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification: security property)
- **Question:** `.github/protected-paths` protects `LICENSE*` (every licence file, at any depth), `docs/implementation-plan.md`, `docs/owner-queue.md` and `docs/adr/` (owner answer E0.1-8). Your answers to E0.1-1 and E0.1-6 give you the binding docs, `CODEOWNERS` and `.github/protected-paths`, and the Engineering team the code paths, `docs/spec/` and the rest of `.github/`. These four are neither code, spec nor CI: the licence files carry the terms set by D-022 and E0.1-3/E0.1-4; the plan holds every task's acceptance criteria; the owner queue and the ADRs record your answers. Who should `.github/CODEOWNERS` name for each?
- **Blocks:** owner lines for those four patterns in `.github/CODEOWNERS`. Until answered they have no owner line, so GitHub requests no code-owner review for them; they are still protected paths and get the heavy review.
- **Options:**
  - A. You own all four. Pro: licence terms and the record of your answers change only with your review. Con: you review every plan edit, and the owner queue changes with nearly every task.
  - B. The team owns all four. Pro: no review load for you. Con: a team member could change licence terms, or misrecord one of your answers, without you.
  - C. You own `LICENSE*`, `docs/owner-queue.md` and `docs/adr/`; the team owns `docs/implementation-plan.md`. Pro: licence terms and the record of your answers stay yours; routine plan upkeep is not held up. Con: a task's acceptance criteria can change without you (with the heavy review).
- **Recommendation:** C. Licence terms and recorded owner answers are your decisions, like the binding docs; the plan changes often and the heavy review already covers it.
- **Answer (2026-12-09, owner's words):** "You own licences, queue and records; the team owns the plan". The chosen option as the card showed it: label "You own licences, queue and records; the team owns the plan", detail "Changes to what you decided or licensed need your review. Day-to-day plan edits go to the team."
- **Agent reading:** this is option C above. Done in `.github/CODEOWNERS`: owner lines `LICENSE*`, `/docs/owner-queue.md` and `/docs/adr` with the other owner lines at the end (last match wins, so `core/LICENSE` resolves to the owner, not the team's `/core` line); a team line `/docs/implementation-plan.md`.

### E0.1-10 · Protect Yarn 1's `.yarnrc` and Bun's `bunfig.toml` too?

- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification: security property)
- **Question:** The answer to E0.1-9 protects `.npmrc`, `.yarnrc.yml` and `gradle.properties` at any depth. Two more package-manager config files can also point downloads at another registry and are not protected: `.yarnrc` (Yarn 1, the classic version) and `bunfig.toml` (Bun; `bun.lock` and `bun.lockb` are already protected). E0.1-9's option A in this file said `.yarnrc*`, which would cover `.yarnrc`; the question the owner answered named `.yarnrc.yml` only. Should either be added at any depth?
- **Blocks:** nothing now; no Node code exists yet. Decides whether a registry swap through these two files gets the heavy review.
- **Options:**
  - A. Add both (`.yarnrc`, `bunfig.toml`) at any depth. Pro: covers every registry config file for the package managers already in the list. Con: two more patterns; these files change rarely.
  - B. Add `.yarnrc` only. Pro: matches the `.yarnrc*` wording of E0.1-9 option A. Con: Bun's registry setting stays under the light review.
  - C. Add neither. Pro: no change. Con: a registry swap through either file gets only the light review.
- **Recommendation:** A. Same reasoning as E0.1-9: the manifest list already names Yarn and Bun, so their registry config files carry the same risk as `.npmrc`.
- **Answer (2026-12-09, owner's words):** "Yes, add both". Agent reading: this is option A above. Done in `.github/protected-paths`: `.yarnrc` and `bunfig.toml` added at any depth, next to `.npmrc`; the same two patterns are team lines in `.github/CODEOWNERS`.

### E0.1-9 · Protect build config files below the repo root, and package-manager config files?

- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification: security property)
- **Question:** E0.1-8 protects `.cargo/`, `rust-toolchain*`, `.gitattributes` and `.gitignore` at the repo root only (`/` anchored, as asked). The same files work below the root too: Cargo reads `.cargo/config.toml` and rustup reads `rust-toolchain.toml` from the build directory and every directory above it, and git applies a `.gitattributes` or `.gitignore` in any directory to the files under it. Package managers also read config files that are neither manifests nor lock files and can swap the registry: `.npmrc`, `.yarnrc.yml`, `gradle.properties`. Should the list protect these (a) at any depth and (b) the package-manager config files too?
- **Blocks:** nothing now. Paths under `core/` and the three protected services are covered already. The gap is the unprotected rest: for example `services/relay/.cargo/config.toml`, `apps/regression/.gitattributes` with `-diff` (hides a file's changes in review), or `apps/regression/backend/.npmrc` pointing npm at another registry.
- **Options:**
  - A. Protect both at any depth: drop the leading `/` on the four root patterns and add `.npmrc`, `.yarnrc*`, `gradle.properties`. Pro: closes the gap the red team found for every directory. Con: more PRs take the heavy review (these files change rarely).
  - B. Any depth for the four root patterns only; leave package-manager config files out. Pro: smaller change. Con: a registry swap through `.npmrc` still gets only the light review.
  - C. Keep the list as it is. Pro: none beyond less review. Con: the gap above.
- **Recommendation:** A. The red team's case for the root files holds in any directory, and these files rarely change, so the extra review cost is small.
- **Answer (2026-12-09, owner's words):** "Yes, at any depth, plus the three registry files". Agent reading: this is option A above. Done in `.github/protected-paths`: `.cargo/`, `rust-toolchain*`, `.gitattributes` and `.gitignore` lost their leading `/`, so they match at any depth; added `.npmrc`, `.yarnrc.yml` and `gradle.properties` at any depth. The three registry files are the ones the owner's question named (`.npmrc`, `.yarnrc.yml`, `gradle.properties`); this entry's option A above wrote `.yarnrc*`, which also covers Yarn 1's `.yarnrc`. Agent reading: the owner chose the three named files, so `.yarnrc` is not added; whether to add it is asked in E0.1-10.

### E0.1-7 · Do messages git writes itself pass the commit check?

- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification)
- **Question:** The commit check (E0.1-2) rejects any first line that is not `type(scope)!: description`. Git writes some messages itself: `Merge branch 'x'` (git merge), `Revert "feat: ..."` (git revert) and `fixup! ...` / `squash! ...` (git commit --fixup). Should the check accept any of these?
- **Blocks:** nothing now; the check is strict and rejects all four. Decides what E0.2's CI job accepts, and whether merge commits can land without rewording.
- **Options:**
  - A. Stay strict. Pro: one rule, no exceptions to audit; history stays uniform. Con: every merge and revert must be reworded by hand (for example `revert: feat: ...`), or merged with `--no-verify` locally.
  - B. Accept git's `Merge ...` and `Revert "..."` forms. Pro: normal git use works. Con: two extra patterns; merge messages carry no type.
  - C. B, plus `fixup!` and `squash!` locally only, rejected in CI. Pro: allows the usual fixup workflow before a rebase. Con: the hook and CI rules differ.
- **Recommendation:** A for now. Whether merge commits exist at all depends on the merge method, which is not set yet; the check can loosen when that is decided.
- **Answer (2026-12-09, owner's words):** "Stay strict". Agent reading: this is option A above. No change: `tools/git-hooks/commit-msg` already rejects `Merge ...`, `Revert "..."`, `fixup!` and `squash!` first lines.

### E0.1-6 · Who owns `docs/spec/` and the rest of `.github/` in CODEOWNERS?

- **Date:** 2026-12-09
- **Stop condition:** 1 (clarification: security property)
- **Question:** The answer to E0.1-1 gives the owner `CLAUDE.md`, `docs/decisions.md` and `.github/CODEOWNERS`, and an org team "the code paths". Three protected paths fit neither group clearly: `docs/spec/` (the protocol spec, second in authority after decisions), `.github/protected-paths` (the list that decides which changes get the heavy review) and the rest of `.github/` (CI workflows, protected by E0.1-5). Which group owns each?
- **Blocks:** owner lines for those paths in `.github/CODEOWNERS`. They are marked WAITING. Nothing else in E0.1.
- **Options:**
  - A. The owner owns all three. Pro: the spec and the protected list change the security rules, like the binding docs; a team member cannot weaken them alone. Con: the owner reviews every spec edit and every CI change, which will be frequent from E0.2 on.
  - B. The owner owns `.github/protected-paths`; the team owns `docs/spec/` and the rest of `.github/`. Pro: the list that sets review rules stays the owner's, like CODEOWNERS; routine spec and CI work is not held up. Con: a CI workflow change can still switch off a check without the owner (it does get the heavy review).
  - C. The team owns all three. Pro: one rule: only the three named binding files are the owner's. Con: the protected list, which decides review depth for every later change, is not under the owner's sole control.
- **Recommendation:** B. `.github/protected-paths` does the same job as CODEOWNERS (it decides who must review what), so it belongs with it; spec and CI changes are already caught by the heavy review.
- **Answer (2026-12-09, owner's words):** "You own protected-paths; the team owns the rest". Agent reading: this is option B above. Done in `.github/CODEOWNERS`: an owner line `/.github/protected-paths @tnghieu`, placed with the other owner lines at the end so that, under last-match-wins, it and `/.github/CODEOWNERS` resolve to the owner even after the team's `/.github/` line is enabled above them. `docs/spec/` and the rest of `.github/` belong to the team; their team lines were switched on once the team's name was given (E0.1-1, answer 2).

### E0.1-8 · Red team on E0.1: widen the protected-path list

- **Date:** 2026-12-09 (hive card HAG-16)
- **Stop condition:** 1 (clarification: security property)
- **Question:** The red-team review of E0.1 changed a root `.cargo/config.toml`, a `rust-toolchain.toml` and a `.gitattributes` without touching any protected path, so each change would get only the light review although it changes what is built or what a reviewer sees. Should the list also cover build and toolchain config, manifests and lock files, licence files and the planning docs, and should `sdk/**/keys` be widened?
- **Blocks:** completing `.github/protected-paths` (E0.1) and the checks in E0.2.
- **Answer (2026-12-09, owner's words):** "Add all of it". The chosen option as the card showed it: label "Add all of it", detail "Closes every gap found. More changes get the heavy review, docs included."
- **Agent reading:** added to `.github/protected-paths`: `/.cargo/`, `/rust-toolchain*`, `/.gitattributes`, `/.gitignore`; manifests and lock files at any depth for the package managers the layout implies (Cargo; pub; npm, yarn, pnpm and bun for the Node code; CocoaPods, Swift Package Manager and Gradle for the Flutter iOS and Android builds); every licence file (`LICENSE*`); `docs/implementation-plan.md`, `docs/owner-queue.md`, `docs/adr/`; `sdk/**/keys` widened to `sdk/**/*key*`. The owner also chose matching without regard to case: gitignore syntax cannot express it, so it is a rule in the file header and note N1 for E0.2. The question asked whether "the protected-path list in `CLAUDE.md`" should be widened, so `CLAUDE.md`'s Merge policy now names these paths and `.github/protected-paths` as the full list, matched without regard to case (branch `e0.1-monorepo`, under second review and red team). Whether the root-only files should be protected at any depth is asked in E0.1-9.

### E0.1-1 · Owner handle for CODEOWNERS

- **Date:** 2026-12-08
- **Stop condition:** 1 (clarification) and 7 (credentials/access)
- **Question:** Which GitHub handle(s) own the protected paths in `.github/CODEOWNERS`? Only yours, or also a team in `zaru-knowledge` (for example a reviewers team that agent accounts join later)?
- **Blocks:** the owner lines in `.github/CODEOWNERS` (E0.1). The file is committed with the protected paths listed as comments and no owners.
- **Options:**
  - A. Your personal handle on every protected path. Pro: simplest; only you can approve protected changes. Con: you become a bottleneck once agents have accounts.
  - B. A team, for example `@zaru-knowledge/maintainers`, with you as its only member for now. Pro: membership changes without editing CODEOWNERS (a protected file). Con: needs a team created in the org (your action).
  - C. A for `CLAUDE.md`, `docs/decisions.md` and CODEOWNERS itself; B for code paths. Pro: binding docs stay yours alone. Con: two lists to keep.
- **Recommendation:** C. Binding documents need you by D-028; code paths will need several reviewers once the merge policy runs.
- **Answer 1 (2026-12-09, owner's words):** "You for binding docs, a team for code". Agent reading: this is option C above. The owner (`@tnghieu`) owns `CLAUDE.md`, `docs/decisions.md` and `.github/CODEOWNERS`; an org team owns the code paths. Which group owns `docs/spec/`, `.github/protected-paths` and the rest of `.github/` was asked in E0.1-6: the owner owns `.github/protected-paths`; the team owns `docs/spec/` and the rest of `.github/`.
- **Second ask (2026-12-09):** the team's name, with options "I created `maintainers`", "A different name" (reply with the exact team name) and "Use `@tnghieu` for code too, for now".
- **Answer 2 (2026-12-09, owner's words):** chosen "A different name", with the note:

  > A different name
  >
  > Note: Engineering is the team name I have created on GitHub for this project.

  Agent reading: the team is Engineering; GitHub's team handle is the lowercased slug, `@zaru-knowledge/engineering`. Handle to be confirmed at first push; the team needs write access to the repo. Done in `.github/CODEOWNERS`: the WAITING lines are switched on with that handle, `/sdk/**/keys` became `/sdk/**/*key*` to match `.github/protected-paths`, and every other protected pattern that is code, spec or CI got a team line. The owner lines stay last, so under last-match-wins `CLAUDE.md`, `docs/decisions.md`, `.github/CODEOWNERS` and `.github/protected-paths` still resolve to `@tnghieu`. The owner of `LICENSE*`, `docs/implementation-plan.md`, `docs/owner-queue.md` and `docs/adr/` is not settled by these answers; asked in E0.1-11.

### E0.1-2 · Conventional-commit enforcement: tool and rules

- **Date:** 2026-12-08
- **Stop condition:** 1 (clarification: adding a tool or dependency)
- **Question:** How should conventional commits be enforced, and which types and scopes are allowed?
- **Blocks:** the "conventional commits" part of the E0.1 deliverable. Nothing enforces it yet; `CLAUDE.md` states the rule.
- **Options:**
  - A. A short in-repo shell script (regex check), used as a `commit-msg` hook locally and as a CI job in E0.2. Pro: no third-party dependency, so no supply-chain risk; easy to audit. Con: we maintain it; less polished messages than a linter.
  - B. commitlint (Node, npm dev dependencies). Pro: widely used, configurable. Con: pulls a large npm dependency tree into the repo and CI; supply-chain surface.
  - C. A Rust tool in CI (cocogitto or convco). Pro: single binary, fits the Rust core. Con: a new pinned tool to vet and install in CI.
  - D. Check only the PR title in CI and squash-merge. Pro: one check per PR. Con: needs a squash-only merge policy (also your call) and usually a third-party Action.
- **Sub-question:** allowed types. Proposal: `feat`, `fix`, `docs`, `chore`, `refactor`, `test`, `ci`, `build`, `perf`, `revert`; scope optional and free-form; `!` or a `BREAKING CHANGE:` footer for breaking changes.
- **Recommendation:** A with the proposed types. For a security product, avoiding a dependency tree outweighs the polish of commitlint.
- **Answer (2026-12-09, owner's words):** "In-repo shell script". The chosen option as the card showed it: label "In-repo shell script", detail "A short regex check used as a local `commit-msg` hook and as a CI job. No third-party dependency, easy to audit. We maintain it."
- **Agent reading:** this is option A above. The card also proposed the types `feat`, `fix`, `docs`, `chore`, `refactor`, `test`, `ci`, `build`, `perf`, `revert`, an optional scope, and `!` or a `BREAKING CHANGE:` footer for breaking changes, and said "Say so if you want a different list". The owner's answer does not mention them. Using that list, and making the scope free-form (any text without parentheses), is an agent reading of a mechanics choice, not an owner answer; the owner can change either (D-028: silence is not approval). Done in `tools/git-hooks/commit-msg`, tests in `tools/test-commit-msg.sh`. Messages git writes itself are asked in E0.1-7. After red team 2 (S3, N3) the check no longer skips comment lines and requires a printable ASCII first character of the description.

### E0.1-3 · Licence for paths D-022 does not name

- **Date:** 2026-12-08
- **Stop condition:** 1 (clarification)
- **Question:** D-022 sets Apache-2.0 for core, circuits and SDKs and AGPL-3.0 for services. Which licence covers `apps/regression/` (a Flutter app plus a Node test backend), `redteam/`, `infra/`, `docs/` and root tooling and config? Should the repo root carry a `LICENSE` file?
- **Blocks:** licence files for those paths (E0.1). Committed so far: Apache-2.0 in `core/`, `circuits/`, `sdk/flutter/`, `sdk/server/`; AGPL-3.0 in `services/`. No root `LICENSE`.
- **Options:**
  - A. Apache-2.0 for all of them, plus a root `LICENSE` (Apache-2.0) with a note that `services/` is AGPL-3.0. Pro: simple; examples and infra are freely reusable by integrators. Con: the regression test backend is service-like code under a permissive licence.
  - B. A, but the regression backend under AGPL-3.0. Pro: matches the services rule. Con: integrators copying the reference backend take on AGPL.
  - C. A, but `docs/` under CC-BY-4.0. Pro: the usual licence for prose. Con: a third licence to track.
  - D. No root `LICENSE`, only per-directory files. Pro: no ambiguity about which licence wins. Con: GitHub and scanners show the repo as unlicensed.
- **Recommendation:** A. The regression app is a reference integrators should copy freely (product.md: "a working reference"), and one permissive licence for non-service code is easiest to audit.
- **Answer (2026-12-09, owner's words):** "Apache-2.0 for all, with a root LICENSE". The chosen option as the card showed it: label "Apache-2.0 for all, with a root LICENSE", detail "Root file notes that `services/` is AGPL-3.0. Simple; integrators can copy the reference app freely. The regression test backend is service-like code under a permissive licence."
- **Agent reading:** this is option A above: Apache-2.0 for `apps/regression/`, `redteam/`, `infra/`, `docs/` and root tooling, plus a root `LICENSE` (Apache-2.0) with a note that `services/` is AGPL-3.0. Done: a `LICENSE` in each of those directories and at the root. The root file's preamble, including its sentence "Directories that carry their own LICENSE file use the licence in that file", is agent-written.

### E0.1-4 · AGPL-3.0 "only" or "or later", and per-file licence headers

- **Date:** 2026-12-08
- **Stop condition:** 1 (clarification)
- **Question:** (a) Are the services `AGPL-3.0-only` or `AGPL-3.0-or-later` (the SPDX identifier in package metadata and headers)? (b) Should every source file carry an SPDX header (`// SPDX-License-Identifier: ...`)?
- **Blocks:** nothing in E0.1 (the AGPL v3 text is the same either way); needed before the first service crate (E0.4) sets its `license` field.
- **Options (a):**
  - `AGPL-3.0-only`. Pro: terms can only change by your decision. Con: cannot combine with a future AGPL v4 project without relicensing.
  - `AGPL-3.0-or-later`. Pro: forward compatible; the FSF's suggested default. Con: a future version written by the FSF would apply without your say.
- **Options (b):** headers on every file (pro: licence stays clear when files are copied, REUSE-compliant; con: noise, a check to maintain) or directory `LICENSE` files only (pro: simple; con: copied files lose their licence).
- **Recommendation:** `AGPL-3.0-only` and SPDX headers on every source file, checked in CI (E0.2). Control over terms and clear provenance suit a "verify, don't trust" project.
- **Answer (2026-12-09, owner's words):** "only, with headers". The chosen option as the card showed it: label "only, with headers", detail "Headers checked in CI (E0.2)."
- **Agent reading:** services are `AGPL-3.0-only`; every source file carries an SPDX header. The CI check for headers belongs to E0.2.

### E0.1-5 · Are CODEOWNERS and the protected-path list themselves protected?

- **Date:** 2026-12-08
- **Stop condition:** 1 (clarification: security property)
- **Question:** `CLAUDE.md` lists the protected paths but not `.github/CODEOWNERS` or `.github/protected-paths`. Should those two files (or all of `.github/`) be protected?
- **Blocks:** completing `.github/protected-paths` (E0.1) and the checks in E0.2.
- **Threat:** if they are not protected, a PR that only goes through the light non-protected review could delete a path from the list and weaken the merge policy for every later PR.
- **Options:**
  - A. Protect `.github/CODEOWNERS` and `.github/protected-paths`. Pro: closes the gap with minimum scope. Con: CI config under `.github/` handled separately by E0.2.
  - B. Protect all of `.github/`. Pro: also covers CI workflows (already "CI and release config"). Con: issue templates and similar files get the heavy review.
  - C. Leave as is. Pro: none beyond less review. Con: the gap above.
- **Recommendation:** B, and add the line to `CLAUDE.md`'s protected list (a protected-path change you approve).
- **Answer (2026-12-09, owner's words):** "Protect all of `.github/`". The chosen option as the card showed it: label "Protect all of `.github/`", detail "Also covers CI workflows. Issue templates and similar files get the heavy review too."
- **Agent reading:** this is option B above (the card listed it first). All of `.github/` is a protected path. Done in `.github/protected-paths`. The question the owner saw said "Either yes option adds a line to the protected list in `CLAUDE.md`", so `CLAUDE.md`'s Merge policy now names all of `.github/` (branch `e0.1-monorepo`, under second review and red team).
