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


## Answered

_None._
