# Contributing

Kadivox is proprietary (see [LICENSE](LICENSE)); contributions are by invitation until terms are finalized.

## Conventions

- Read [AGENTS.md](AGENTS.md) and [tasks/CURRENT.md](tasks/CURRENT.md) first. Work only on the active phase.
- Small, focused changes; one concern per pull request.
- Keep component boundaries: `apps/web`, `apps/desktop`, `apps/mobile`, `services/cloud`, `packages/protocol`.
- Languages: TypeScript (web, cloud), Rust (desktop), Dart/Flutter (mobile). Use each ecosystem's standard formatter and linter.
- Add dependencies only with written justification in the PR.
- No secrets in commits. Use `.env.example` for documented variables.
- Commit messages: imperative, concise (e.g. `docs: clarify pairing recovery`).
- Update docs and [CHANGELOG.md](CHANGELOG.md) with behavior or architecture changes; add an ADR in [docs/DECISIONS.md](docs/DECISIONS.md) for architectural decisions.
- Tests are required per [docs/TESTING.md](docs/TESTING.md). Report real results only.
- Security-sensitive changes require review against [SECURITY.md](SECURITY.md).
