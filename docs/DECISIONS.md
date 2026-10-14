# Architecture Decision Records (ADRs)

## Accepted ADRs

### ADR-001 Fresh implementation
Previous desktop architecture discontinued; no migration. *Tradeoff:* lost reuse, clean foundation.

### ADR-002 Website: Next.js + TypeScript, Cloudflare-compatible
Single framework for marketing and admin. *Tradeoff:* Cloudflare adapter constraints must be verified in Phase 07.

### ADR-003 Desktop: Rust, Linux first
Small, lightweight, portable background service. *Tradeoff:* UI for minimal onboarding must be chosen later (OD-6).

### ADR-004 Mobile: Flutter
One codebase for Android and iOS. *Tradeoff:* platform channels for push/secure storage.

### ADR-005 Cloud: Workers, Durable Objects, D1, R2
Durable Objects are the live-connection mechanism using WebSocket Hibernation. D1 for structured data, R2 for installers.

### ADR-006 Lifetime licences, per-OS free allocation of 25
Allocations are independent for Linux, Windows, macOS. Prices configurable by admin; never hardcoded. Downloads are tracked separately from entitlements.

### ADR-007 Standard cryptography only
Use established primitives and libraries (Ed25519, X25519, HKDF-SHA256, ChaCha20-Poly1305, TLS 1.3). No custom crypto protocols.

### ADR-008 No traditional user accounts
Pairing-based identity; email only for paid purchases. Admin has strong-auth accounts.

### ADR-009 Scope exclusions
No remote shell, desktop streaming, file browsing, cursor sharing, wellness reminders, notch UI, arbitrary administration, unsupported agents.

### ADR-010 First supported agent: Claude Code via Lifecycle HTTP Hooks
Claude Code selected as initial agent based on primary-source feasibility research (Phase 01) and live executable verification (Phase 02.2). Desktop attaches to interactive terminal sessions via official Lifecycle HTTP Hooks (`PermissionRequest`, `SessionEnd`, `Stop`, `Notification`) in `~/.claude/settings.json`.
*Version & Hook Engine Constraints (Phase 02.2 Live Verification):*
- Enforcing fail-closed behavior on workstation crash requires `"onFailure": "block"`, which requires **Claude Code v2.1.295 or later** (empirically validated against v2.1.299).
- Claude Code natively supports HTTP hooks (`type: "http"`) for `PermissionRequest`, `SessionEnd`, and `Stop`. However, `SessionStart` supports only `command` and `mcp_tool` hooks. Desktop session start detection therefore utilizes a minimal command hook (e.g. `curl` or a native Kadivox hook helper binary) forwarding session metadata to loopback HTTP.

### ADR-011 Hybrid Connectivity Model
Adopt a hybrid remote connectivity model combining primary Cloudflare Durable Objects WebSocket Relay across networks with opportunistic local network (mDNS / direct TLS) fallback when both devices share a Wi-Fi subnet. *Tradeoff:* Adds client network state switching logic, but guarantees 100% firewall traversal while allowing zero-latency, offline LAN operation.

### ADR-012 Secure Pairing via Ephemeral Key Agreement & Transcript-Bound SAS
Pairing utilizes ephemeral X25519 Diffie-Hellman key agreement. The Short Authentication String (SAS) derivation explicitly binds the entire handshake transcript hash:
$$\text{Transcript} = \text{SHA256}(e\_pub\_D \mathbin{\Vert} e\_pub\_M \mathbin{\Vert} \text{ticket\_id} \mathbin{\Vert} \text{installation\_id})$$
$$\text{SAS} = \text{HKDF-Expand}(\text{PRK}, \text{"kadivox-pairing-sas-v1:"} \mathbin{\Vert} \text{Transcript}, 4)$$
Final authorization requires visual comparison and explicit confirmation on the desktop workstation. Long-term Ed25519 public keys and mutual transcript signatures are exchanged through the derived encrypted channel. *Tradeoff:* Manual SAS confirmation required, but completely eliminates Man-in-the-Middle and QR-theft attacks.

### ADR-013 Fail-Closed Approval State Machine & Failure Boundary
All permission requests transition through a strict single-use finite state machine (`Pending -> Approved | Denied | Expired | Cancelled | Interrupted`). Remote approvals must include the canonical SHA-256 `action_digest` of the exact tool request and a valid mobile Ed25519 digital signature.
*Failure Boundary Clarification (Phase 02.1 & 02.2 Verification):* While operational, Kadivox Desktop guarantees fail-closed responses. However, on abrupt workstation crash/kill (`SIGKILL`), Kadivox cannot execute code; fail-closed behavior on workstation crash is strictly dependent on Claude Code's hook engine having `"onFailure": "block"` configured in `.claude/settings.json` (requires Claude Code v2.1.295+). Disconnected UI must display "Connection Lost / Result Uncertain", not claim "Action Denied by Kadivox".

### ADR-014 Asymmetric Push Notifications (Wakeup Triggers Only)
Push notifications (FCM on Android, APNs on iOS) serve strictly as unauthenticated wakeup triggers containing minimal metadata (`request_id`, `expires_at`, generic tool name). No private source code is transmitted in push payloads. Notifications cannot execute approvals directly from the lock screen; approvals require opening the app, biometric authentication, and fetching verified state over the authenticated channel.

