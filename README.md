# Kadivox
A local-first desktop control layer for AI agents, attention, multi-monitor workflows, and digital wellbeing.

## Overview
Kadivox is an early-stage proprietary desktop software project. The intended architecture puts a small, agent-agnostic coordination layer between desktop workflows and optional capabilities. This repository currently contains only a branded Slint application shell, a few platform-neutral crate boundaries, and a static TypeScript landing page. Those are foundations, not working agent, attention, or wellbeing features.

The product direction is local-first and privacy-focused, with no account planned. A one-time lifetime license is an intention only; no licensing, payment, or account system exists.

## Current Status
The repository is under active development. The first milestone establishes build structure and documents intended boundaries. No product workflows beyond displaying the initial desktop window are implemented. Cloud services, camera use, monitoring, cursor control, policy enforcement, and update delivery are not implemented.

## Platform Support
Initial targets are Linux with GNOME on Wayland, Windows, and macOS. Platform integrations are placeholders and have not been implemented or certified. KDE, XFCE, Cinnamon, and other Linux desktop environments are future targets, not currently supported platforms.

## Architecture
The desktop shell uses Rust and Slint. Platform-neutral Rust crates define future boundaries for core types, brokering, IPC, policy, and local storage. The UI is not granted direct access to shell commands, agent processes, camera, cursor control, or privileged operating-system APIs. See [architecture overview](docs/architecture/overview.md) and [trust boundaries](docs/security/trust-boundaries.md).

The static landing page under `web/landing/` uses TypeScript and Vite and is suitable for future Cloudflare Pages hosting. It has no deployment secrets or production service connections.

## Development
Requirements: stable Rust with `rustfmt` and `clippy`, Node.js 20.19+ or 22.12+, and npm.

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cd web/landing
npm ci
npm run build
```

The desktop application can be started with `cargo run -p kadivox-desktop` on a system with the required Slint platform dependencies. See [CONTRIBUTING.md](CONTRIBUTING.md) for project rules.

## Repository Structure
- `apps/`: desktop shell and small CLI shell
- `crates/`: Rust workspace boundaries
- `ui/`: Slint desktop window
- `web/`: static landing page and future public-site placeholders
- `docs/`: product intent, architecture, security, and platform notes
- `.github/`: contribution templates and automation
- `services/`, `packaging/`, `tests/`, and `fuzz/`: documented future work areas

## Security
Security is a core requirement, not a claim that the project is already secure. The current shell does not monitor agents or exercise sensitive capabilities. Review [SECURITY.md](SECURITY.md), the [threat model](docs/security/threat-model.md), and the [privacy direction](docs/security/privacy.md). Please do not include secrets in issues.

## Licensing
Kadivox is intended to be proprietary commercial software and is not open source under the current project direction. [LICENSE](LICENSE) is a placeholder, not a complete commercial license or grant of rights. No company or legal entity is named here.

## Roadmap
Planned, not implemented: establish and review platform interfaces; define normalized agent events and adapter contracts; design narrow IPC and permission boundaries; evaluate local persistence and optional capabilities; and later assess licensing, update delivery, signing, and packaging. See [product scope](docs/product/scope.md) for current exclusions.
