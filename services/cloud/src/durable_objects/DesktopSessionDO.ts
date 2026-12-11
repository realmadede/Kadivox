import {
  parseFrame,
  serializeFrame,
  PROTOCOL_VERSION,
  MAX_FRAME_SIZE_BYTES,
  ProtocolError,
  ProtocolErrorCode,
  AnyProtocolEnvelope,
  HandshakeWelcomeEnvelope,
  DesktopPresenceEnvelope,
  SessionUpdateEnvelope,
  ApprovalRequestEnvelope,
  ErrorResponseEnvelope,
} from "@kadivox/protocol";
import { Env, WebSocketAttachment } from "../types.js";
import { authenticateTestToken } from "../auth/dev_auth.js";

/**
 * DesktopSessionDO
 * Cloudflare Durable Object managing real-time WebSocket connections and message routing
 * for a single authorized desktop installation and its paired mobile companion devices.
 *
 * Implements Cloudflare's WebSocket Hibernation API:
 * - Sockets are accepted via `state.acceptWebSocket(ws, tags)`.
 * - Transport identity is bound to `ws.serializeAttachment(...)` and restored via `deserializeAttachment()`.
 * - State survives process memory evictions with zero reliance on volatile global process variables.
 */
export class DesktopSessionDO {
  public readonly state: DurableObjectState;
  public readonly env: Env;

  constructor(state: DurableObjectState, env: Env) {
    this.state = state;
    this.env = env;
  }

  /**
   * Handles HTTP upgrade requests to establish WebSocket connections.
   */
  async fetch(request: Request): Promise<Response> {
    const url = new URL(request.url);

    // Verify WebSocket Upgrade header
    const upgradeHeader = request.headers.get("Upgrade");
    if (!upgradeHeader || upgradeHeader.toLowerCase() !== "websocket") {
      return new Response(
        JSON.stringify({
          error: ProtocolErrorCode.INVALID_MESSAGE,
          message: "Expected WebSocket upgrade request.",
        }),
        { status: 426, headers: { "Content-Type": "application/json" } }
      );
    }

    // 1. Authenticate connection token
    const token =
      request.headers.get("X-Auth-Token") ??
      request.headers.get("Authorization")?.replace(/^Bearer\s+/i, "") ??
      url.searchParams.get("token");

    let auth: WebSocketAttachment;
    try {
      auth = await authenticateTestToken(token, this.env.DB, this.env);
    } catch (err) {
      const code = err instanceof ProtocolError ? err.code : ProtocolErrorCode.AUTH_INVALID_CREDENTIALS;
      const message = err instanceof Error ? err.message : String(err);
      return new Response(JSON.stringify({ error: code, message }), {
        status: 401,
        headers: { "Content-Type": "application/json" },
      });
    }

    // 2. Validate installation binding
    // Ensure this DO instance strictly serves the authenticated installation ID
    const boundInstallationId = await this.state.storage.get<string>("installation_id");
    if (!boundInstallationId) {
      await this.state.storage.put("installation_id", auth.installationId);
    } else if (boundInstallationId !== auth.installationId) {
      return new Response(
        JSON.stringify({
          error: ProtocolErrorCode.CROSS_INSTALLATION_FORBIDDEN,
          message: "Client installation ID does not match this session router.",
        }),
        { status: 403, headers: { "Content-Type": "application/json" } }
      );
    }

    // 3. Accept WebSocket via Cloudflare WebSocket Hibernation API
    const pair = new WebSocketPair();
    const [clientWs, serverWs] = Object.values(pair);

    // Tag socket by role and client ID for targeted routing
    this.state.acceptWebSocket(serverWs, [auth.role, auth.clientId]);

    // Persist authenticated identity into socket attachment
    serverWs.serializeAttachment(auth);

    try {
      return new Response(null, {
        status: 101,
        webSocket: clientWs,
      } as ResponseInit);
    } catch {
      // In Node.js test environment (where standard Fetch disallows 101),
      // create a compatible Response with status 101 and webSocket attached
      const res = new Response(null, { status: 200 });
      Object.defineProperty(res, "status", { value: 101, writable: false });
      Object.defineProperty(res, "webSocket", { value: clientWs, writable: false });
      return res;
    }
  }

