# Testing Specification & Verification Plan

> **Status:** Active verification. Protocol contracts and Cloud Relay test suites implemented and verified in Phase 03 (37 tests passing). Desktop and Mobile test suites remain specification until their respective phases.

This document defines the formal test suites, validation criteria, security negative tests, and verification requirements across all Kadivox components.

---

## 1. Component Testing Requirements

| Component | Language / Framework | Mandatory Test Types | Pass Criteria | Status |
|---|---|---|---|---|
| **Protocol (`packages/protocol`)** | TypeScript / Vitest | Schema validation, serialization determinism (RFC 8785 canonical JSON), framing & 64 KiB boundary enforcement. | 100% schema validation across sample fixtures; identical canonical hashes. | **VERIFIED (14/14 PASS)** |
| **Cloud Services (`services/cloud`)** | TypeScript / Vitest | Unit tests, Durable Object WebSocket routing, Hibernation tag routing, reconnect state resync, client identity verification, cross-tenant isolation, fail-closed dev-auth guard, HTTP endpoints. | All DO routing, rejection, resync, and isolation tests pass. | **VERIFIED (29/29 PASS)** |
| **Desktop Companion (`apps/desktop`)** | Rust (`cargo test`) | Unit tests, approval state machine property tests (`SEC-07`), UTF-8 preview bounding, `T-9` loopback hook secret auth, presence/session sync, RFC 8785 JCS test vectors. | 100% coverage on approval FSM transitions; zero warnings; zero `allow(dead_code)`. | **VERIFIED (16/16 PASS)** |
| **Mobile Application (`apps/mobile`)** | Dart / Flutter (`flutter test`) | Widget tests (dark + light theme), protocol framing & JCS tests, approval UI state & disconnect uncertainty (`ADR-013`), in-place endpoint reconnect & `correlation_id` tests. | Zero analyzer warnings (`flutter analyze`), all unit and widget suites pass. | **VERIFIED (30/30 PASS)** |
| **Public Website (`apps/web`)** | Next.js / TypeScript | Type check (`tsc`), responsive rendering, OS-detection tests with manual platform override, release manifest rendering, reduced-motion/transparency fallbacks (`ADR-018`). | Type check passes; non-existent releases show "Coming Soon". | Phase 08 |

### 1.1 Executed Phase 03 Test Suites
1. **`@kadivox/protocol` (`packages/protocol/tests/protocol.test.ts` - 14 tests):**
   - Envelope validation for `handshake.hello`, `approval.request`, `approval.decision`.
   - Enforcement of digital signature requirement on `approval.decision`.
   - Rejection of unsupported protocol versions and unknown message types.
   - Rejection of malformed JSON and frames exceeding 64 KiB boundary (`65,537 bytes`).
   - Round-trip serialization and deserialization.
   - RFC 8785 canonical JSON key lexicographical sorting independent of insertion order.
   - Authoritative RFC 8785 test vectors verification.
   - Deterministic SHA-256 action digest calculation across variations in key insertion order.
2. **`@kadivox/cloud` (`services/cloud/tests/relay.test.ts`, `worker.test.ts`, `live_relay_probe.ts` - 31 tests):**
   - Correct routing between desktop and mobile client connections.
   - Multi-device broadcast (1 desktop -> N mobile devices).
   - Targeted routing from mobile back to desktop.
   - Transport identity verification: rejection of spoofed `from` fields (`AUTH_UNAUTHORIZED_SENDER`).
   - Tenant isolation: rejection of cross-installation routing (`CROSS_INSTALLATION_FORBIDDEN`).
   - Frame boundary enforcement: rejection of frames exceeding 64 KiB (`PAYLOAD_TOO_LARGE`).
   - Destination unreachable handling: returning `DESTINATION_UNREACHABLE` when destination client is offline.
   - WebSocket Hibernation state preservation and tag-based query verification.
   - Development-only authentication provider: token validation, role separation, expiry rejection, revocation rejection.
   - Cloudflare Worker HTTP routing: `GET /health` (200 OK + version), `GET /v1/pairing/ticket` (401 without auth, 501 authenticated stub), `GET /ws` query parameter validation (400 on missing params, 401 on invalid token, 101 WebSocket upgrade).
   - Live probe against running Wrangler dev instance: 6/6 tests PASS.