### ADR-015 Payload Bounding & Relay Cost Economics
All message payloads over the cloud relay are strictly capped at 64 KiB (tool input previews capped at 4 KiB / 50 lines). Unrestricted terminal output streaming is prohibited. Durable Objects utilize the Cloudflare WebSocket Hibernation API and retain connection state across memory evictions via `serializeAttachment` and `state.storage`.

### ADR-016 End-to-End Decision Integrity & Platform Keystore Realities
Control decisions are cryptographically signed on the mobile device and verified by the desktop companion, guaranteeing **message authenticity** and **tamper integrity**. The Cloud Relay routes messages as an untrusted transport pipe and cannot forge or alter decisions undetected.
*Confidentiality vs. Integrity Boundary (Phase 02.2 Clarification):* Digital signatures guarantee authenticity and integrity, **not** payload confidentiality. Normal relay payloads (metadata, tool command previews) are protected in transit by TLS 1.3 terminating at the Cloudflare edge; whether to implement full end-to-end payload envelope encryption (concealing previews from the Cloudflare Worker itself) remains an open decision (OD-3).
*Platform Keystore Boundaries (Phase 02.1 Audit):* Apple Secure Enclave does **not** support Ed25519 (only NIST P-256); on iOS, Ed25519 keys are managed via CryptoKit and stored in the Keychain under biometric ACL, with signing executing in application processor RAM. Android Keystore natively supports Ed25519 starting in Android 13 (API 33); Android 10–12 devices encrypt Ed25519 seeds at rest using hardware-backed AES keys. Linux desktop signs in user-space process memory using keys retrieved from the Secret Service API.

### ADR-017 Truncation Concealment Protection Policy
To prevent blind approval of concealed malicious commands, if an action preview is truncated (`is_truncated: true`), the mobile UI must display a prominent warning banner. For shell commands (`Bash`), remote one-tap approvals for truncated inputs are prohibited by default, requiring the user to inspect and authorize the command directly in the desktop terminal.

---

## Open Decisions

| ID | Question | Status | Recommended Option | Evidence Needed to Resolve |
|---|---|---|---|---|
| **OD-1** | Licence activation limit (devices per entitlement). | **Open** | 2–3 active concurrent desktop installations per lifetime entitlement. | Community feedback and abuse pattern data. |
| **OD-2** | First supported agent interface. | **Resolved** | Resolved by ADR-010 (Claude Code Lifecycle HTTP Hooks). | N/A |
| **OD-3** | End-to-end payload encryption of relay messages (confidentiality) vs. TLS-only relay transport. | **Open** | Evaluate noise protocol / ChaCha20-Poly1305 envelope encryption if cloud relay payload confidentiality is required; currently Ed25519 provides authenticity/integrity while confidentiality relies on TLS terminating at Cloudflare edge. | Security review and mobile battery/latency overhead evaluation. |
| **OD-4** | Payment provider & chargeback policy. | **Open** | Stripe Checkout or Lemon Squeezy (Merchant of Record). | Merchant fees, VAT/tax compliance overhead, and Cloudflare Worker SDK compatibility. |
| **OD-5** | Push notification mechanism and payload privacy. | **Resolved** | Resolved by ADR-014 (FCM/APNs as unauthenticated wakeup triggers). | N/A |
| **OD-6** | Desktop onboarding UI technology. | **Open** | Minimal Rust webview (e.g. `tao`/`wry`) or lightweight local browser tab (`http://127.0.0.1:<port>/onboard`). | Binary footprint and Linux packaging dependencies (WebKitGTK dependencies on minimal distros). |
| **OD-7** | Admin authentication method. | **Open** | Cloudflare Access with Passkeys (FIDO2 / WebAuthn). | Security review and Cloudflare zero-trust pricing tier verification. |
| **OD-8** | Final legal terms, copyright holder, privacy policy. | **Open** | Proprietary EULA with GDPR-compliant minimal telemetry. | Professional legal review prior to commercial launch. |
| **OD-9** | Installer formats, signing, and auto-update policy. | **Open** | Linux: AppImage + standalone tarball + `.deb`; Minisign signatures. | Testing across Ubuntu, Fedora, and Arch. |
| **OD-10** | Licence recovery process without traditional user accounts. | **Open** | Cryptographic recovery token issued at purchase + email-based magic link re-issue. | Fraud risk assessment and chargeback prevention rules. |
| **OD-11** | Brand font licensing for Golos Text. | **Open** | Self-hosted SIL Open Font License Golos Text. | Verification of font asset licensing in repository. |
| **OD-12** | Handling agent questions (`AskUserQuestion`) when terminal is active vs unattended. | **Open** | 6-second grace period before mobile notification (aligns with Claude Code `permission_prompt` idle delay). | User testing of dual-screen race conditions in Phase 04. |
| **OD-13** | Empirical verification of Claude Code abrupt TCP connection reset behavior under `onFailure: "block"`. | **Resolved** | Verified in Phase 02.2 Live Verification. Claude Code v2.1.295+ (tested on v2.1.299) guarantees fail-closed blocking upon socket hangup, connection reset, HTTP error, or hook timeout under `onFailure: "block"`. | Live test results (TEST-05, TEST-06, TEST-07). |
| **OD-14** | Hardware-isolated signing on Apple platforms (NIST P-256 vs. Ed25519 Keychain). | **Open** | Accept iOS Keychain + biometric ACL for Ed25519 in Phase 05; evaluate optional NIST P-256 dual curve if enterprise hardware isolation is demanded. | Security audit feedback and enterprise user requirements. |
