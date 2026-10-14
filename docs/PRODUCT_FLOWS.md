# Product Flows

## 1. High-Level Product Lifecycle (Target)

1. **Website visit:** visitor lands; OS detected as a convenience; matching installer prioritized; platform can be manually changed.
2. **Download:** only installers with an available, verified artifact are offered as downloads; others show "not yet available". A download is recorded but is not an entitlement.
3. **Entitlement / purchase:** if the OS's free allocation (25) remains, claim a free entitlement; otherwise pay (price from admin config), verified server-side; email collected for receipt and recovery.
4. **Desktop onboarding:** install, start service, minimal UI shows entitlement status and a pairing code/QR.
5. **Mobile pairing:** install the free app, scan/enter code, verify identity on both devices, confirm on desktop. Until then the app offers no agent control.
6. **Agent control:** desktop detects a supported agent session; mobile shows status; permission requests and questions arrive as notifications; user approves/denies/answers; cancel supported work.
7. **Revocation:** user revokes a device from desktop (or mobile); access ends immediately.

---

## 2. Phase 05 Mobile Application Flows

The initial Flutter mobile core (`apps/mobile`) implements the core user-facing flows connecting to the local cloud relay and desktop daemon:

### 2.1 Navigation & Screen Architecture
```text
+---------------------+
|   Welcome Screen    |
| (Identity, Purpose) |
+----------+----------+
           |
           v
+---------------------+
|  Connection Screen  | <---> [ Relay Endpoint Config ]
| (Relay WS, Desktop) |
+----------+----------+
           |
           v
+---------------------+
|   Sessions Screen   |
| (Claude Code State) |
+----------+----------+
           |
           v
+---------------------+
|   Approval Screen   |
| (Preview, Decisions)|
+---------------------+
```

### 2.2 Connection & Authentication Flow
1. **Welcome:** User opens the application. Explains that Kadivox Desktop is required. Offers primary "Connect to Desktop" action.
2. **Relay Negotiation:** Connects via authenticated WebSocket (`ws://<host>:8787/ws`) with `Authorization: Bearer <token>`.
3. **Handshake:** Sends `handshake.hello` specifying protocol version `1` and platform metadata. Awaits `handshake.welcome` before entering `Connected` state.
4. **Desktop Presence:** Listens for `desktop.presence`. Displays desktop hostname and online/offline status. Last confirmed communication timestamp is updated monotonically.

### 2.3 Agent Session Monitoring Flow
1. **Session Updates:** Listens for `session.update` from the desktop daemon.
2. **Privacy Bounding:** Displays session identifier, active tool name, status (`idle`, `running`, `waiting_approval`), and project working directory (`cwd`). Full agent conversation transcripts are never collected, transmitted, or displayed.
3. **Empty State:** When no sessions exist, displays a clear empty state encouraging the user to launch Claude Code in their project directory on the desktop.

### 2.4 Remote Approval Lifecycle & Safety Guarantees
1. **Request Reception:** `approval.request` is received with request ID, session ID, tool name, summary, bounded tool input preview, canonical action digest, and server-provided expiry (`expires_at`).
2. **Prominent Alert:** Displays prominent badge/banner on the sessions list and navigates to the Approval Screen.
3. **Action Review:** Shows high-level summary and syntax-formatted code preview.
4. **Truncation Security Policy:**
   - If `is_truncated: true` and the tool is `Bash`, remote approval is strictly disabled. The screen displays:
     *"Cannot safely approve this action remotely. Truncated command must be reviewed on desktop."*
   - User may explicitly deny the action remotely, or handle it in the desktop terminal.
5. **Decision Interaction:**
   - **Deny Action:** Clear, immediately accessible destructive button (red outline). Submits `{ decision: "deny" }`.
   - **Allow Action:** Requires deliberate two-step interaction ("Allow Action" -> "Confirm Allow?") to prevent accidental taps.
   - **Single-Use Guard:** Tapping locks the controls (`isSubmitting: true`) and prevents duplicate submissions.
   - **Countdown Timer:** Monotonic countdown from `expires_at`. When remaining seconds reach 0, controls are automatically disabled, and state transitions to `Expired`.
6. **Authoritative Resolution:** After submitting, the UI displays a waiting state until `approval.resolved` is received from the desktop daemon via cloud relay. Unrelated resolution events for other requests are ignored.
