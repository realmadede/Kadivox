# Contributing

Kadivox is proprietary software under active development. Coordinate proposed contributions with the project maintainers before investing in substantial changes. Do not assume that a public repository means the source is open source or that a contribution is automatically accepted.

## Development
Use the stable Rust toolchain declared by `rust-toolchain.toml` and Node.js/npm for `web/landing`. Before proposing changes, run formatting, checks, tests, clippy, and the landing-page build when applicable. Keep changes narrow, document architectural decisions, and add tests for implemented behavior.

## Architectural Rules
1. Do not bypass operating-system security boundaries.
2. Do not add broad privileged APIs when a narrow capability is sufficient.
3. Do not execute arbitrary agent-provided commands through Kadivox.
4. Treat external input as untrusted.
5. Keep platform-specific code behind platform interfaces.
6. Keep UI separate from sensitive capabilities.
7. Prefer local processing.
8. Do not introduce cloud dependencies without an architectural reason.
9. Do not add telemetry by default.
10. Do not silently enable camera, cursor automation, or active monitoring.

Do not commit credentials, signing keys, license keys, local `.env` files, or generated release artifacts. Security-sensitive changes should explain trust boundaries and failure behavior.
