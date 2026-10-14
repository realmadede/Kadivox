# Cloud Deployment & Remote Connectivity Architecture

> **Status:** Specification (Design-First, Phase 02). Proposed deployment model.

This document analyzes the remote connectivity options, Cloudflare infrastructure (Workers, Durable Objects, D1, R2), push notification pipelines, operational costs, and lifetime connectivity economic drivers for Kadivox.

---

## 1. Remote Connectivity Options Comparison

To enable seamless remote control between a mobile phone (often on cellular 4G/5G or remote Wi-Fi) and a workstation (behind residential/corporate NATs and firewalls), three network architectures were evaluated:

| Architectural Metric | Option A: Pure P2P (WebRTC / ICE / STUN) | Option B: Authenticated Cloud Relay (Cloudflare DO) | Option C: Hybrid (Cloud Relay + Opportunistic LAN) |
|---|---|---|---|
| **NAT & Firewall Traversal** | **Poor to Moderate.** Fails behind symmetric NATs or corporate firewalls (~15–25% of connections) without dedicated TURN relay fallback servers. | **Excellent (100%).** Desktop and mobile both establish outbound TLS 1.3 (`wss://`) connections to Cloudflare. Traverses all stateful firewalls. | **Excellent (100%).** Uses Cloud Relay across networks; falls back to direct mDNS/TCP when both devices are on the same local Wi-Fi subnet. |
| **Connection Setup Latency** | High (1.5s–3.5s for ICE candidate gathering and STUN binding). | Low (<250ms worldwide edge connection via Cloudflare Anycast). | Low on Cloud Relay; near-instant (<20ms) on local Wi-Fi. |
| **Operational Complexity** | High. Requires managing STUN/TURN servers (coturn), handling ICE restarts, signaling exchange, and carrier IP churn. | Low to Moderate. Serverless edge infrastructure; no physical Linux servers or VM maintenance. | Moderate. Requires client-side network state machine (mDNS discovery + WebSocket fallback). |
| **Bandwidth & Relay Costs** | Low for STUN; very high if TURN relay is forced. | Zero base bandwidth cost on Cloudflare; minimal egress for bounded control messages. | Minimal. High-volume LAN operations bypass cloud relay entirely. |
| **Mobile Battery & OS Behavior** | Poor. Keeping background UDP/ICE sockets alive on iOS/Android triggers aggressive OS background task termination. | Good. Client connects on demand when push arrives or when app is in foreground; uses WebSocket hibernation on server. | Good. |
| **End-to-End Encryption** | Native in WebRTC DTLS-SRTP. | Supported at application layer via Ed25519 signed payloads and ChaCha20-Poly1305. | Supported across both paths. |

### Architectural Decision: Option C (Hybrid Architecture)
Kadivox adopts **Option C (Hybrid Architecture)**:
1. **Primary Remote Path:** Outbound WebSocket connection to a dedicated Cloudflare Durable Object instance per desktop installation.
2. **Local Opportunistic Path:** Local network mDNS (`_kadivox._tcp`) discovery allowing direct TLS connection over LAN when mobile and desktop share a subnet, saving relay roundtrips and operating offline without cloud access.

---

## 2. Cloudflare Cloud Architecture

Kadivox utilizes Cloudflare's serverless edge primitives to minimize operational overhead for a small engineering team while maintaining global distribution:

```
                  +----------------------------------+
                  |    Cloudflare Global Anycast     |
                  +----------------------------------+
                                   |
         +-------------------------+-------------------------+
         |                                                   |
         v                                                   v
+-------------------------------+           +-------------------------------+
|    Public Website & API       |           |   Live Relay (Durable Object) |
|  Cloudflare Workers (Next.js) |           |  DesktopSessionDO (WebSockets)|
+-------------------------------+           +-------------------------------+
         |                                                   |
         +-------------+---------------------+               |
                       |                     |               |
                       v                     v               v
               +---------------+     +---------------+ +---------------+
               | Cloudflare D1 |     | Cloudflare R2 | | Apple APNs /  |
               | Structured DB |     | Installer     | | Google FCM    |
               | (Allocations) |     | Storage       | | Push Service  |
               +---------------+     +---------------+ +---------------+
```

