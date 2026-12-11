# Backlog (dependency order)

All items require explicit authorization. Names are proposed.

1. **Phase 01 — Agent feasibility probe:** COMPLETED (primary-source analysis, safety model, probe harness verified, ADR-010).
2. **Phase 02 — Protocol and security design:** COMPLETED (protocol v1, pairing specification, approval FSM, hybrid connectivity, threat model, ADR-011 through ADR-016).
3. **Phase 02.1 — Security and feasibility audit:** COMPLETED (audited crash boundaries, platform crypto separation, SAS transcript binding, truncation policy, ADR-017, OD-13, OD-14).
4. **Phase 02.2 — Live Claude Code integration verification:** COMPLETED (validated against live Claude Code v2.1.299 binary; TEST-01 to TEST-08 passed, TEST-09 partial; fail-closed behavior verified under `onFailure: "block"`; OD-13 resolved).
5. **Phase 03 — Cloud foundation:** COMPLETED (Cloudflare Workers, D1 initial migration, DesktopSessionDO WebSocket relay prototype, 37 automated tests passing, CI workflow).
6. **Phase 04 — Desktop core:** COMPLETED (Rust background service, ClaudeCodeAdapter, approval FSM, local HTTP receiver, cloud WebSocket client, real Claude Code CLI E2E tests 7/7 passed).
7. **Phase 05 — Mobile core:** COMPLETED (Flutter application foundation in `apps/mobile`, Material 3 design tokens, protocol models, WebSocket transport with backoff, state management, 4 primary screens, automated tests).
8. **Phase 05.1 — Pre-Phase 06 security & integration hardening & MIT open-source transition:** COMPLETED (desktop presence/session broadcasts, mobile in-place endpoint reconnect, UTF-8-safe universal 4 KiB preview caps, desktop FSM `SEC-07` truncation blocking, fail-closed cloud dev-auth production guard, DO reconnect state resync, mobile disconnect uncertainty + `correlation_id`, `SIGTERM` + `T-9` loopback hook secret auth, dead-code elimination, `ADR-018` `unslop`/`glisse` design pass, `ADR-019` 100% free & open-source MIT transition; 89 automated tests passing).
9. **Phase 06 — Cryptographic Device Pairing & Production Authorization:** QR / SAS pairing protocol, Ed25519 keypair generation, Android Keystore & Apple Keychain/biometric integration, signed decision verification in desktop FSM, device revocation.
10. **Phase 07 — Companion Controls & Local Activity History:** Agent question responses (`FR-5`), remote task cancellation (`FR-6`), Linux keep-awake inhibitor (`FR-9`), minimal bounded local activity history on desktop (`FR-11`), relay rate-limit & device-cap guards. *(Replaces retired commercial licensing/admin phase per `ADR-019`.)*
11. **Phase 08 — Open-Source Website & Push Notifications:** Public Next.js landing & documentation site (`0kzh/glisse` + `heydamir/unslop` per `ADR-018`), Apple-inspired design system, OS-aware verified installer download prioritization (`FR-12`), FCM / APNs wakeup push pipeline (`FR-8`).
12. **Phase 09 — Releases and Hardening:** Linux packaging (`.deb`, `.AppImage`, tarball), Minisign signing, security audits, complete negative & physical-device E2E integration tests.
13. **Phase 10 — Windows/macOS Desktop Support:** Cross-platform traits implementation for Windows and macOS companion services.