### 1.2 Executed Phase 04 Test Suites
1. **`apps/desktop` Unit & Integration Tests (`cargo test` - 18 tests):**
   - RFC 8785 canonicalization determinism (`test_rfc_8785_canonicalization`).
   - Authoritative cross-language interoperability vectors matching `@kadivox/protocol` (`test_cross_language_interoperability_vectors`).
   - Action digest context isolation across distinct `tool_name` and `cwd` values (`test_action_digest_isolation`).
   - FSM single-use atomic resolution (`test_fsm_allow_lifecycle`).
   - FSM duplicate decision rejection (`test_fsm_rejects_duplicate_decision`).
   - FSM digest mismatch rejection (`test_fsm_rejects_digest_mismatch`).
   - FSM expiry rejection and fail-closed resolution (`test_fsm_rejects_expired_decision`).
   - Strict loopback-only binding enforcement (`test_sec_loopback_binding_enforcement`).
   - HTTP endpoint health and 64 KiB body limit enforcement (`test_sec_http_endpoints_and_size_limits`).
   - Full round-trip allow and deny dispatch (`test_full_roundtrip_allow_and_deny_flow`).
   - Fail-closed denial on abrupt daemon shutdown (`test_sec_fail_closed_on_shutdown`).
2. **Real Claude Code CLI End-to-End Suite (`tests/e2e_integration_test.py` - 7 tests):**
   - `0. Cloud Relay Health Check`: PASS.
   - `1. Rust Desktop Core Health Check`: PASS.
   - `TEST E2E-01: Approved Action Execution`: PASS. Real Claude Code CLI executes harmless tool (`touch /tmp/kavodix_e2e_approved.txt`) after mobile decision dispatched via Cloud Relay.
   - `TEST E2E-02: Denied Action Blocked`: PASS. Real Claude Code CLI blocks tool execution when mobile dispatches explicit denial. Target file is NOT created.
   - `TEST E2E-03: Mismatched Digest Rejected`: PASS. Decision with tampered action digest is rejected by desktop FSM; tool execution remains blocked.
   - `TEST E2E-04: Expired Request Blocked`: PASS. Late decision arriving after request expiry is rejected; tool execution remains blocked.
   - `TEST E2E-05: Service Shutdown Fail-Closed`: PASS. Sending `SIGTERM` to desktop daemon mid-flight results in immediate fail-closed denial to Claude Code.

---

## 2. Security & Protocol Negative Test Matrix

Security cannot be verified solely through happy-path unit tests. The following negative tests are mandatory before Phase 08 release authorization:

### 2.1 Approval State Machine & Decision Validation
- [x] **Test SEC-01 (Replay Rejection):** Capture a valid, signed `approval.decision` for `request_id = A`. Send it a second time. Expected: Desktop rejects with `REQUEST_ALREADY_RESOLVED`; agent receives no duplicate input. Verified in Phase 04 (`test_fsm_rejects_duplicate_decision`).
- [x] **Test SEC-02 (Action Digest Substitution):** Generate a decision with a valid signature for command `npm test`, but modify the payload to `rm -rf /`. Expected: Desktop computes digest mismatch and immediately transitions request to `DENIED`. Verified in Phase 04 (`test_fsm_rejects_digest_mismatch` & `TEST E2E-03`).
- [x] **Test SEC-03 (Expired Decision Rejection):** Artificially delay a decision until `ts > expires_at`. Expected: Desktop rejects decision with `REQUEST_EXPIRED`, fails closed, and reports "deny" to Claude Code. Verified in Phase 04 (`test_fsm_rejects_expired_decision` & `TEST E2E-04`).
- [ ] **Test SEC-04 (Unknown Device Signing):** Sign a decision using an Ed25519 keypair not in the desktop's `authorized_devices.json`. Expected: Signature validation fails; request rejected with `AUTH_INVALID_SIGNATURE`.
- [ ] **Test SEC-05 (Revoked Device Immediate Termination):** Revoke a device on Desktop. Send an approval signed by that device 100ms later. Expected: Decision rejected; Cloud Relay drops WebSocket.
- [ ] **Test SEC-06 (Concurrent Race Resolution):** Pair two mobile devices. Submit "allow" from Device 1 and "deny" from Device 2 simultaneously (within 5ms). Expected: Exactly one decision wins (first-responder); second receives `REQUEST_ALREADY_RESOLVED`.
- [x] **Test SEC-07 (Truncated Command Blind Approval Policy):** Propose a Bash command exceeding 50 lines / 4 KiB. Send an approval decision from mobile (even with `acknowledged_truncation: true`). Expected: Desktop rejects decision with `ACTION_TRUNCATED_BLOCKED` and requires direct desktop terminal review. Verified in Phase 05.1 (`test_sec_07_truncated_bash_blocked_even_with_ack` & `test_full_roundtrip_allow_deny_and_presence_session_sync`).
- [x] **Test SEC-08 (Abrupt Daemon Crash & Connection Reset):** With Claude Code waiting on an active `PermissionRequest` HTTP hook, send `SIGKILL` to the Kadivox desktop daemon or abruptly close socket. Expected: TCP connection resets. Verified in Phase 02.2 (TEST-06 & TEST-07) and Phase 04 (`TEST E2E-05`).