### 2.1 Component Responsibilities
- **Cloudflare Workers (Web & API):** Handles landing page hosting, release manifests, download counting, OS pricing configuration, and payment webhooks.
- **Cloudflare Durable Objects (`DesktopSessionDO`):** One Durable Object is instantiated per active `installation_id`. It coordinates WebSocket connections between the desktop and all paired mobile devices.
  - **WebSocket Hibernation Semantics:** Uses the Cloudflare WebSocket Hibernation API. When connections are idle (~10s of inactivity), Cloudflare evicts the DO's JavaScript execution context from memory.
  - **State Retention Rule:** In-memory instance variables (`this.state`, etc.) are wiped during hibernation! To survive memory eviction, `DesktopSessionDO` must tag WebSockets using `state.acceptWebSocket(ws, [tag])`, store per-socket connection metadata via `ws.serializeAttachment(data)`, and persist durable session data in the DO's transactional SQLite storage (`state.storage`).
  - **Message Routing:** When a message arrives, the DO wakes up, routes the message via `state.getWebSockets("mobile")`, and returns to idle.
- **Cloudflare D1 (SQLite Database):** Stores persistent structured records (licence allocations, entitlements, paired devices, audit log).
- **Cloudflare R2 (Object Storage):** Stores desktop installer binaries (`.deb`, `.tar.gz`, `.AppImage`). Zero egress fees.

### 2.2 Local Development Workflow (Phase 03 Prototype)
For local testing and verification without cloud deployment:
1. **Migrations:** Apply local D1 database migrations:
   ```bash
   cd services/cloud
   npx wrangler d1 migrations apply DB --local
   ```
2. **Local Worker & Durable Objects Execution:**
   ```bash
   npx wrangler dev
   ```
   Wrangler runs local Miniflare simulation of the Workers runtime, Durable Objects with transactional SQLite storage, and local D1 SQLite.
3. **Automated Testing:**
   Vitest runs both unit tests and integration tests against TypeScript-compiled contracts and simulated Durable Objects.

### 2.3 Desktop Daemon Local Execution (Phase 04)
The desktop companion daemon (`kadivox-desktop`) runs as a local background process:
1. **Compilation:**
   ```bash
   cd apps/desktop
   cargo build
   ```
2. **Local Execution:**
   ```bash
   cargo run --bin kadivox-desktop
   ```
3. **End-to-End Integration Suite:**
   With Wrangler dev running on port 8787, run the reproducible live Claude Code test suite:
   ```bash
   python3 tests/e2e_integration_test.py
   ```

---

## 3. Push Notification Architecture (FCM & APNs)

Push notifications wake mobile devices when an approval request occurs and the mobile app is in the background or device is locked.

### 3.1 Platform Differences & Restrictions

| Platform | Mechanism | Background Behavior | Platform Constraints |
|---|---|---|---|
| **Android** | Firebase Cloud Messaging (FCM) | High-Priority Data Messages wake the application or display a system notification. | Subject to Android Doze Mode and OEM battery optimizations (e.g. Samsung/Xiaomi aggressive background killers). High-priority FCM messages must be used sparingly. |
| **iOS** | Apple Push Notification service (APNs) | Alert Notifications (`alert`, `sound`, `badge`) with Notification Service Extension. | Apple strictly forbids long-running background tasks. Background data-only pushes are throttled by iOS power management. User-visible alert notifications are reliable and guaranteed delivery. |

### 3.2 Notification Security & Reliability Invariants
1. **Wakeup Trigger Only:** Push notifications serve strictly as a **wakeup signal**, never as a secure transaction medium.
   - Push payloads contain only:
     ```json
     {
       "aps": {
         "alert": {
           "title": "Kadivox: Permission Needed",
           "body": "Bash: npm run test:e2e"
         },
         "sound": "default"
       },
       "request_id": "req_019345ab-0001",
       "expires_at": 1776123546789
     }
     ```
   - Payloads **never** contain private source code diffs, tokens, or command outputs.
2. **No Direct Lockscreen Approval:** A push notification action button (e.g. "Quick Approve") must **never** execute an approval directly without launching the app into memory, verifying biometric authentication, and signing the payload with the device's hardware-backed private key.
3. **Handling Expiration:** The push payload includes `expires_at`. If the user opens the notification after the TTL has expired, the app immediately displays: *"This request has expired and was denied automatically."*
4. **Delayed or Dropped Pushes:** Push notification delivery is best-effort. If a notification is lost or delayed, the mobile app refreshes pending state immediately upon foregrounding by querying `session.list` and active approvals via the authenticated WebSocket.

---

## 4. Cost Drivers, Platform Limits & Lifetime Economic Feasibility

Kadivox offers lifetime desktop software licences. Because cloud connectivity incurs ongoing operational infrastructure costs, the system architecture must avoid unbounded financial liability.

