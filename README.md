# Kadivox

[![CI](https://github.com/realmadede/Kadivox/actions/workflows/ci.yml/badge.svg)](https://github.com/realmadede/Kadivox/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

Kadivox is a free, open-source, mobile-first companion system for securely monitoring and remotely approving local AI coding agents across networks. Review bounded tool previews, verify RFC 8785 SHA-256 action digests, and approve or block permission prompts from your phone—without sharing AI provider credentials or exposing remote shells.

Kadivox never hosts AI models and never asks for your AI provider API keys.

> **Status: Phase 05.1 Complete (MIT Open Source).** Rust desktop daemon, Cloudflare Durable Object hibernation relay, and Flutter mobile client hardened and verified across automated TypeScript, Rust, and Flutter test suites plus live Claude Code CLI integration tests. Next milestone: **Phase 06 (Cryptographic Device Pairing & Production Authorization)**. See [tasks/CURRENT.md](tasks/CURRENT.md).

## Architecture & Components

| Component | Path | Tech | Role |
|---|---|---|---|
| **Desktop core** | `apps/desktop` | Rust (Linux first) | Loopback HTTP hook receiver (`127.0.0.1:4049`), `T-9` hook secret auth, fail-closed approval FSM, outbound WSS client |
| **Mobile app** | `apps/mobile` | Flutter (Android, iOS) | Material 3 companion interface, dark/light semantic theme, countdowns, 2-step Allow & truncation guards |
| **Cloud relay** | `services/cloud` | Cloudflare Workers, Durable Objects, D1 | WebSocket hibernation router, tenant isolation, reconnect state resynchronization (self-hostable) |
| **Protocol contracts** | `packages/protocol` | TypeScript, Zod | Kadivox Protocol v1 envelopes, 64 KiB framing, RFC 8785 canonical JSON & SHA-256 action digests |
| **Website** | `apps/web` | Next.js, TypeScript | Open-source site, documentation, and OS-aware verified downloads (Phase 08) |

Read [ARCHITECTURE.md](ARCHITECTURE.md), [SECURITY.md](SECURITY.md), [REQUIREMENTS.md](REQUIREMENTS.md), and the [docs/](docs) directory for full specifications.

## Quickstart (Build & Test)

```bash
# 1. Shared Protocol & Cloudflare Relay (Node.js 22+)
npm ci
npm run typecheck
npm test

# 2. Rust Desktop Daemon (Rust stable)
cargo test --manifest-path apps/desktop/Cargo.toml

# 3. Flutter Mobile Companion (Flutter 3.22+)
cd apps/mobile
flutter pub get
flutter analyze
flutter test
```

## Contributing & Governance

- **Contributing Guide:** [CONTRIBUTING.md](CONTRIBUTING.md)
- **Code of Conduct:** [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)
- **Security & Responsible Disclosure:** [SECURITY.md](SECURITY.md)
- **Agent Guardrails:** [AGENTS.md](AGENTS.md)

## License

Released under the [MIT License](LICENSE).