### 2.2 Pairing & Key Exchange Security
- [ ] **Test PAIR-01 (Mismatched SAS Code):** Simulate a Man-in-the-Middle intercepting the pairing WebSocket and substituting its own key. Expected: SAS codes generated on Desktop and Mobile differ; user clicks "Reject" on desktop; handshake aborts.
- [ ] **Test PAIR-02 (Expired Ticket Rejection):** Attempt to connect using a pairing ticket after 301 seconds. Expected: Cloudflare Worker returns 404/410; pairing rejected.
- [ ] **Test PAIR-03 (Brute-Force Rate Limiting):** Submit 5 invalid pairing tickets within 60 seconds from the same IP. Expected: HTTP 429 Too Many Requests; IP rate-limited for 15 minutes.
- [ ] **Test PAIR-04 (Single-Use Token Destruction):** Attempt to reuse a successfully paired ticket. Expected: Cloud returns 404/410; pairing ticket already deleted from D1.
- [ ] **Test PAIR-05 (Transcript Tampering Detection):** Modify `ticket_id` or `installation_id` in transit during ephemeral key exchange. Expected: Transcript hash mismatch causes derived SAS codes to diverge; pairing is rejected by the user.

### 2.3 Database & Pairing Ticket Invariants
- [ ] **Test DB-01 (Atomic Pairing Ticket Burn Cap):** Spawn 20 concurrent requests with invalid invitation hashes against a single `ticket_id` (`max_attempts = 3`). Expected: Ticket burns permanently after 3 failed attempts; subsequent requests fail with 404/410 (`ADR-012`).

---

## 3. End-to-End Integration Test Scenarios (Phase 08)

1. **Complete Approval Round-Trip:**
   - Claude Code triggers `PermissionRequest` on Linux desktop.
   - Desktop adapter generates request, computes digest, and pushes to Cloudflare DO.
   - Cloudflare DO sends push notification to mobile phone.
   - Mobile app opens, displays bounded command preview, prompts for biometric unlock.
   - User approves; signed decision routes via Cloud Relay back to desktop.
   - Desktop validates signature and digest; Claude Code executes the tool.
   - Total round-trip latency measured and reported.

2. **Network Disruption & Recovery:**
   - While an approval is pending, disconnect the mobile phone's Wi-Fi.
   - Transition to cellular 5G.
   - Verify phone re-establishes WebSocket connection and resynchronizes active pending approvals without state corruption.

---

## 4. Live Agent Integration Verification Matrix (Phase 02.2 Executable Probe)

Conducted against installed Claude Code `2.1.299 (Claude Code)` on Linux (`Linux 7.1.5+kali-amd64`).