### 4.1 Cost Factors Analysis (Cloudflare Pricing & Limits)
- **Workers Paid Base Subscription:** $5.00/month flat base charge.
- **Durable Object Duration (GB-seconds):** $12.50 per million GB-seconds active duration (after 400,000 GB-s included monthly).
  - *Hibernation Behavior:* Idle WebSockets in hibernation accumulate **zero** duration charges while waiting. However, whenever an event arrives, the DO wakes up and is billed for active wall-clock execution time calculated at a baseline memory allocation of **128 MB** ($\text{GB-s} = \text{seconds} \times 0.125$).
- **WebSocket Request Scaling Ratio:** Cloudflare bills incoming WebSocket messages at a **20:1 ratio** (100 incoming WebSocket messages count as 5 requests against the 1M included request pool; $0.15/million thereafter). Outgoing messages and protocol pings are free of request charges.
- **Relay Egress:** Cloudflare does not charge per-GB egress fees on Workers or R2.
- **D1 Database Operations:** 25 million read rows / 50,000 write rows per day included; $0.001 per million reads thereafter.
- **Push Notifications:** FCM and APNs are free of service fees.

### 4.2 Network Reality & Transport Limitations
- **Strict Corporate Firewalls:** While standard outbound HTTPS/TLS 1.3 traverses most firewalls, certain enterprise proxies and deep packet inspection (DPI) appliances intercept TLS or forbid the `Upgrade: websocket` header. In these environments, WebSocket relay connections will fail unless an HTTPS long-polling fallback is implemented.
- **mDNS / Local Wi-Fi Isolation:** On many corporate guest networks, university Wi-Fi, and mobile hotspots, Access Point (AP) Client Isolation is enforced, preventing devices on the same Wi-Fi subnet from discovering or communicating with each other via mDNS. The hybrid architecture must treat LAN direct connections strictly as an opportunistic optimization, never as a guaranteed transport.

### 4.3 Lifetime Licensing vs. Perpetual Cloud Guarantees
- A lifetime desktop software licence grants permanent use of the Kadivox Desktop software. It **must not** be marketed as an unconditional promise of infinite, unlimited cloud relay bandwidth forever.
- Kadivox cloud connectivity is operated under fair-use operational boundaries:
  1. Maximum of 5 concurrent paired mobile devices per desktop installation.
  2. Rate limit of 60 relay messages per minute per installation to prevent bot abuse.
  3. Strict 64 KiB payload cap; high-volume file sync or unbounded diff streaming is rejected.
  4. Measure actual monthly cost per 1,000 active developers during Phase 03/08 before committing to public SLAs.

---

## 5. Mobile Companion Deployment & Local Development Setup (`apps/mobile`)

### 5.1 Local Development Environment Matrix
During local development, the Cloudflare relay prototype runs on the developer's Linux computer via Wrangler (`127.0.0.1:8787`):

| Mobile Target | Endpoint | Networking Context |
| :--- | :--- | :--- |
| **Linux Host / Simulator** | `ws://127.0.0.1:8787/ws` | Loopback on host machine. |
| **Android Emulator** | `ws://10.0.2.2:8787/ws` | Android emulator alias to the host loopback adapter. |
| **Physical Android Device** | `ws://192.168.x.x:8787/ws` | Workstation LAN IP; requires Wrangler started with `--ip 0.0.0.0` or `--ip <lan-ip>`. |
| **Physical iOS Device** | `wss://relay-dev.domain.com` | Requires TLS-valid endpoint (iOS blocks insecure plaintext WebSockets by default). |

### 5.2 Development Authentication Guardrails
- **Release Mode Exclusion:** `DevAuthProvider` enforces `if (kReleaseMode) throw UnsupportedError(...)` to guarantee synthetic credentials cannot ship in production builds.
- **TLS & Certificate Validation:** TLS validation is never disabled globally. Plaintext `ws://` is permitted strictly on private loopback addresses (`127.0.0.1`, `10.0.2.2`) during development.
- **No Public Publishing:** The development relay is never published to the public internet solely to facilitate quick mobile testing.

### 5.3 Host Toolchain Prerequisites
- **Android Builds:** Requires Java 17+, Android SDK Command-line Tools, Android Platform Tools (`adb`), and Flutter SDK 3.22+.
- **iOS Builds:** Requires a physical or virtual macOS host with Xcode 15+ and CocoaPods. Linux hosts cannot compile or sign iOS application bundles.
