# Architecture & System Design

> **Status:** Specification (Design-First, Phase 02). Proposed system architecture.

Kadivox is a mobile-first companion system designed to give developers secure, remote situational awareness and interactive control over local AI coding agents running on their own workstations.

---

## 1. Core Principles & System Boundaries

```
[ Local Workstation (Linux) ]                        [ Cloudflare Global Edge ]                   [ Mobile Device (iOS/Android) ]
+------------------------------------+               +-------------------------+                 +-------------------------------+
| Supported Agent (Claude Code)      |               | Cloudflare Workers      |                 | Flutter Mobile UI             |
|   | Local Loopback (127.0.0.1)     |               | (Next.js / REST API)    |                 |   - Real-time Session Status  |
|   v                                |               +------------+------------+                 |   - Bounded Tool Approval UI  |
| Kadivox Desktop (Rust)             |                            |                              |   - Agent Question Dialogs    |
|   - ClaudeCodeAdapter              |                            v                              |   - Sleep / Keep-Awake Switch |
|   - Fail-Closed Approval FSM       |               +-------------------------+                 |   - Device Keypair (Keystore) |
|   - OS Keyring & Ed25519 Identity  |               | DesktopSessionDO        |                 +---------------+---------------+
|   - Outbound WebSocket (WSS)       +-------------->| (Durable Object Relay)  |<--------------------------------+
+------------------------------------+ (TLS 1.3/WSS) +------------+------------+ (TLS 1.3/WSS)
                                                                  |
                                                                  v
                                                     +-------------------------+
                                                     | APNs & FCM Push Service |
                                                     +-------------------------+
```

### 1.1 Architectural Boundaries
| Component | Responsibilities | Explicit Prohibitions |
|---|---|---|
| **Kadivox Desktop** (`apps/desktop`) | Local agent adapters (Claude Code), process supervision, approval finite state machine, keep-awake integration (systemd / D-Bus), local history log, outbound connection to cloud relay. | **Must not:** Listen on public internet ports; run arbitrary shell commands; stream raw interactive terminals; store plain secrets. |
| **Kadivox Mobile** (`apps/mobile`) | Primary remote interface; real-time agent session status; approval / denial interactions; agent question responses; remote task cancellation; device key management. | **Must not:** Control any agent before cryptographically paired; execute approvals without hardware-backed signatures; store credentials. |
| **Cloudflare Cloud** (`services/cloud`) | Live relay via Durable Objects (`DesktopSessionDO`); pairing tickets & paired device registry (D1); release manifests & installer storage (R2); push notification dispatch. Self-hostable under MIT. | **Must not:** Inspect decrypted tool payloads (E2EE signed envelopes); forge or modify decisions; store private keys or AI API credentials. |
| **Public Website** (`apps/web`) | Open-source product overview, security architecture docs, and OS-aware download prioritization with manual override. | **Must not:** Treat OS detection as a security gate; fabricate fake store links or unreleased downloads. |
| **Protocol Package** (`packages/protocol`) | Versioned JSON schemas, envelope types, and canonical serialization rules shared across all apps. | **Must not:** Contain platform-specific dependencies or business logic. |

---

## 2. Remote Connectivity: Hybrid Architecture

To overcome residential NATs, corporate firewalls, and cellular networks, Kadivox employs a **Hybrid Connectivity Model**:

1. **Remote Cloud Relay (Primary Default):**
   - Both the desktop service and mobile app establish outbound, long-lived WebSockets over TLS 1.3 to a dedicated Cloudflare Durable Object instance (`DesktopSessionDO`).
   - The Durable Object acts as a secure rendezvous point, fanning out events and routing decisions without opening incoming ports on the developer's computer.
   - Idle connections use the Cloudflare WebSocket Hibernation API, ensuring zero compute costs while waiting for events.
2. **Opportunistic Local Network Connection (LAN Optimization):**
   - When both the desktop and mobile phone are connected to the same Wi-Fi network, the desktop advertises a local service via mDNS (`_kadivox._tcp`).
   - The mobile app detects this and can optionally route messages directly over local TLS, bypassing the internet relay entirely.
   - If the local connection drops (e.g. user leaves the building), the client seamlessly falls back to the Cloud Relay.

---

## 3. Data Flow & Remote Approval Lifecycle

```
Agent (Local)               Desktop Companion (Rust)               Cloud Relay (DO)                Mobile App (Flutter)
     |                                 |                                  |                                  |
     | 1. PermissionRequest            |                                  |                                  |
     +-------------------------------->|                                  |                                  |
     |                                 | 2. Compute Action Digest         |                                  |
     |                                 |    Register Pending (TTL 90s)    |                                  |
     |                                 | 3. approval.request              |                                  |
     |                                 +--------------------------------->| 4. Forward approval.request      |
     |                                 |                                  +--------------------------------->|
     |                                 |                                  | (Wakeup Push if in background)   | 5. Display Preview
     |                                 |                                  |                                  |    Prompt Biometric
     |                                 |                                  | 6. approval.decision (Signed)    |
     |                                 | 7. Forward approval.decision    |<---------------------------------+
     |                                 |<---------------------------------+
     |                                 | 8. Validate Decision:
     |                                 |    - Verify Ed25519 Signature
     |                                 |    - Verify Action Digest
     |                                 |    - Check TTL (< 90s)
     |                                 |    - FSM: Pending -> Approved
     | 9. HTTP 200 { behavior: allow } |
     |<--------------------------------+
     | 10. Execute Tool                | 11. approval.resolved
     |                                 +--------------------------------->| 12. Update UI: Resolved
```

---

## 4. Platform Strategy & Extensibility

- **Desktop Companion:** Written in Rust for minimal memory footprint (<20 MB resident set size) and high reliability. Platform abstractions (process supervision, power management, autostart) are isolated behind platform traits (`linux`, `windows`, `macos`), with Linux as the tier-1 target.
- **Mobile Application:** Single codebase in Dart / Flutter supporting Android and iOS. Platform channels isolate hardware-backed key storage (Android Keystore and iOS Keychain).
- **Serverless Cloud:** Hosted entirely on Cloudflare edge infrastructure (Workers, Durable Objects, D1, R2), eliminating server provisioning, patching, and container orchestration overhead.