| Test ID | Scenario | Verification Method | Outcome | Status |
|---|---|---|---|---|
| **TEST-01** | Session Detection | Live probe with `--settings` hook configuration. | `SessionStart` (via command hook) and `SessionEnd` (via HTTP hook) captured with `session_id`, `cwd`, and `source`. | **PASS** |
| **TEST-02** | Permission Request Detection | Live prompt triggering sensitive Bash command (`rm -rf ...`). | `PermissionRequest` HTTP hook fired; captured `tool_name: "Bash"`, `tool_input`, `session_id`, and `permission_suggestions`. | **PASS** |
| **TEST-03** | Remote-Equivalent Denial | HTTP receiver returned `behavior: "deny"` decision. | Claude Code aborted tool call; target file was NOT created; explicit denial returned to agent. | **PASS** |
| **TEST-04** | Remote-Equivalent Approval | HTTP receiver returned `behavior: "allow"` decision. | Claude Code executed tool (`touch ...`); target file created and verified on disk. | **PASS** |
| **TEST-05** | Timeout and Expiry | Receiver delayed response beyond hook timeout (3s). | Claude Code aborted call with `timed out; blocking because onFailure is "block"`; late response discarded; target file NOT created. | **PASS** |
| **TEST-06** | Receiver Crash | Raw socket abruptly closed while request pending. | Claude Code blocked call with `failed; blocking because onFailure is "block"\nsocket hang up`; target file NOT created. | **PASS** |
| **TEST-07** | Connection Interruption | Receiver returned HTTP 502 Bad Gateway. | Claude Code blocked call with `failed; blocking because onFailure is "block"\nHTTP 502`; target file NOT created. | **PASS** |
| **TEST-08** | Concurrent Requests | Multi-tool assistant turn with 2 tool calls. | Claude Code serialized permission requests sequentially in turn order; correlated both requests without collision. | **PASS** |
| **TEST-09** | Agent Questions | Assistant invoked `AskUserQuestion`. | Live verified that `AskUserQuestion` does **not** fire `PermissionRequest`; handled by interactive TUI in terminal; remote interception supported via `PreToolUse` in headless/SDK modes. | **PARTIAL** |

---

## 5. Phase 04 Live End-to-End Test Suite Resolution (`tests/e2e_integration_test.py`)

The Phase 04 integration test suite connects the real Claude Code v2.1.299 CLI executable to the Rust Desktop Core, local Cloudflare Workers relay, and a simulated mobile companion.

### All 7 Recorded Test Cases
1. **Case 0 (Cloud Relay Health Check):** Verifies GET `http://127.0.0.1:8787/health` returns HTTP 200 with `service: "kadivox-cloud-relay"` and `protocol_version: "1"`.
2. **Case 1 (Rust Desktop Core Health Check):** Verifies GET `http://127.0.0.1:4049/health` returns HTTP 200, confirming the Rust daemon is running and strictly bound to loopback.
3. **Case 2 (TEST E2E-01: Approved Action Execution):** Claude Code initiates tool execution; hook dispatches to Kadivox desktop; simulated mobile sends `allow`; Claude Code executes `touch /tmp/kavodix_e2e_approved.txt`; file creation verified.
4. **Case 3 (TEST E2E-02: Denied Action Blocked):** Claude Code initiates sensitive tool execution; simulated mobile sends `deny`; Claude Code halts tool execution; target file is NOT created.
5. **Case 4 (TEST E2E-03: Mismatched Action Digest Rejection):** Simulated mobile alters canonical digest to all zeroes; desktop FSM rejects decision with `DIGEST_MISMATCH`; Claude Code hook times out and fails closed; file is NOT created.
6. **Case 5 (TEST E2E-04: Expired Request Blocked):** Simulated mobile sleeps past timeout then sends `allow`; desktop FSM rejects expired request; Claude Code hook fails closed; file is NOT created.
7. **Case 6 (TEST E2E-05: Desktop Service Shutdown Fail-Closed):** Desktop daemon receives `SIGTERM` mid-flight; hook channel is immediately unblocked with failure; Claude Code blocks execution; file is NOT created.