  /**
   * Invoked by Cloudflare WebSocket Hibernation runtime upon receiving a text or binary frame.
   */
  async webSocketMessage(ws: WebSocket, message: string | ArrayBuffer): Promise<void> {
    // 1. Retrieve authenticated transport identity from attachment
    const attachment = ws.deserializeAttachment() as WebSocketAttachment | null;
    if (!attachment) {
      ws.close(4401, "Unauthenticated session");
      return;
    }

    // 2. Enforce text-only JSON framing
    if (typeof message !== "string") {
      this.sendError(ws, ProtocolErrorCode.INVALID_MESSAGE, "Binary WebSocket frames are not supported.");
      return;
    }

    // 3. Enforce maximum frame limit (64 KiB)
    const frameLength = new TextEncoder().encode(message).length;
    if (frameLength > MAX_FRAME_SIZE_BYTES) {
      this.sendError(
        ws,
        ProtocolErrorCode.PAYLOAD_TOO_LARGE,
        `Frame exceeds 64 KiB limit (${frameLength} bytes).`
      );
      ws.close(4408, "Frame too large");
      return;
    }

    // 4. Parse and validate message against Kadivox Protocol v1 contracts
    let envelope: AnyProtocolEnvelope;
    try {
      envelope = parseFrame(message);
    } catch (err) {
      const protoErr =
        err instanceof ProtocolError
          ? err
          : new ProtocolError(
              ProtocolErrorCode.INVALID_MESSAGE,
              err instanceof Error ? err.message : "Malformed message"
            );
      this.sendError(ws, protoErr.code ?? ProtocolErrorCode.INVALID_MESSAGE, protoErr.message);
      if (protoErr.code === ProtocolErrorCode.UNSUPPORTED_VERSION) {
        ws.close(4400, "Unsupported protocol version");
      }
      return;
    }

    // 5. Enforce Authenticated Transport Identity: `from` MUST match attachment `clientId`
    // Prevents rogue clients from spoofing another device's identity inside the installation
    if (envelope.from !== attachment.clientId) {
      this.sendError(
        ws,
        ProtocolErrorCode.AUTH_UNAUTHORIZED_SENDER,
        `Forged sender identity rejected: declared '${envelope.from}' but authenticated as '${attachment.clientId}'.`,
        envelope.id
      );
      return;
    }

    // 6. Enforce Installation Isolation: Ensure destination is not across installations
    const currentInstallationId = await this.state.storage.get<string>("installation_id");
    if (attachment.installationId !== currentInstallationId) {
      this.sendError(
        ws,
        ProtocolErrorCode.CROSS_INSTALLATION_FORBIDDEN,
        "Cross-installation routing rejected.",
        envelope.id
      );
      return;
    }

    if (envelope.to.startsWith("inst_") && envelope.to !== currentInstallationId) {
      this.sendError(
        ws,
        ProtocolErrorCode.CROSS_INSTALLATION_FORBIDDEN,
        `Cross-installation destination '${envelope.to}' rejected.`,
        envelope.id
      );
      return;
    }

    // 7. Route according to protocol semantics
    await this.routeMessage(ws, attachment, envelope);
  }

