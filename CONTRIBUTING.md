# Contributing to Kadivox

Kadivox is free and open-source software released under the **MIT License** (see [LICENSE](LICENSE)). Community contributions, security reviews, and bug reports are welcome! By submitting a contribution, you agree that your work is licensed under the same [MIT License](LICENSE) and that you will abide by our [Code of Conduct](CODE_OF_CONDUCT.md).

## 1. Engineering Conventions

- Read [AGENTS.md](AGENTS.md), [SECURITY.md](SECURITY.md), and [tasks/CURRENT.md](tasks/CURRENT.md) before modifying code.
- Keep pull requests small and focused—one logical concern per PR.
- Respect strict component boundaries:
  - `packages/protocol` — TypeScript + Zod v1 contracts & RFC 8785 JCS
  - `services/cloud` — Cloudflare Workers, Durable Objects (`DesktopSessionDO`), D1
  - `apps/desktop` — Rust companion daemon (Linux tier-1)
  - `apps/mobile` — Flutter companion app (Android & iOS)
  - `apps/web` — Public open-source site & downloads (Next.js, Phase 08)
- Add new dependencies only with explicit written justification in the PR description.
- Never commit secrets, API keys, or private certificates.
- Update relevant files in `docs/`, [CHANGELOG.md](CHANGELOG.md), and add an ADR in [docs/DECISIONS.md](docs/DECISIONS.md) when architectural decisions change.

## 2. Running Verification Checks Locally

Every PR must pass all automated checks across the stack:

```bash
# 1. Protocol & Cloud Relay (Node.js 22+)
npm ci
npm run build
npm run typecheck
npm test

# 2. Rust Desktop Companion (Rust stable)
cargo test --manifest-path apps/desktop/Cargo.toml

# 3. Flutter Mobile Companion (Flutter 3.22+ stable)
cd apps/mobile
flutter pub get
flutter analyze
flutter test
```

## 3. Security Vulnerabilities

Never report security vulnerabilities in public issues or pull requests. Follow the private disclosure instructions in [SECURITY.md](SECURITY.md).