### Verification of Reported Inconsistencies & Guarantees
- **No Permission Bypass Flags:** Confirmed that `--dangerously-skip-permissions` was not used in any real Claude Code integration tests. All permissions flowed through the Kadivox hook receiver.
- **Relay Signature Handling:** Confirmed that `DesktopSessionDO.ts` validates authenticated transport identity via WebSocket attachment (`envelope.from === attachment.clientId`) and never treats the mere presence of a `sig` field as proof of cryptographic authorization.
- **Expiry on Reconnection:** Confirmed that expired approvals in `apps/desktop/src/fsm/approval.rs` cannot be revived by client reconnection; once expired or resolved, transitions are immutable.
- **Standardized 90s Timeout:** Confirmed that `DEFAULT_APPROVAL_TIMEOUT_MS = 90_000` is consistently exported across Rust (`apps/desktop/src/protocol/messages.rs`) and TypeScript (`packages/protocol/src/constants.ts`).

---

## 6. Phase 05 Flutter Mobile Core Verification & Blocker Report

### 6.1 Flutter Application Architecture (`apps/mobile`)
The Flutter Mobile Core provides the Android & iOS companion foundation:
- **Bootstrap & Routing (`lib/main.dart`):** Configures Material 3 dark/light themes with `WelcomeScreen`.
- **Design Tokens (`lib/theme/`):** 8pt base grid, 48pt minimum touch targets, WCAG AA dark/light palettes.
- **Protocol Models (`lib/protocol/`):** Full Dart implementations of RFC 8785 canonical JSON serialization (`canonical.dart`), 64 KiB framing (`envelope.dart`), and typed payloads (`models.dart`).
- **Transport (`lib/transport/`):** `KadivoxWebSocketClient` with authenticated HTTP upgrade headers, protocol version negotiation, incoming message routing, and exponential backoff reconnection (1s to 30s).
- **State Management (`lib/state/`):** Separate `DesktopState`, `SessionState`, and `ApprovalState` (monotonic countdown, single-use submission locks, truncation security guards).
- **Screens (`lib/screens/`):** `WelcomeScreen`, `ConnectionScreen`, `SessionsScreen`, `ApprovalScreen`.

### 6.2 Host Environment Setup
With explicit user authorization, the official Flutter SDK was installed in user-space at `~/.local/share/flutter`:
- **Flutter SDK:** Channel stable, version 3.47.7.
- **Dart SDK:** Version 3.13.5.
- **Static Analysis (`flutter analyze`):** **No issues found** (0 errors, 0 warnings, 0 lints).
- **Automated Tests (`flutter test`):** **26 / 26 PASS** (100% pass rate).
- **Android SDK:** Installed in user-space at `~/Android/Sdk` (API 36.0.0, `platform-tools`/`adb`, `build-tools`, licenses accepted; verified with `flutter doctor`).
- **iOS Toolchain:** Unavailable on Linux (macOS and Xcode required).

### 6.3 Test Evidence Classification
| Category | Scope & Status |
| :--- | :--- |
| **LIVE VERIFIED** | - Real Claude Code CLI (v2.1.299) execution, denial, and shutdown fail-closed with Rust Desktop Core and local Cloudflare Workers relay.<br>- Flutter SDK & Dart runtime installed and verified on host. |
| **AUTOMATED TESTED** | - Flutter mobile unit & widget tests: **26 / 26 PASS**.<br>- Rust desktop unit & security tests: **18 / 18 PASS**.<br>- Protocol contracts & JCS cross-language vectors: **14 / 14 PASS**.<br>- Cloud relay tenant isolation & routing: **25 / 25 PASS**. |
| **SIMULATED** | Simulated mobile client harness in `tests/e2e_integration_test.py` and `services/cloud/tests/live_relay_probe.ts`. |
| **DOCUMENTED** | Complete Dart protocol models, WebSocket transport with backoff, Material 3 design tokens, and Flutter unit/widget test specifications. |
| **BLOCKED** | Live physical Android device deployment and iOS compilation on this host (due to absence of Android platform SDK and macOS respectively). |
| **NOT IMPLEMENTED** | Production cryptographic pairing (Phase 06), hardware key storage (Phase 06), push notifications (Phase 08). |