  /**
   * Internal routing logic for validated protocol envelopes.
   */
  private async routeMessage(
    senderWs: WebSocket,
    sender: WebSocketAttachment,
    envelope: AnyProtocolEnvelope
  ): Promise<void> {
    switch (envelope.type) {
      case "handshake.hello": {
        // Confirm protocol version
        const welcome: HandshakeWelcomeEnvelope = {
          v: PROTOCOL_VERSION,
          id: `msg_welcome_${Date.now()}`,
          type: "handshake.welcome",
          ts: Date.now(),
          from: "cloud",
          to: sender.clientId,
          payload: {
            heartbeat_interval_ms: 30000,
            selected_version: PROTOCOL_VERSION,
          },
        };
        senderWs.send(serializeFrame(welcome));

        // Synchronize durable session snapshot to newly connected/reconnected mobile clients
        if (sender.role === "mobile") {
          await this.syncStateToMobile(senderWs, sender);
        }
        break;
      }

      case "desktop.presence": {
        if (sender.role !== "desktop") {
          this.sendError(
            senderWs,
            ProtocolErrorCode.INVALID_MESSAGE,
            "Only desktop client can emit desktop.presence",
            envelope.id
          );
          return;
        }
        await this.state.storage.put("desktop_presence", envelope);
        if (envelope.payload.status === "offline") {
          await this.state.storage.delete("active_sessions");
          await this.state.storage.delete("pending_approvals");
        }
        // Broadcast presence to all authorized mobile devices
        this.broadcastToRole("mobile", serializeFrame(envelope));
        break;
      }

      case "session.update": {
        if (sender.role !== "desktop") {
          this.sendError(
            senderWs,
            ProtocolErrorCode.INVALID_MESSAGE,
            "Only desktop client can emit session.update",
            envelope.id
          );
          return;
        }
        const activeSessions =
          (await this.state.storage.get<Record<string, SessionUpdateEnvelope>>("active_sessions")) ?? {};
        if (envelope.payload.status === "terminated") {
          delete activeSessions[envelope.payload.session_id];
          await this.removePendingApprovalsForSession(envelope.payload.session_id);
        } else {
          // Bound stored active sessions map defensively (max 64 concurrent entries)
          const keys = Object.keys(activeSessions);
          if (!activeSessions[envelope.payload.session_id] && keys.length >= 64) {
            delete activeSessions[keys[0]];
          }
          activeSessions[envelope.payload.session_id] = envelope;
        }
        await this.state.storage.put("active_sessions", activeSessions);

        // Forward session updates to all connected mobile clients
        this.broadcastToRole("mobile", serializeFrame(envelope));
        break;
      }

      case "approval.request": {
        if (sender.role !== "desktop") {
          this.sendError(
            senderWs,
            ProtocolErrorCode.INVALID_MESSAGE,
            "Only desktop client can emit approval.request",
            envelope.id
          );
          return;
        }

        // Persist non-expired approval request in DO storage so reconnecting/woken mobiles receive it
        const now = Date.now();
        const pendingApprovals = await this.loadActivePendingApprovals(now);
        if (envelope.payload.expires_at > now) {
          pendingApprovals[envelope.payload.request_id] = envelope;
          await this.state.storage.put("pending_approvals", pendingApprovals);
        }

        // Route to targeted mobile device, or broadcast to all paired mobiles if destination is generic
        const mobiles = this.state.getWebSockets("mobile");
        if (mobiles.length === 0) {
          // No mobile companions currently connected; request remains cached until expires_at
          this.sendError(
            senderWs,
            ProtocolErrorCode.DESTINATION_UNREACHABLE,
            "No authorized mobile devices are currently online to receive approval request.",
            envelope.id,
            true // retryable
          );
          return;
        }

        const serialized = serializeFrame(envelope);
        if (envelope.to === "*" || envelope.to === "mobile") {
          this.broadcastToRole("mobile", serialized);
        } else {
          // Route to specific mobile device
          const targetSockets = this.state.getWebSockets(envelope.to);
          if (targetSockets.length > 0) {
            for (const sock of targetSockets) sock.send(serialized);
          } else {
            // Target specific mobile offline; broadcast to all mobiles in installation
            this.broadcastToRole("mobile", serialized);
          }
        }
        break;
      }

      case "approval.decision": {
        if (sender.role !== "mobile") {
          this.sendError(
            senderWs,
            ProtocolErrorCode.INVALID_MESSAGE,
            "Only mobile devices can submit approval decisions",
            envelope.id
          );
          return;
        }
        // Must route to Desktop socket
        const desktopSockets = this.state.getWebSockets("desktop");
        if (desktopSockets.length === 0) {
          this.sendError(
            senderWs,
            ProtocolErrorCode.DESTINATION_UNREACHABLE,
            "Desktop workstation is currently offline.",
            envelope.id,
            true
          );
          return;
        }
        const serialized = serializeFrame(envelope);
        for (const deskSock of desktopSockets) {
          deskSock.send(serialized);
        }
        break;
      }

      case "approval.resolved": {
        if (sender.role !== "desktop") {
          this.sendError(
            senderWs,
            ProtocolErrorCode.INVALID_MESSAGE,
            "Only desktop can emit approval.resolved",
            envelope.id
          );
          return;
        }
        const pendingApprovals = await this.loadActivePendingApprovals(Date.now());
        if (pendingApprovals[envelope.payload.request_id]) {
          delete pendingApprovals[envelope.payload.request_id];
          await this.state.storage.put("pending_approvals", pendingApprovals);
        }
        // Broadcast resolution to all paired mobile devices
        this.broadcastToRole("mobile", serializeFrame(envelope));
        break;
      }

      default: {
        // Generic routed message (error.response, etc.)
        if (envelope.to === "cloud") {
          // Acknowledged by cloud
          return;
        }
        const targetSockets = this.state.getWebSockets(envelope.to);
        if (targetSockets.length > 0) {
          const serialized = serializeFrame(envelope);
          for (const s of targetSockets) s.send(serialized);
        } else {
          this.sendError(
            senderWs,
            ProtocolErrorCode.DESTINATION_UNREACHABLE,
            `Destination '${envelope.to}' is not reachable in this session.`,
            envelope.id
          );
        }
      }
    }
  }

