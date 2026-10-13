# Decisions

## Accepted ADRs

### ADR-001 Fresh implementation
Previous desktop architecture discontinued; no migration. *Tradeoff:* lost reuse, clean foundation.

### ADR-002 Website: Next.js + TypeScript, Cloudflare-compatible
Single framework for marketing and admin. *Tradeoff:* Cloudflare adapter constraints must be verified in Phase 02.

### ADR-003 Desktop: Rust, Linux first
Small, lightweight, portable background service. *Tradeoff:* UI for minimal onboarding must be chosen later (open).

### ADR-004 Mobile: Flutter
One codebase for Android and iOS. *Tradeoff:* platform channels for push/secure storage.

### ADR-005 Cloud: Workers, Durable Objects, D1, R2
Durable Objects are the *proposed* live-connection mechanism; to be validated by prototype. D1 for structured data, R2 for installers.

### ADR-006 Lifetime licences, per-OS free allocation of 25
Allocations are independent for Linux, Windows, macOS. Prices configurable by admin; never hardcoded. Downloads are tracked separately from entitlements.

### ADR-007 No custom cryptography
Use established mechanisms. Whether relay content is end-to-end protected is an open decision (below).

### ADR-008 No traditional user accounts
Pairing-based identity; email only for paid purchases. Admin has strong-auth accounts.

### ADR-009 Scope exclusions
No remote shell, desktop streaming, file browsing, cursor sharing, wellness reminders, notch UI, arbitrary administration, unsupported agents.

## Open decisions

| ID | Question |
|---|---|
| OD-1 | Licence activation limit (devices per entitlement). **Unresolved; not invented.** |
| OD-2 | First supported agent (Claude Code is the candidate evaluated; needs user confirmation) and primary-source verification of its interface. |
| OD-3 | End-to-end encryption of relay content vs. trusted-cloud model, and library choice. |
| OD-4 | Payment provider and refund/chargeback policy. |
| OD-5 | Push notification mechanism (FCM/APNs) and privacy of payloads. |
| OD-6 | Desktop onboarding UI technology. |
| OD-7 | Admin authentication method (e.g. passkeys/MFA, Cloudflare Access). |
| OD-8 | Final legal terms, copyright holder, privacy policy. |
| OD-9 | Installer formats, signing, auto-update policy. |
| OD-10 | Licence recovery process without accounts. |
| OD-11 | Brand font licensing/self-hosting for Golos Text (believed open-licensed; verify). |
