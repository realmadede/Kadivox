# Kadivox

Kadivox is a mobile-first companion system for controlling **supported** AI coding agents running on your own computer. Approve or deny permission requests, answer agent questions, monitor sessions and cancel work from your phone, across networks.

Kadivox does not run or host AI models and never asks for your AI provider credentials.

> **Status: Phase 00 — documentation and foundation only.** No application code exists yet. Nothing described here is implemented. See [tasks/CURRENT.md](tasks/CURRENT.md).

> This is a fresh implementation. The earlier Kadivox desktop architecture is discontinued and is not being migrated.

## Components

| Component | Path | Tech | Role |
|---|---|---|---|
| Website | `apps/web` | Next.js, TypeScript | Public site, downloads, purchase, admin portal |
| Desktop companion | `apps/desktop` | Rust (Linux first) | Local agent integrations, background service, minimal onboarding UI |
| Mobile app | `apps/mobile` | Flutter (Android, iOS) | Primary remote-control interface |
| Cloud backend | `services/cloud` | Cloudflare Workers, Durable Objects, D1, R2 | Connectivity, licensing, installers |
| Protocol | `packages/protocol` | TBD (Phase 01+) | Shared message definitions |

See [ARCHITECTURE.md](ARCHITECTURE.md), [REQUIREMENTS.md](REQUIREMENTS.md), [SECURITY.md](SECURITY.md) and the [docs/](docs) folder.

## Development workflow

1. Read [AGENTS.md](AGENTS.md) and the relevant docs.
2. Read [tasks/CURRENT.md](tasks/CURRENT.md); work only on the active phase.
3. Keep changes small; update docs when decisions change ([docs/DECISIONS.md](docs/DECISIONS.md)).
4. Run real tests and report results honestly ([docs/TESTING.md](docs/TESTING.md)).
5. Record notable changes in [CHANGELOG.md](CHANGELOG.md).

## License

Provisional proprietary notice; see [LICENSE](LICENSE). Final terms pending legal review.