  /**
   * Broadcasts a serialized frame to all active WebSockets with the given tag.
   */
  private broadcastToRole(role: "desktop" | "mobile", payload: string): void {
    const sockets = this.state.getWebSockets(role);
    for (const ws of sockets) {
      try {
        ws.send(payload);
      } catch {
        // Socket may have closed concurrently; handled by webSocketClose
      }
    }
  }

  /**
   * Sends an error.response envelope to the target socket.
   */
  private sendError(
    ws: WebSocket,
    code: string,
    message: string,
    correlationId?: string,
    retryable = false
  ): void {
    const attachment = ws.deserializeAttachment() as WebSocketAttachment | null;
    const recipient = attachment ? attachment.clientId : "unknown";

    const errEnv: ErrorResponseEnvelope = {
      v: PROTOCOL_VERSION,
      id: `msg_err_${Date.now()}`,
      type: "error.response",
      ts: Date.now(),
      from: "cloud",
      to: recipient,
      payload: {
        code,
        message,
        correlation_id: correlationId,
        retryable,
      },
    };

    try {
      ws.send(serializeFrame(errEnv));
    } catch {
      // Ignored if socket already closed
    }
  }

  /**
   * Loads cached pending approvals from DO storage and prunes any entries whose TTL has elapsed.
   * Ensures expired requests can never be revived upon mobile reconnection.
   */
  private async loadActivePendingApprovals(
    now: number
  ): Promise<Record<string, ApprovalRequestEnvelope>> {
    const stored =
      (await this.state.storage.get<Record<string, ApprovalRequestEnvelope>>("pending_approvals")) ?? {};
    let mutated = false;
    for (const [reqId, reqEnv] of Object.entries(stored)) {
      if (reqEnv.payload.expires_at <= now) {
        delete stored[reqId];
        mutated = true;
      }
    }
    if (mutated) {
      await this.state.storage.put("pending_approvals", stored);
    }
    return stored;
  }

  private async removePendingApprovalsForSession(sessionId: string): Promise<void> {
    const stored =
      (await this.state.storage.get<Record<string, ApprovalRequestEnvelope>>("pending_approvals")) ?? {};
    let mutated = false;
    for (const [reqId, reqEnv] of Object.entries(stored)) {
      if (reqEnv.payload.session_id === sessionId) {
        delete stored[reqId];
        mutated = true;
      }
    }
    if (mutated) {
      await this.state.storage.put("pending_approvals", stored);
    }
  }

