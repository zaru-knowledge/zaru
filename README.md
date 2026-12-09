# Zaru

**See no user, hear no query, speak no secret.**

Zaru provides anonymous, zero-knowledge sign-in and private encrypted storage for apps, and none of it relies on number theory. The server can't tell who signed in, what they stored, or what they read. The name comes from the three wise monkeys: Mizaru, Kikazaru, Iwazaru.

Status: planning. The first SDK is Flutter (iOS, Android, Web).

| Doc | What it is |
|---|---|
| [docs/decisions.md](docs/decisions.md) | Binding decisions |
| [docs/owner-queue.md](docs/owner-queue.md) | Open questions for the owner (until GitHub issues exist) |
| [docs/architecture.md](docs/architecture.md) | System design and open protocol problems |
| [docs/implementation-plan.md](docs/implementation-plan.md) | Epics, tasks, dependencies, milestones |
| [docs/product.md](docs/product.md) | Product, integration modes, pricing meters |
| [CLAUDE.md](CLAUDE.md) | Operating rules for agents |

## Repo layout

| Path | What goes there | Licence |
|---|---|---|
| `core/` | Rust workspace: the shared core (`zaru` crate) | Apache-2.0 |
| `circuits/` | STARK circuits | Apache-2.0 |
| `services/` | Server-side services | AGPL-3.0 |
| `sdk/flutter/` | `zaru_flutter` package | Apache-2.0 |
| `sdk/server/` | Rust and Node server SDKs | Apache-2.0 |
| `apps/regression/` | Regression app (D-025) | pending (owner queue E0.1-3) |
| `redteam/` | Red-team harness (D-024) | pending (owner queue E0.1-3) |
| `infra/` | Cloud-neutral infra modules | pending (owner queue E0.1-3) |
| `docs/` | Decisions, plan, architecture, spec | pending (owner queue E0.1-3) |

Protected paths are listed in [.github/protected-paths](.github/protected-paths).

Licences: Apache-2.0 for the core, circuits and SDKs; AGPL-3.0 for the services.
