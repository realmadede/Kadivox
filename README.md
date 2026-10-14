# Kadivox

Kadivox is a mobile-first companion system for securely monitoring and remotely approving local AI coding agents across networks. Approve or deny permission requests, answer agent questions, monitor sessions, and cancel work from your phone without exposing credentials or executing remote shells.

Kadivox does not run or host AI models and never asks for your AI provider credentials.

> **Status: Phase 05 (Flutter Mobile Core) Complete.** Desktop Rust daemon, Cloudflare Durable Object relay, and Flutter mobile client implemented and verified across 90 automated tests and real Claude Code CLI sessions. Preparing for Phase 06 (Cryptographic Device Pairing & Production Authorization). See [tasks/CURRENT.md](tasks/CURRENT.md).

## Components

| Component | Path | Tech | Role |
|---|---|---|---|
| Desktop core | `apps/desktop` | Rust (Linux first) | Background service daemon, local agent hooks, fail-closed approval FSM, Axum loopback |
| Mobile app | `apps/mobile` | Flutter (Android, iOS) | Companion remote-control interface, Material 3 design, reactive approvals |
| Cloud relay | `services/cloud` | Cloudflare Workers, Durable Objects, D1 | WebSocket hibernation relay, tenant isolation, session routing |
| Protocol contracts | `packages/protocol` | TypeScript, Zod | Kadivox Protocol v1 contracts, 64 KiB framing, RFC 8785 canonical action digests |
| Website | `apps/web` | Next.js, TypeScript | Public site, downloads, admin portal (Phase 08) |

See [ARCHITECTURE.md](ARCHITECTURE.md), [REQUIREMENTS.md](REQUIREMENTS.md), [SECURITY.md](SECURITY.md) and the [docs/](docs) folder.

## Development workflow

1. Read [AGENTS.md](AGENTS.md) and the relevant docs.
2. Read [tasks/CURRENT.md](tasks/CURRENT.md); work only on the active phase.
3. Keep changes small; update docs when decisions change ([docs/DECISIONS.md](docs/DECISIONS.md)).
4. Run real tests and report results honestly ([docs/TESTING.md](docs/TESTING.md)).
5. Record notable changes in [CHANGELOG.md](CHANGELOG.md).

## License

Provisional proprietary notice; see [LICENSE](LICENSE). Final terms pending legal review.
