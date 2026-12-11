# Agent Integrations

## 1. Adapter Model

Kadivox connects to local AI coding agents via a decoupled adapter model inside the desktop companion service (`apps/desktop`). Each supported agent has a dedicated adapter that translates agent-specific events and mechanisms into the standardized internal Kadivox protocol:

- **Session tracking:** Detect active sessions, identify session ID, working directory, and lifecycle state.
- **Activity stream:** Stream high-level status updates (tool execution, files modified, progress).
- **Approval interception:** Capture pending permission/approval requests with rich context.
- **Decision dispatch:** Deliver user decisions (allow/deny) to the agent promptly.
- **Question handling:** Relay agent questions to the mobile client and submit answers back.
- **Cancellation:** Safely interrupt or cancel active tasks.

In accordance with [AGENTS.md](../AGENTS.md) and [SECURITY.md](../SECURITY.md), Kadivox:
- Never executes or hosts AI models itself.
- Never asks for, stores, or transmits users' AI provider API keys or credentials.
- Connects only through documented, supported interfaces.
- Strictly prohibits screen scraping, unvetted terminal emulation hacks, or undocumented internal APIs.

---

## 2. Primary Sources Consulted

This investigation evaluated two candidate coding agents using official primary documentation and repositories:

1. **Claude Code (Anthropic)**
   - Official Lifecycle Hooks Documentation: [https://code.claude.com/docs/en/hooks](https://code.claude.com/docs/en/hooks)
   - Configuration & Settings Reference: [https://code.claude.com/docs/en/settings](https://code.claude.com/docs/en/settings)
   - Agent SDK & Permission Architecture: [https://code.claude.com/docs/en/sdk](https://code.claude.com/docs/en/sdk)

2. **OpenAI Codex CLI & App Server (OpenAI)**
   - Codex App Server Protocol: [https://developers.openai.com/codex/app-server](https://developers.openai.com/codex/app-server)
   - Official Open-Source Implementation: [https://github.com/openai/codex/tree/main/codex-rs/app-server](https://github.com/openai/codex/tree/main/codex-rs/app-server)
   - Remote Connections & Security Guidelines: [https://developers.openai.com/codex/remote-connections](https://developers.openai.com/codex/remote-connections)

---

## 3. Capability Assessment & Comparison Matrix

Every required capability is evaluated against primary sources and classified as:
- **VERIFIED:** Demonstrated through an official interface or reproducible test on this machine.
- **DOCUMENTED:** Explicitly supported and specified in primary documentation, but not tested on a live agent installation.
- **PARTIAL:** Only some required behavior is supported, or significant operational constraints exist.
- **UNSUPPORTED:** No appropriate supported interface exists.
- **UNKNOWN:** Insufficient evidence from primary sources.

| Capability | Claude Code (Lifecycle Hooks) | OpenAI Codex (App Server Protocol) | Analysis & Tradeoffs |
|---|---|---|---|
| **1. Detect active agent session** | **VERIFIED** | **PARTIAL** | Claude Code fires `SessionStart` (types: startup, resume, clear, compact, fork) and `SessionEnd`. *Hook engine note:* Claude Code supports `command` and `mcp_tool` hooks for `SessionStart` (not `http`); session detection uses a minimal command hook (e.g. `curl` or native helper) forwarding to loopback HTTP. Codex app-server requires sessions to be initiated via `thread/start` or connected to `codex app-server` via `codex --remote`; unmanaged local `codex` CLI terminal sessions cannot be detected. |
| **2. Identify session & working directory** | **VERIFIED** | **DOCUMENTED** | Verified live on Claude Code v2.1.299: payload delivers `session_id`, `cwd`, and `transcript_path` across `SessionStart`, `PermissionRequest`, `Stop`, and `SessionEnd`. Codex passes `threadId`, `turnId`, and `cwd` across `thread/*` and `turn/*` messages. |
| **3. Observe meaningful agent activity** | **VERIFIED** | **DOCUMENTED** | Verified live: Claude Code emits `SessionStart`, `PermissionRequest`, `Stop`, and `SessionEnd`. Codex streams rich events: `item/started`, `item/reasoning/textDelta`, `item/commandExecution/outputDelta`, `turn/diff/updated`, `item/completed`. |
| **4. Detect actual permission/approval request** | **VERIFIED** | **DOCUMENTED** | Verified live: Claude Code fires `PermissionRequest` HTTP hook specifically when a sensitive tool prompt (e.g. `Bash` command) is evaluated. Codex sends explicit JSON-RPC requests: `item/commandExecution/requestApproval`, `item/fileChange/requestApproval`, and `item/permissions/requestApproval`. |
| **5. Obtain sufficient details to explain action** | **VERIFIED** | **DOCUMENTED** | Verified live: Claude Code delivers `tool_name` ("Bash"), structured `tool_input` (`{"command": "..."}`), `cwd`, `session_id`, and `permission_suggestions`. Codex provides `command`, `cwd`, `reason`, `commandActions`, `proposedExecpolicyAmendment`, `networkApprovalContext`, and diff patches for file changes. |
| **6. Receive explicit allow or deny decision** | **VERIFIED** | **DOCUMENTED** | Verified live: Claude Code strictly enforces `{ hookSpecificOutput: { decision: { behavior: "allow" \| "deny", message?: string } } }`. Deny stops execution and returns denial message; allow executes tool and continues turn. Codex accepts decisions: `accept`, `acceptForSession`, `decline`, `cancel`, or `acceptWithExecpolicyAmendment`. |
| **7. Deliver decision to correct pending request** | **VERIFIED** | **DOCUMENTED** | Verified live: Claude Code awaits synchronous HTTP response to the POST request within timeout. Concurrency verification (TEST-08) proved Claude Code serializes multiple tool permission requests in order of execution. Codex correlates decisions via standard JSON-RPC `id`, followed by server confirmation notification `serverRequest/resolved`. |
| **8. Detect when agent asks user a question** | **PARTIAL** | **DOCUMENTED** | Verified live: `AskUserQuestion` does **not** fire `PermissionRequest` hooks; in interactive terminal sessions, it renders a terminal TUI prompt. Remote question interception is officially supported only in non-interactive/SDK modes via `PreToolUse` hook with `updatedInput`. Codex natively supports structured questions via `item/tool/requestUserInput` with choices and free-form input. |
| **9. Deliver response to user question** | **PARTIAL** | **DOCUMENTED** | In Claude Code headless/SDK mode, `PreToolUse` hook returns `updatedInput: { questions: [...], answers: { [q]: a } }`. Interactive TUI mode requires OD-12 terminal idle delay handling. Codex returns a structured JSON-RPC response with answers to `item/tool/requestUserInput`. |
| **11. Recover after service restart or connection loss** | **VERIFIED** | **PARTIAL** | Verified live on Claude Code v2.1.299: with `"onFailure": "block"` configured in `settings.json` (requires Claude Code v2.1.295+), Claude Code strictly blocks tool execution upon socket hangup, connection reset, HTTP 502 error, or hook timeout, guaranteeing fail-closed behavior. Under default `"onFailure": "continue"`, Claude Code does not block. Codex keeps threads for 30 minutes, but in-flight unhandled requests fail on ungraceful shutdown. |

> **Live Verification Summary (Phase 02.2):** Validated on Linux host (`Linux 7.1.5+kali-amd64`) against installed Claude Code `v2.1.299 (Claude Code)`. Core permission interception, allow/deny dispatch, serialization, and fail-closed crash/timeout handling were verified using live executable tests (TEST-01 through TEST-08). Interactive question interception remains classified as PARTIAL (TEST-09).

---

## 4. Evaluation of Integration Approaches

### Approach A: Attaching to Existing Interactive Sessions
In this approach, the user opens their standard terminal emulator, types `claude` (or the agent command), and interacts normally. Kadivox runs as a silent background companion.

- **Claude Code:** Naturally designed for this via user-level configuration (`~/.claude/settings.json`). Any terminal running Claude Code fires HTTP hooks to localhost.
  - *Workflow impact:* Zero workflow change for the developer. They continue using their terminal as usual. When they step away from their desk, permission requests and notifications reach their phone.
  - *Configuration burden:* Requires adding hook definitions to `~/.claude/settings.json` during Kadivox onboarding. This must be an explicit, user-authorized, and cleanly reversible action.
  - *Concurrency & Race Conditions:* In interactive terminal sessions, if the user is sitting at their computer, Claude Code presents the prompt in the terminal. The hook runs synchronously. If the phone responds first or the user hits enter in the terminal first, the first decision unblocks the prompt.

- **OpenAI Codex:** **Does not support passive attachment** to standard interactive CLI sessions.
  - The standard `codex` CLI binary does not feature lifecycle HTTP hooks.
  - To interact with Codex remotely, the user must run `codex app-server --listen ...` and connect with `codex --remote ws://...`. This requires an entirely different workflow and command sequence.

### Approach B: Starting and Managing Agent Sessions
In this approach, the Kadivox desktop service spawns and supervises the agent process as a child process (e.g. running `claude -p` or launching a Codex `app-server` session).

- **Claude Code:** Supports headless execution via `claude -p` or the Claude Agent SDK with `canUseTool` callbacks and `--permission-prompt-tool`. This enables complete remote session driving, but prevents the user from typing directly in a local terminal window unless Kadivox implements a full terminal multiplexer/PTY (which violates our core scope boundary against remote shell/terminal streaming).
- **OpenAI Codex:** Excels at this model. The `app-server` protocol is designed specifically for IDE extensions and host applications to embed Codex. However:
  - Official documentation states: *"The app-server command and WebSocket transport are experimental and aren’t supported for production workloads."*
  - Official documentation warns: *"Non-loopback WebSocket listeners currently allow unauthenticated connections by default during rollout..."*

---

## 5. Remote Approval Safety Model

Remote permission approvals must be protected against network interception, replay attacks, session confusion, and timing windows. The safety model is designed as follows:

```
[Phone (Paired Device)]
        |
        | 1. Signed Decision (DecisionID, RequestID, ActionDigest, Decision, Timestamp)
        v
[Cloud Relay (DO)]
        |
        | 2. Authenticated Relay
        v
[Desktop Service (Kadivox)]
        |
        | 3. Validate & Correlate:
        |    - Device signature matches paired installation
        |    - RequestID is currently pending
        |    - Timestamp < ExpiresAt (TTL valid)
        |    - ActionDigest matches pending action
        |    - Transition state: Pending -> Resolved
        v
[Local Agent (Claude Code Hook)]
```

### 1. Strict Request Binding & Identification
- When an agent generates a permission request (e.g., via `PermissionRequest` hook), the desktop companion generates a unique, single-use `request_id` (UUIDv7).
- The desktop computes an immutable **Action Digest** (SHA-256 over canonicalized `tool_name` + `tool_input` + `cwd`).
- The desktop registers the request in an in-memory pending table:
  ```rust
  struct PendingApproval {
      request_id: Uuid,
      session_id: String,
      tool_name: String,
      action_digest: [u8; 32],
      created_at: Instant,
      expires_at: Instant,
      status: RequestStatus, // Pending, Approved, Denied, Expired, Cancelled
  }
  ```

### 2. Time-To-Live (TTL) & Expiration
- Every pending request is assigned a strict expiration deadline (default: 90 seconds, configurable up to 300 seconds, strictly within Claude Code's 600s hook timeout).
- If the phone does not respond before `expires_at`, the desktop transitions the request to `Expired` and returns an explicit `deny` to the local agent.

### 3. Fail-Closed Principles
- **No Ambiguity:** If the request ID is unknown, expired, or already resolved, the action is rejected.
- **Action Verification:** The mobile response must include the `action_digest`. If the digest does not match the pending request, the decision is rejected immediately (protecting against TOCTOU or parameter substitution).
- **Service Termination / Abrupt Crash:** If the desktop service process is killed or crashes abruptly, it cannot execute code to send an HTTP response. The local TCP connection drops. Whether Claude Code blocks the pending action depends on Claude Code's hook engine and requires `"onFailure": "block"` in `.claude/settings.json`. Live verification against a Claude Code binary is required to confirm exact behavior.
- **Graceful Shutdown:** If the desktop service receives a graceful shutdown signal (`SIGTERM`/`SIGINT`), it immediately dispatches an explicit `deny` response to any pending Claude Code HTTP hook before unbinding.
- **Disconnection (Mobile):** If the mobile device is offline or unreachable, the pending request times out at the local desktop TTL (e.g. 90s) and the desktop dispatches an explicit `deny` to Claude Code.
- **UI State on Connection Loss:** If connection is lost or interrupted, mobile and desktop UIs must display "Connection Lost / Result Uncertain", rather than claiming an action was successfully denied by Kadivox.

### 4. Replay & Duplicate Protection
- Every `request_id` is strictly single-use.
- The desktop enforces a strict state machine: `Pending -> Approved | Denied | Expired | Cancelled`.
- Any subsequent decision for a non-`Pending` request is discarded as a duplicate no-op.

---

## 6. Live Agent Executable Verification Results (Phase 02.2)

In Phase 02.2, a complete live verification suite was executed against the actual Claude Code executable binary (`2.1.299 (Claude Code)`) running on Kali Linux (`Linux 7.1.5+kali-amd64`).

### 6.1 Test Environment & Configuration
- **Host OS:** Linux 7.1.5+kali-amd64
- **Node.js:** v24.19.0 / npm 11.19.0
- **Claude Code Version:** `2.1.299` (meets `v2.1.295+` requirement for `"onFailure": "block"`)
- **Isolation:** Standalone worktree in scratch directory; zero changes to user `~/.claude/settings.json` or global shell configs.
- **Harness:** Local HTTP receiver on `127.0.0.1:4049`; Anthropic streaming SSE bridge on `127.0.0.1:8080`.

### 6.2 Test Results Matrix (TEST-01 to TEST-09)

| Test ID | Test Scenario | Expected Behavior | Observed Behavior | Status | Evidence |
|---|---|---|---|---|---|
| **TEST-01** | Session Detection | Detect session start, session UUID, CWD, transcript path, and session end. | Captured `SessionStart` via command hook forwarding to HTTP, `SessionEnd` via HTTP hook. Received `session_id`, `cwd`, `transcript_path`, and `source: "startup"`. | **PASS** | LIVE VERIFIED |
| **TEST-02** | Permission Request Detection | Detect sensitive tool call (`Bash`), receive command, CWD, session ID. | `PermissionRequest` HTTP hook fired immediately upon sensitive bash command (`rm -rf ...`). Captured full `tool_name: "Bash"`, `tool_input: {"command": ...}`, `session_id`. | **PASS** | LIVE VERIFIED |
| **TEST-03** | Remote-Equivalent Denial | Receiver returns `{ "decision": { "behavior": "deny" } }`. Action blocked. | Claude Code aborted tool execution; target file was NOT created/deleted. Tool result reported explicit denial. | **PASS** | LIVE VERIFIED |
| **TEST-04** | Remote-Equivalent Approval | Receiver returns `{ "decision": { "behavior": "allow" } }`. Action executed. | Claude Code executed tool (`touch /tmp/kavodix_approved_target.txt`); file creation verified on disk. | **PASS** | LIVE VERIFIED |
| **TEST-05** | Timeout and Expiry | Receiver delays response past hook timeout (3s). Hook times out. | Claude Code aborted tool call with `timed out; blocking because onFailure is "block"`. Late response arriving after timeout threw broken pipe / was discarded. Target file was NOT created. | **PASS** | LIVE VERIFIED |
| **TEST-06** | Receiver Crash | Abrupt socket closure / reset while request pending. Fail closed. | Claude Code aborted tool call with `failed; blocking because onFailure is "block"\nsocket hang up`. Target file was NOT created. | **PASS** | LIVE VERIFIED |
| **TEST-07** | Connection Interruption | HTTP 502 / connection drop while request pending. Fail closed. | Claude Code aborted tool call with `failed; blocking because onFailure is "block"\nHTTP 502`. Target file was NOT created. | **PASS** | LIVE VERIFIED |
| **TEST-08** | Concurrent Requests | Multiple tool calls in single assistant turn. Test correlation. | Claude Code evaluated permission requests sequentially per tool_use block in turn order. Both requests correlated and executed in order. | **PASS** | LIVE VERIFIED |
| **TEST-09** | Agent Questions | Intercept `AskUserQuestion` tool via hooks. | `AskUserQuestion` does **not** trigger `PermissionRequest` hooks; in interactive terminal sessions, it renders a terminal TUI prompt. Remote question interception is officially supported only in non-interactive/SDK modes via `PreToolUse` hook with `updatedInput`. | **PARTIAL** | LIVE VERIFIED & DOCUMENTED |

### 6.3 Critical Hook Engine Insights
1. **`SessionStart` Hook Limitation:** Claude Code's official hooks engine supports `command` and `mcp_tool` hooks for `SessionStart` and `Setup`. It does **not** support `http`, `prompt`, or `agent` hooks on `SessionStart`. Kadivox Desktop implements `SessionStart` capture by registering a minimal command hook (e.g. `curl -s -X POST http://127.0.0.1:<port>/hooks/session-start -d @-` or a native Kadivox hook helper binary).
2. **`PermissionRequest` HTTP Hook:** Claude Code natively supports `type: "http"` for `PermissionRequest`, `SessionEnd`, and `Stop`. Synchronous JSON responses directly control tool approval.
3. **Fail-Closed Verification:** Live failure injection confirmed that with `"onFailure": "block"` configured in `.claude/settings.json` (requires Claude Code v2.1.295+), Claude Code guarantees fail-closed behavior on workstation crash, socket hangup, HTTP 502, or timeout.

---

## 7. Comparative Recommendation

### Recommendation: Claude Code as First Integration
**Claude Code is recommended as the first agent integration for Kadivox.**

**Key Rationale:**
1. **Interactive Attachment:** Claude Code's lifecycle HTTP hook architecture enables Kadivox to attach to **existing terminal sessions** across the user's computer via `~/.claude/settings.json` without wrapping, replacing, or hijacking the user's terminal.
2. **Stability & Maturity:** Claude Code hooks are an officially documented, stable feature. In contrast, OpenAI Codex's `app-server` WebSocket interface is explicitly designated as *"experimental and unsupported for production workloads"*.
3. **Least Privilege & Security:** Hooks operate via local HTTP requests on loopback (`127.0.0.1`). Kadivox does not require access to API credentials, auth tokens, or model execution environments.

### Roadmap for Agent Integrations
- **Phase 04 (Desktop Core):** Implement the `ClaudeCodeAdapter` in Rust targeting the HTTP lifecycle hooks interface (`SessionStart`, `PermissionRequest`, `Notification`, `Stop`, `SessionEnd`). [COMPLETED]
- **Future Phases (Backlog):** Re-evaluate OpenAI Codex when `app-server` graduates from experimental status, prioritizing it for headless, managed background sessions.

---

## 8. Rust Desktop Core & Claude Code Integration (Phase 04 Implementation)

In Phase 04, the desktop companion service was implemented as a native Rust daemon in `apps/desktop`.

### 8.1 Architecture & Subsystem Separation
The service separates core responsibilities into decoupled modules:
- **`server::http`:** Loopback-only HTTP server binding strictly to `127.0.0.1:4049` via Axum. Enforces `64 KiB` request body limits (`DefaultBodyLimit::max(64 * 1024)`), explicit connection timeouts, and route multiplexing (`/health`, `/hooks/claude/session-start`, `/hooks/claude/permission-request`, `/hooks/claude/session-end`).
- **`adapter::claude_code`:** Validates incoming Claude Code hook payloads, manages session lifecycle via `SessionTracker`, formats bounded preview strings ($4\text{ KiB} / 50\text{ lines}$ max), computes canonical RFC 8785 action digests, registers pending approvals, dispatches `approval.request` envelopes over the cloud channel, and awaits authorization decisions.
- **`fsm::approval`:** Finite State Machine managing pending approval requests (`Pending -> Approved | Denied | Expired | Cancelled | Interrupted`). Enforces single-use atomic resolution, action digest verification, session ID matching, 90-second expiration checks, and fail-closed resolution upon daemon shutdown.
- **`protocol::canonical`:** Computes deterministic SHA-256 action digests using `serde_jcs` conforming to RFC 8785:
  $$\text{action\_digest} = \text{SHA256}(\text{canonical}(\{ \text{cwd}, \text{tool\_input}, \text{tool\_name} \}))$$
- **`session::tracker`:** Minimal in-memory tracker for active Claude Code session IDs and working directories. No transcripts or process trees are scanned or stored.
- **`cloud::client`:** Outbound WebSocket client connecting to the Cloud Relay (`ws://127.0.0.1:8787/ws`) with authenticated development credentials (`Authorization: Bearer <token>`), version negotiation, and exponential backoff retry. Dispatches mobile decisions into the `ApprovalManager` and broadcasts `approval.resolved` state.

### 8.2 Service Operation
- **Starting the daemon:**
  ```bash
  cd apps/desktop
  cargo run --bin kadivox-desktop
  ```
  Environment configuration (optional):
  - `KADIVOX_LISTEN_ADDR`: Local bind socket (default `127.0.0.1:4049`).
  - `KADIVOX_CLOUD_URL`: Cloud relay WebSocket URL (default `ws://127.0.0.1:8787/ws`).
  - `KADIVOX_INSTALLATION_ID`: Installation UUID (default `inst_A`).
  - `KADIVOX_AUTH_TOKEN`: Development token (default `token_desktop_instA`).
  - `KADIVOX_APPROVAL_TIMEOUT_MS`: Default request TTL (default `90000`).
  - `KADIVOX_HOOK_SECRET`: Shared local loopback hook secret (`X-Kadivox-Hook-Secret`). If omitted, the daemon generates a fresh 256-bit secret at startup and writes it with `0600` permissions to `$XDG_RUNTIME_DIR/kadivox-hook.secret` (or `/tmp/kadivox-hook.secret`).
- **Stopping the daemon:** Send `SIGINT` (Ctrl+C) or `SIGTERM`. The daemon stops listening, fails closed all active pending requests with explicit denials (broadcasting `approval.resolved` and offline `desktop.presence`), removes any ephemeral runtime secret file, disconnects the WebSocket cleanly, and terminates.

### 8.3 Disposable Claude Code Project Hook Configuration
To attach a test workspace to Kadivox Desktop without modifying global developer settings:
Create `.claude/settings.json` (or pass `--settings <path>`):
```json
{
  "hooks": {
    "SessionStart": [
      {
        "matcher": "startup|resume",
        "hooks": [
          {
            "type": "command",
            "command": "curl -s -X POST http://127.0.0.1:4049/hooks/claude/session-start -H 'Content-Type: application/json' -H \"X-Kadivox-Hook-Secret: $KADIVOX_HOOK_SECRET\" -d @-"
          }
        ]
      }
    ],
    "PermissionRequest": [
      {
        "matcher": "*",
        "hooks": [
          {
            "type": "http",
            "url": "http://127.0.0.1:4049/hooks/claude/permission-request",
            "headers": {
              "X-Kadivox-Hook-Secret": "$KADIVOX_HOOK_SECRET"
            },
            "allowedEnvVars": ["KADIVOX_HOOK_SECRET"],
            "timeout": 120,
            "onFailure": "block"
          }
        ]
      }
    ],
    "SessionEnd": [
      {
        "matcher": "*",
        "hooks": [
          {
            "type": "http",
            "url": "http://127.0.0.1:4049/hooks/claude/session-end",
            "headers": {
              "X-Kadivox-Hook-Secret": "$KADIVOX_HOOK_SECRET"
            },
            "allowedEnvVars": ["KADIVOX_HOOK_SECRET"],
            "timeout": 5
          }
        ]
      }
    ]
  }
}
```

### 8.4 Verified Capabilities & Limitations
- **VERIFIED:**
  - Real Claude Code CLI v2.1.299 permission interception.
  - Full round-trip allow dispatch: mobile decision executes harmless tool (`touch ...`).
  - Full round-trip deny dispatch: mobile decision blocks sensitive tool call.
  - Fail-closed behavior on daemon crash / termination, hook timeout, and digest tampering.
  - Loopback-only socket binding (`127.0.0.1`).
  - 64 KiB request size limits enforced.
- **SIMULATED:**
  - Mobile client transport: simulated via Node.js WebSocket client connecting to the Cloud Relay prototype using test auth tokens (`token_mobile_A1`).
  - Digital signatures: verified at message format level; cryptographic Ed25519 hardware signing is deferred to Phase 05/06 mobile keystore implementation.
- **NOT IMPLEMENTED (Strict Scope Boundaries):**
  - No GUI / system tray onboarding (Phase 08).
  - No automatic background system service installation.
  - No LAN mDNS discovery.
  - No persistent transcript collection.
