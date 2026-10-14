# Backlog (dependency order)

All items require explicit authorization. Names are proposed.

1. **Phase 01 — Agent feasibility probe:** COMPLETED (primary-source analysis, safety model, probe harness verified, ADR-010).
2. **Phase 02 — Protocol and security design:** COMPLETED (protocol v1, pairing specification, approval FSM, hybrid connectivity, threat model, ADR-011 through ADR-016).
3. **Phase 02.1 — Security and feasibility audit:** COMPLETED (audited crash boundaries, platform crypto separation, SAS transcript binding, truncation policy, ADR-017, OD-13, OD-14).
4. **Phase 02.2 — Live Claude Code integration verification:** COMPLETED (validated against live Claude Code v2.1.299 binary; TEST-01 to TEST-08 passed, TEST-09 partial; fail-closed behavior verified under `onFailure: "block"`; OD-13 resolved).
5. **Phase 03 — Cloud foundation:** COMPLETED (Cloudflare Workers, D1 initial migration, DesktopSessionDO WebSocket relay prototype, 37 automated tests passing, CI workflow).
6. **Phase 04 — Desktop core:** COMPLETED (Rust background service, ClaudeCodeAdapter, approval FSM, local HTTP receiver, cloud WebSocket client, real Claude Code CLI E2E tests 7/7 passed).
7. **Phase 05 — Mobile core:** COMPLETED (Flutter application foundation in `apps/mobile`, Material 3 design tokens, protocol models, WebSocket transport with backoff, state management, 4 primary screens, automated tests).
8. **Phase 06 — Cryptographic Device Pairing & Production Authorization:** QR / SAS pairing protocol, Ed25519 keypair generation, Android Keystore & Apple Secure Enclave integration, signed decision verification in desktop FSM.
9. **Phase 07 — Licensing and Admin:** Entitlement claims, pricing configuration, payment webhooks, atomic allocation enforcement, admin portal.
10. **Phase 08 — Website & Push Notifications:** Marketing landing page, Apple-inspired design system, OS-aware installer download prioritization, FCM / APNs pipeline.
11. **Phase 09 — Releases and Hardening:** Linux packaging (.deb, .AppImage, tarball), Minisign signing, security audits, end-to-end integration tests.
12. **Phase 10 — Windows/macOS Desktop Support:** Cross-platform traits implementation for Windows and macOS companion services.
