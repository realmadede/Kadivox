import { Env } from "./types.js";
import { DesktopSessionDO } from "./durable_objects/DesktopSessionDO.js";
import { authenticateTestToken } from "./auth/dev_auth.js";
import { ProtocolError, ProtocolErrorCode, PROTOCOL_VERSION } from "@kadivox/protocol";

// Export Durable Object class for Cloudflare Workers runtime binding
export { DesktopSessionDO };

export default {
  async fetch(request: Request, env: Env, _ctx: ExecutionContext): Promise<Response> {
    const url = new URL(request.url);

    // 1. Health & Diagnostic Check
    if (url.pathname === "/health" || url.pathname === "/api/health") {
      return new Response(
        JSON.stringify({
          status: "ok",
          service: "kadivox-cloud-relay",
          protocol_version: PROTOCOL_VERSION,
          timestamp: Date.now(),
        }),
        { status: 200, headers: { "Content-Type": "application/json" } }
      );
    }

    // 2. Real-time WebSocket Relay Route (/ws)
    if (url.pathname === "/ws") {
      const upgradeHeader = request.headers.get("Upgrade");
      if (!upgradeHeader || upgradeHeader.toLowerCase() !== "websocket") {
        return new Response(
          JSON.stringify({
            error: ProtocolErrorCode.INVALID_MESSAGE,
            message: "Expected WebSocket upgrade on /ws",
          }),
          { status: 426, headers: { "Content-Type": "application/json" } }
        );
      }

      // Pre-authenticate at the Worker edge to determine the correct Durable Object routing key
      const token =
        request.headers.get("X-Auth-Token") ??
        request.headers.get("Authorization")?.replace(/^Bearer\s+/i, "") ??
        url.searchParams.get("token");

      let auth;
      try {
        auth = await authenticateTestToken(token, env.DB, env);
      } catch (err) {
        const code = err instanceof ProtocolError ? err.code : ProtocolErrorCode.AUTH_INVALID_CREDENTIALS;
        const message = err instanceof Error ? err.message : String(err);
        return new Response(JSON.stringify({ error: code, message }), {
          status: 401,
          headers: { "Content-Type": "application/json" },
        });
      }

      // Derive the unique Durable Object ID from the authenticated installation_id
      // Guarantees all connections for an installation route to the same DO instance
      const doId = env.DESKTOP_SESSION_DO.idFromName(auth.installationId);
      const sessionStub = env.DESKTOP_SESSION_DO.get(doId);

      // Forward upgrade request to the Durable Object
      return await sessionStub.fetch(request);
    }

    // 3. Ephemeral Pairing Ticket Rendezvous Boundary (/v1/pairing/ticket)
    // Section 7 Architectural Boundary: Defines the interface without fabricating production credentials.
    if (url.pathname === "/v1/pairing/ticket") {
      if (request.method !== "GET" && request.method !== "POST") {
        return new Response("Method Not Allowed", { status: 405 });
      }

      // Pre-validate that only an authenticated desktop installation can request rendezvous tickets
      const token =
        request.headers.get("X-Auth-Token") ??
        request.headers.get("Authorization")?.replace(/^Bearer\s+/i, "") ??
        url.searchParams.get("token");
      try {
        const auth = await authenticateTestToken(token, env.DB, env);
        if (auth.role !== "desktop") {
          return new Response(
            JSON.stringify({
              error: ProtocolErrorCode.AUTH_UNAUTHORIZED_SENDER,
              message: "Only desktop clients may initiate pairing tickets.",
            }),
            { status: 403, headers: { "Content-Type": "application/json" } }
          );
        }

        // Return the documented ticket interface specification.
        // Full X25519 cryptographic handshake execution is deferred to Phase 04/05.
        return new Response(
          JSON.stringify({
            status: "prototype_boundary",
            installation_id: auth.installationId,
            ticket_id: `ticket_${crypto.randomUUID()}`,
            expires_in_seconds: 300,
            notice: "Phase 03 Architectural Boundary: Prototype rendezvous interface validated. Production pairing cryptography deferred to Phase 04/05.",
          }),
          { status: 200, headers: { "Content-Type": "application/json" } }
        );
      } catch (err) {
        const code = err instanceof ProtocolError ? err.code : ProtocolErrorCode.AUTH_INVALID_CREDENTIALS;
        const message = err instanceof Error ? err.message : String(err);
        return new Response(JSON.stringify({ error: code, message }), {
          status: 401,
          headers: { "Content-Type": "application/json" },
        });
      }
    }

    // Default 404
    return new Response(
      JSON.stringify({
        error: "NOT_FOUND",
        message: `Endpoint ${url.pathname} not found on Kadivox Cloud Relay.`,
      }),
      { status: 404, headers: { "Content-Type": "application/json" } }
    );
  },
};