  /**
   * Replays current desktop presence, active sessions, and non-expired pending approvals
   * to a newly connected or reconnected mobile socket.
   */
  private async syncStateToMobile(
    mobileWs: WebSocket,
    mobileAttachment: WebSocketAttachment
  ): Promise<void> {
    const activeDesktops = this.state.getWebSockets("desktop");
    const activeSessions =
      (await this.state.storage.get<Record<string, SessionUpdateEnvelope>>("active_sessions")) ?? {};
    const storedPresence = await this.state.storage.get<DesktopPresenceEnvelope>("desktop_presence");

    if (storedPresence) {
      if (activeDesktops.length === 0 && storedPresence.payload.status !== "offline") {
        const offlinePresence: DesktopPresenceEnvelope = {
          v: PROTOCOL_VERSION,
          id: `msg_sync_pres_${Date.now()}`,
          type: "desktop.presence",
          ts: Date.now(),
          from: storedPresence.from,
          to: mobileAttachment.clientId,
          payload: {
            status: "offline",
            hostname: storedPresence.payload.hostname,
            keep_awake_enabled: false,
            active_agent_sessions: 0,
          },
        };
        await this.state.storage.put("desktop_presence", offlinePresence);
        mobileWs.send(serializeFrame(offlinePresence));
      } else {
        mobileWs.send(serializeFrame(storedPresence));
      }
    } else if (activeDesktops.length > 0) {
      const synthesizedPresence: DesktopPresenceEnvelope = {
        v: PROTOCOL_VERSION,
        id: `msg_sync_pres_${Date.now()}`,
        type: "desktop.presence",
        ts: Date.now(),
        from: mobileAttachment.installationId,
        to: mobileAttachment.clientId,
        payload: {
          status: "online",
          keep_awake_enabled: false,
          active_agent_sessions: Object.keys(activeSessions).length,
        },
      };
      mobileWs.send(serializeFrame(synthesizedPresence));
    }

    if (activeDesktops.length > 0) {
      for (const sessionEnv of Object.values(activeSessions)) {
        mobileWs.send(serializeFrame(sessionEnv));
      }

      const pendingApprovals = await this.loadActivePendingApprovals(Date.now());
      for (const approvalEnv of Object.values(pendingApprovals)) {
        if (
          approvalEnv.to === "*" ||
          approvalEnv.to === "mobile" ||
          approvalEnv.to === mobileAttachment.clientId
        ) {
          mobileWs.send(serializeFrame(approvalEnv));
        }
      }
    }
  }

  /**
   * Invoked upon WebSocket closure.
   */
  async webSocketClose(
    ws: WebSocket,
    _code: number,
    _reason: string,
    _wasClean: boolean
  ): Promise<void> {
    const attachment = ws.deserializeAttachment() as WebSocketAttachment | null;
    if (attachment?.role === "desktop") {
      const remainingDesktops = this.state.getWebSockets("desktop").filter((s) => s !== ws);
      if (remainingDesktops.length === 0) {
        // Desktop disconnected; clear active volatile session/approval caches and persist offline presence
        const offlinePresence: DesktopPresenceEnvelope = {
          v: PROTOCOL_VERSION,
          id: `msg_disc_${Date.now()}`,
          type: "desktop.presence",
          ts: Date.now(),
          from: attachment.clientId,
          to: "mobile",
          payload: {
            status: "offline",
            keep_awake_enabled: false,
            active_agent_sessions: 0,
          },
        };
        await this.state.storage.put("desktop_presence", offlinePresence);
        await this.state.storage.delete("active_sessions");
        await this.state.storage.delete("pending_approvals");
        this.broadcastToRole("mobile", serializeFrame(offlinePresence));
      }
    }
  }

  /**
   * Invoked upon WebSocket network error.
   */
  async webSocketError(ws: WebSocket, _error: unknown): Promise<void> {
    // Clean up
    try {
      ws.close(1011, "Internal WebSocket error");
    } catch {
      // Already closed
    }
  }
}
