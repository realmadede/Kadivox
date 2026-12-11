import { describe, it, expect, beforeEach } from "vitest";
import { DesktopSessionDO } from "../src/durable_objects/DesktopSessionDO.js";
import { Env } from "../src/types.js";
import {
  MockWebSocket,
  MockDurableObjectState,
  setupStandardTestTokens,
} from "./test_helpers.js";
import {
  PROTOCOL_VERSION,
  MAX_FRAME_SIZE_BYTES,
  ProtocolErrorCode,
  parseFrame,
} from "@kadivox/protocol";

// Polyfill global WebSocketPair in test environment
if (typeof globalThis.WebSocketPair === "undefined") {
  (globalThis as unknown as Record<string, unknown>).WebSocketPair = class {
    public 0: MockWebSocket;
    public 1: MockWebSocket;
    constructor() {
      this[0] = new MockWebSocket();
      this[1] = new MockWebSocket();
      this[0].peer = this[1];
      this[1].peer = this[0];
    }
  };
}

describe("DesktopSessionDO - Cloudflare Durable Object Relay Prototype", () => {
  let mockState: MockDurableObjectState;
  let mockEnv: Env;
  let sessionDO: DesktopSessionDO;

  beforeEach(() => {
    setupStandardTestTokens();
    mockState = new MockDurableObjectState();
    mockEnv = {
      DESKTOP_SESSION_DO: {} as DurableObjectNamespace,
      ENVIRONMENT: "test",
      DEV_AUTH_ENABLED: "true",
    };
    sessionDO = new DesktopSessionDO(
      mockState as unknown as DurableObjectState,
      mockEnv
    );
  });

  // Helper to establish a connected client in the DO
  async function connectClient(token: string) {
    const req = new Request("https://relay.kadivox.com/ws", {
      headers: {
        Upgrade: "websocket",
        "X-Auth-Token": token,
      },
    });

    const res = await sessionDO.fetch(req);
    expect(res.status).toBe(101);

    // The last accepted socket in mockState is the server socket
    const serverWs = mockState.acceptedSockets[mockState.acceptedSockets.length - 1];
    expect(serverWs).toBeDefined();

    return serverWs;
  }

  // =========================================================================
  // 1. Authentication Tests
  // =========================================================================
  describe("1. Authentication & Boundary Protection", () => {
    it("accepts connection with authorized desktop token", async () => {
      const serverWs = await connectClient("token_desktop_instA");
      const attachment = serverWs.deserializeAttachment() as Record<string, unknown>;

      expect(attachment.role).toBe("desktop");
      expect(attachment.clientId).toBe("inst_A");
      expect(attachment.installationId).toBe("inst_A");
    });

    it("accepts connection with authorized mobile token for same installation", async () => {
      // Connect desktop first
      await connectClient("token_desktop_instA");
      // Connect mobile A1
      const mobileWs = await connectClient("token_mobile_A1");
      const attachment = mobileWs.deserializeAttachment() as Record<string, unknown>;

      expect(attachment.role).toBe("mobile");
      expect(attachment.clientId).toBe("dev_mobile_A1");
      expect(attachment.installationId).toBe("inst_A");
    });

    it("rejects connection with missing credentials (401)", async () => {
      const req = new Request("https://relay.kadivox.com/ws", {
        headers: { Upgrade: "websocket" }, // No token
      });
      const res = await sessionDO.fetch(req);
      expect(res.status).toBe(401);
      const body = await res.json() as Record<string, unknown>;
      expect(body.error).toBe(ProtocolErrorCode.AUTH_MISSING_CREDENTIALS);
    });

    it("rejects connection with invalid credentials (401)", async () => {
      const req = new Request("https://relay.kadivox.com/ws", {
        headers: {
          Upgrade: "websocket",
          "X-Auth-Token": "completely_bogus_token",
        },
      });
      const res = await sessionDO.fetch(req);
      expect(res.status).toBe(401);
      const body = await res.json() as Record<string, unknown>;
      expect(body.error).toBe(ProtocolErrorCode.AUTH_INVALID_CREDENTIALS);
    });

    it("rejects connection with expired credentials (401)", async () => {
      const req = new Request("https://relay.kadivox.com/ws", {
        headers: {
          Upgrade: "websocket",
          "X-Auth-Token": "token_expired",
        },
      });
      const res = await sessionDO.fetch(req);
      expect(res.status).toBe(401);
      const body = await res.json() as Record<string, unknown>;
      expect(body.error).toBe(ProtocolErrorCode.AUTH_EXPIRED_CREDENTIALS);
    });

    it("rejects connection with revoked credentials (401)", async () => {
      const req = new Request("https://relay.kadivox.com/ws", {
        headers: {
          Upgrade: "websocket",
          "X-Auth-Token": "token_revoked",
        },
      });
      const res = await sessionDO.fetch(req);
      expect(res.status).toBe(401);
      const body = await res.json() as Record<string, unknown>;
      expect(body.error).toBe(ProtocolErrorCode.AUTH_DEVICE_REVOKED);
    });

    it("rejects non-WebSocket upgrade request (426)", async () => {
      const req = new Request("https://relay.kadivox.com/ws", {
        method: "GET",
        headers: { "X-Auth-Token": "token_desktop_instA" }, // Missing Upgrade: websocket
      });
      const res = await sessionDO.fetch(req);
      expect(res.status).toBe(426);
    });
  });

  // =========================================================================
  // 2. Isolation & Cross-Installation Rejection
  // =========================================================================
  describe("2. Installation Isolation", () => {
    it("rejects client from Installation B attempting to connect to Installation A router", async () => {
      // Initialize router for Installation A
      await connectClient("token_desktop_instA");

      // Attempt to connect mobile from Installation B to this same DO instance
      const reqB = new Request("https://relay.kadivox.com/ws", {
        headers: {
          Upgrade: "websocket",
          "X-Auth-Token": "token_mobile_B1", // Bound to inst_B
        },
      });

      const res = await sessionDO.fetch(reqB);
      expect(res.status).toBe(403);
      const body = await res.json() as Record<string, unknown>;
      expect(body.error).toBe(ProtocolErrorCode.CROSS_INSTALLATION_FORBIDDEN);
    });

    it("rejects message with forged sender identity ('from' spoofing)", async () => {
      const mobileWs = await connectClient("token_mobile_A1"); // Authenticated as dev_mobile_A1

      // Mobile tries to send a message claiming to be 'inst_A' (the desktop)
      const spoofedMessage = JSON.stringify({
        v: PROTOCOL_VERSION,
        id: "msg_spoof_001",
        type: "approval.resolved",
        ts: Date.now(),
        from: "inst_A", // SPOOFED SENDER
        to: "mobile",
        payload: {
          request_id: "req_001",
          session_id: "sess_001",
          status: "approved",
          resolved_at: Date.now(),
        },
      });

      await sessionDO.webSocketMessage(mobileWs as unknown as WebSocket, spoofedMessage);

      // Verify that the DO sent an AUTH_UNAUTHORIZED_SENDER error response
      expect(mobileWs.sentMessages.length).toBeGreaterThan(0);
      const lastMsg = JSON.parse(mobileWs.sentMessages[mobileWs.sentMessages.length - 1]);
      expect(lastMsg.type).toBe("error.response");
      expect(lastMsg.payload.code).toBe(ProtocolErrorCode.AUTH_UNAUTHORIZED_SENDER);
      expect(lastMsg.payload.message).toContain("Forged sender identity rejected");
    });
  });

  // =========================================================================
  // 3. Protocol Framing & Version Negotiation
  // =========================================================================
  describe("3. Protocol Framing & Schema Enforcement", () => {
    it("negotiates handshake.hello and returns handshake.welcome", async () => {
      const desktopWs = await connectClient("token_desktop_instA");

      const hello = JSON.stringify({
        v: PROTOCOL_VERSION,
        id: "msg_h_001",
        type: "handshake.hello",
        ts: Date.now(),
        from: "inst_A",
        to: "cloud",
        payload: {
          supported_versions: ["1"],
          client_type: "desktop",
          client_version: "0.1.0",
          platform: "linux-x86_64",
        },
      });

      await sessionDO.webSocketMessage(desktopWs as unknown as WebSocket, hello);

      expect(desktopWs.sentMessages.length).toBeGreaterThan(0);
      const lastMsg = JSON.parse(desktopWs.sentMessages[desktopWs.sentMessages.length - 1]);
      expect(lastMsg.type).toBe("handshake.welcome");
      expect(lastMsg.from).toBe("cloud");
      expect(lastMsg.to).toBe("inst_A");
      expect(lastMsg.payload.selected_version).toBe("1");
    });

    it("rejects unsupported protocol version with 4400 code", async () => {
      const desktopWs = await connectClient("token_desktop_instA");

      const badVersionMsg = JSON.stringify({
        v: "2", // UNSUPPORTED
        id: "msg_bad_001",
        type: "desktop.presence",
        ts: Date.now(),
        from: "inst_A",
        to: "cloud",
        payload: { status: "online" },
      });

      await sessionDO.webSocketMessage(desktopWs as unknown as WebSocket, badVersionMsg);

      expect(desktopWs.closed).toBe(true);
      expect(desktopWs.closeCode).toBe(4400);
    });

    it("rejects frame exceeding 64 KiB with 4408 code", async () => {
      const desktopWs = await connectClient("token_desktop_instA");

      const oversizedFrame = "A".repeat(MAX_FRAME_SIZE_BYTES + 10);
      await sessionDO.webSocketMessage(desktopWs as unknown as WebSocket, oversizedFrame);

      expect(desktopWs.closed).toBe(true);
      expect(desktopWs.closeCode).toBe(4408);
    });

    it("rejects malformed JSON", async () => {
      const desktopWs = await connectClient("token_desktop_instA");

      await sessionDO.webSocketMessage(desktopWs as unknown as WebSocket, "{ malformed: JSON ");

      expect(desktopWs.sentMessages.length).toBeGreaterThan(0);
      const lastMsg = JSON.parse(desktopWs.sentMessages[desktopWs.sentMessages.length - 1]);
      expect(lastMsg.type).toBe("error.response");
      expect(lastMsg.payload.code).toBe(ProtocolErrorCode.INVALID_MESSAGE);
    });
  });

  // =========================================================================
  // 4. Message Routing & Multi-Client Reliability
  // =========================================================================
  describe("4. End-to-End Routing & Multi-Client Coordination", () => {
    it("routes approval.request from Desktop to authorized Mobile client", async () => {
      const desktopWs = await connectClient("token_desktop_instA");
      const mobileWs = await connectClient("token_mobile_A1");

      const approvalReq = JSON.stringify({
        v: PROTOCOL_VERSION,
        id: "msg_req_001",
        type: "approval.request",
        ts: Date.now(),
        from: "inst_A",
        to: "dev_mobile_A1",
        payload: {
          request_id: "req_001",
          session_id: "sess_001",
          cwd: "/home/user/project",
          tool_name: "Bash",
          summary: "Execute npm test",
          tool_input_preview: { command: "npm test" },
          is_truncated: false,
          action_digest: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
          expires_at: Date.now() + 60000,
        },
      });

      await sessionDO.webSocketMessage(desktopWs as unknown as WebSocket, approvalReq);

      // Verify that Mobile A1 received the approval.request
      expect(mobileWs.sentMessages.length).toBeGreaterThan(0);
      const received = JSON.parse(mobileWs.sentMessages[mobileWs.sentMessages.length - 1]);
      expect(received.type).toBe("approval.request");
      expect(received.payload.tool_name).toBe("Bash");
      expect(received.payload.summary).toBe("Execute npm test");
    });

    it("routes signed approval.decision from Mobile client to Desktop", async () => {
      const desktopWs = await connectClient("token_desktop_instA");
      const mobileWs = await connectClient("token_mobile_A1");

      const decisionMsg = JSON.stringify({
        v: PROTOCOL_VERSION,
        id: "msg_dec_001",
        type: "approval.decision",
        ts: Date.now(),
        from: "dev_mobile_A1",
        to: "inst_A",
        payload: {
          request_id: "req_001",
          session_id: "sess_001",
          action_digest: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
          decision: "allow",
          message: "Approved from phone",
          acknowledged_truncation: false,
          decision_ts: Date.now(),
        },
        sig: "dGVzdC1tb2JpbGUtc2lnbmF0dXJl",
      });

      await sessionDO.webSocketMessage(mobileWs as unknown as WebSocket, decisionMsg);

      // Verify Desktop received the signed decision
      expect(desktopWs.sentMessages.length).toBeGreaterThan(0);
      const received = JSON.parse(desktopWs.sentMessages[desktopWs.sentMessages.length - 1]);
      expect(received.type).toBe("approval.decision");
      expect(received.payload.decision).toBe("allow");
      expect(received.sig).toBe("dGVzdC1tb2JpbGUtc2lnbmF0dXJl");
    });

    it("broadcasts session.update to multiple concurrent mobile clients", async () => {
      const desktopWs = await connectClient("token_desktop_instA");
      const mobileA1 = await connectClient("token_mobile_A1");
      const mobileA2 = await connectClient("token_mobile_A2");

      const sessionUpdate = JSON.stringify({
        v: PROTOCOL_VERSION,
        id: "msg_sess_001",
        type: "session.update",
        ts: Date.now(),
        from: "inst_A",
        to: "mobile",
        payload: {
          session_id: "sess_100",
          agent_type: "claude-code",
          cwd: "/home/user/repo",
          status: "busy",
          last_activity_ts: Date.now(),
          active_tool: "Bash",
        },
      });

      await sessionDO.webSocketMessage(desktopWs as unknown as WebSocket, sessionUpdate);

      // Verify BOTH mobile devices received the update
      expect(mobileA1.sentMessages.length).toBeGreaterThan(0);
      expect(mobileA2.sentMessages.length).toBeGreaterThan(0);
      const r1 = JSON.parse(mobileA1.sentMessages[mobileA1.sentMessages.length - 1]);
      const r2 = JSON.parse(mobileA2.sentMessages[mobileA2.sentMessages.length - 1]);
      expect(r1.type).toBe("session.update");
      expect(r2.type).toBe("session.update");
      expect(r1.payload.session_id).toBe("sess_100");
      expect(r2.payload.session_id).toBe("sess_100");
    });

    it("returns DESTINATION_UNREACHABLE when approval requested with no mobiles online", async () => {
      const desktopWs = await connectClient("token_desktop_instA");
      // No mobiles connected!

      const approvalReq = JSON.stringify({
        v: PROTOCOL_VERSION,
        id: "msg_req_no_mobile",
        type: "approval.request",
        ts: Date.now(),
        from: "inst_A",
        to: "mobile",
        payload: {
          request_id: "req_002",
          session_id: "sess_001",
          cwd: "/tmp",
          tool_name: "Bash",
          summary: "npm test",
          tool_input_preview: { command: "npm test" },
          is_truncated: false,
          action_digest: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
          expires_at: Date.now() + 60000,
        },
      });

      await sessionDO.webSocketMessage(desktopWs as unknown as WebSocket, approvalReq);

      expect(desktopWs.sentMessages.length).toBeGreaterThan(0);
      const lastMsg = JSON.parse(desktopWs.sentMessages[desktopWs.sentMessages.length - 1]);
      expect(lastMsg.type).toBe("error.response");
      expect(lastMsg.payload.code).toBe(ProtocolErrorCode.DESTINATION_UNREACHABLE);
      expect(lastMsg.payload.retryable).toBe(true);
    });

    it("handles socket closure cleanly and broadcasts offline presence on desktop disconnect", async () => {
      const desktopWs = await connectClient("token_desktop_instA");
      const mobileWs = await connectClient("token_mobile_A1");

      // Desktop disconnects
      await sessionDO.webSocketClose(desktopWs as unknown as WebSocket, 1000, "Normal closure", true);

      // Verify mobile received offline presence notification
      expect(mobileWs.sentMessages.length).toBeGreaterThan(0);
      const lastMsg = JSON.parse(mobileWs.sentMessages[mobileWs.sentMessages.length - 1]);
      expect(lastMsg.type).toBe("desktop.presence");
      expect(lastMsg.payload.status).toBe("offline");
    });
  });

  // =========================================================================
  // 5. Hibernation State Restoration
  // =========================================================================
  describe("5. Hibernation & Connection State Restoration", () => {
    it("preserves authenticated transport identity across simulated DO reconstruction", async () => {
      const desktopWs = await connectClient("token_desktop_instA");

      // Verify attachment serialization
      const attachment = desktopWs.deserializeAttachment();
      expect(attachment).toEqual({
        clientId: "inst_A",
        role: "desktop",
        installationId: "inst_A",
        deviceName: "Host-Workstation-A",
        authenticatedAt: expect.any(Number),
      });

      // Simulate DO memory eviction by instantiating a new DesktopSessionDO instance
      // sharing the SAME mockState (mimicking Cloudflare DO memory eviction and reconstruction)
      const reconstructedDO = new DesktopSessionDO(
        mockState as unknown as DurableObjectState,
        mockEnv
      );

      // Send message to the reconstructed DO instance using the hibernated WebSocket
      const pingPresence = JSON.stringify({
        v: PROTOCOL_VERSION,
        id: "msg_ping_001",
        type: "desktop.presence",
        ts: Date.now(),
        from: "inst_A",
        to: "mobile",
        payload: {
          status: "online",
          hostname: "workstation-fedora",
          keep_awake_enabled: true,
          active_agent_sessions: 1,
        },
      });

      // Does not throw, does not lose authentication, routes cleanly
      await expect(
        reconstructedDO.webSocketMessage(desktopWs as unknown as WebSocket, pingPresence)
      ).resolves.not.toThrow();
    });

    it("rejects dev tokens inside DO when ENVIRONMENT is production", async () => {
      const prodDO = new DesktopSessionDO(
        mockState as unknown as DurableObjectState,
        {
          ...mockEnv,
          ENVIRONMENT: "production",
          DEV_AUTH_ENABLED: "true",
        }
      );

      const req = new Request("https://relay.kadivox.com/ws", {
        headers: {
          Upgrade: "websocket",
          "X-Auth-Token": "token_desktop_instA",
        },
      });
      const res = await prodDO.fetch(req);
      expect(res.status).toBe(401);
    });

    it("resynchronizes presence, active sessions, and non-expired pending approvals to late-joining mobile", async () => {
      const desktopWs = await connectClient("token_desktop_instA");
      const now = Date.now();

      // 1. Desktop emits online presence, active session, one valid pending approval, and one already-expiring approval
      await sessionDO.webSocketMessage(
        desktopWs as unknown as WebSocket,
        JSON.stringify({
          v: PROTOCOL_VERSION,
          id: "msg_pres_late_1",
          type: "desktop.presence",
          ts: now,
          from: "inst_A",
          to: "mobile",
          payload: {
            status: "online",
            hostname: "linux-workstation",
            keep_awake_enabled: false,
            active_agent_sessions: 1,
          },
        })
      );

      await sessionDO.webSocketMessage(
        desktopWs as unknown as WebSocket,
        JSON.stringify({
          v: PROTOCOL_VERSION,
          id: "msg_sess_late_1",
          type: "session.update",
          ts: now,
          from: "inst_A",
          to: "mobile",
          payload: {
            session_id: "sess_late_001",
            agent_type: "claude-code",
            cwd: "/home/dev/kavodix",
            status: "waiting_approval",
            last_activity_ts: now,
            active_tool: "Bash",
          },
        })
      );

      await sessionDO.webSocketMessage(
        desktopWs as unknown as WebSocket,
        JSON.stringify({
          v: PROTOCOL_VERSION,
          id: "msg_req_active_1",
          type: "approval.request",
          ts: now,
          from: "inst_A",
          to: "mobile",
          payload: {
            request_id: "req_active_late",
            session_id: "sess_late_001",
            cwd: "/home/dev/kavodix",
            tool_name: "Bash",
            summary: "cargo test",
            tool_input_preview: { command: "cargo test" },
            is_truncated: false,
            action_digest: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            expires_at: now + 60000,
          },
        })
      );

      await sessionDO.webSocketMessage(
        desktopWs as unknown as WebSocket,
        JSON.stringify({
          v: PROTOCOL_VERSION,
          id: "msg_req_expired_1",
          type: "approval.request",
          ts: now - 10000,
          from: "inst_A",
          to: "mobile",
          payload: {
            request_id: "req_expired_late",
            session_id: "sess_late_001",
            cwd: "/home/dev/kavodix",
            tool_name: "Bash",
            summary: "expired command",
            tool_input_preview: { command: "echo old" },
            is_truncated: false,
            action_digest: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            expires_at: now - 1, // Already expired — must NOT be replayed
          },
        })
      );

      // 2. Reconstruct DO to simulate Hibernation memory eviction before mobile connects
      const wakingDO = new DesktopSessionDO(
        mockState as unknown as DurableObjectState,
        mockEnv
      );

      // 3. Mobile connects late and sends handshake.hello
      const reqMobile = new Request("https://relay.kadivox.com/ws", {
        headers: {
          Upgrade: "websocket",
          "X-Auth-Token": "token_mobile_A1",
        },
      });
      const resMobile = await wakingDO.fetch(reqMobile);
      expect(resMobile.status).toBe(101);
      const mobileWs = mockState.acceptedSockets[mockState.acceptedSockets.length - 1];

      await wakingDO.webSocketMessage(
        mobileWs as unknown as WebSocket,
        JSON.stringify({
          v: PROTOCOL_VERSION,
          id: "msg_m_hello",
          type: "handshake.hello",
          ts: Date.now(),
          from: "dev_mobile_A1",
          to: "cloud",
          payload: {
            supported_versions: ["1"],
            client_type: "mobile",
            client_version: "0.1.0",
            platform: "android",
          },
        })
      );

      const parsedMsgs = mobileWs.sentMessages.map((raw) => parseFrame(raw));
      expect(parsedMsgs.map((m) => m.type)).toEqual([
        "handshake.welcome",
        "desktop.presence",
        "session.update",
        "approval.request",
      ]);

      const syncedApproval = parsedMsgs.find((m) => m.type === "approval.request");
      expect(syncedApproval?.type === "approval.request" && syncedApproval.payload.request_id).toBe(
        "req_active_late"
      );
    });
  });
});
