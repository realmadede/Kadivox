import { describe, it, expect, beforeEach } from "vitest";
import worker from "../src/index.js";
import { Env } from "../src/types.js";
import { setupStandardTestTokens } from "./test_helpers.js";
import { PROTOCOL_VERSION } from "@kadivox/protocol";

describe("Cloudflare Worker Entrypoint & HTTP Endpoints", () => {
  let mockEnv: Env;
  let mockDOFetchCalled = false;

  beforeEach(() => {
    setupStandardTestTokens();
    mockDOFetchCalled = false;
    mockEnv = {
      DESKTOP_SESSION_DO: {
        idFromName: (name: string) => {
          return { toString: () => name } as DurableObjectId;
        },
        get: (_id: DurableObjectId) => {
          return {
            fetch: async (_req: Request) => {
              mockDOFetchCalled = true;
              const res = new Response(null, { status: 200 });
              Object.defineProperty(res, "status", { value: 101 });
              return res;
            },
          } as unknown as DurableObjectStub;
        },
      } as unknown as DurableObjectNamespace,
      ENVIRONMENT: "test",
      DEV_AUTH_ENABLED: "true",
    };
  });

  it("GET /health returns 200 OK and protocol version", async () => {
    const req = new Request("https://relay.kadivox.com/health");
    const res = await worker.fetch(req, mockEnv, {} as ExecutionContext);

    expect(res.status).toBe(200);
    const body = (await res.json()) as Record<string, unknown>;
    expect(body.status).toBe("ok");
    expect(body.service).toBe("kadivox-cloud-relay");
    expect(body.protocol_version).toBe(PROTOCOL_VERSION);
  });

  it("GET /ws routes authenticated WebSocket request to correct Durable Object", async () => {
    const req = new Request("https://relay.kadivox.com/ws", {
      headers: {
        Upgrade: "websocket",
        "X-Auth-Token": "token_desktop_instA",
      },
    });

    const res = await worker.fetch(req, mockEnv, {} as ExecutionContext);
    expect(res.status).toBe(101);
    expect(mockDOFetchCalled).toBe(true);
  });

  it("GET /ws rejects unauthenticated request before invoking Durable Object", async () => {
    const req = new Request("https://relay.kadivox.com/ws", {
      headers: {
        Upgrade: "websocket",
        "X-Auth-Token": "invalid_token_123",
      },
    });

    const res = await worker.fetch(req, mockEnv, {} as ExecutionContext);
    expect(res.status).toBe(401);
    expect(mockDOFetchCalled).toBe(false); // DO was never invoked
  });

  it("GET /v1/pairing/ticket returns prototype rendezvous boundary response for desktop", async () => {
    const req = new Request("https://relay.kadivox.com/v1/pairing/ticket", {
      headers: {
        "X-Auth-Token": "token_desktop_instA",
      },
    });

    const res = await worker.fetch(req, mockEnv, {} as ExecutionContext);
    expect(res.status).toBe(200);
    const body = (await res.json()) as Record<string, unknown>;
    expect(body.status).toBe("prototype_boundary");
    expect(body.installation_id).toBe("inst_A");
    expect(body.ticket_id).toBeDefined();
    expect(body.expires_in_seconds).toBe(300);
  });

  it("GET /v1/pairing/ticket rejects mobile client requesting pairing ticket (403)", async () => {
    const req = new Request("https://relay.kadivox.com/v1/pairing/ticket", {
      headers: {
        "X-Auth-Token": "token_mobile_A1",
      },
    });

    const res = await worker.fetch(req, mockEnv, {} as ExecutionContext);
    expect(res.status).toBe(403);
  });

  it("returns 404 for unknown routes", async () => {
    const req = new Request("https://relay.kadivox.com/unknown/path");
    const res = await worker.fetch(req, mockEnv, {} as ExecutionContext);
    expect(res.status).toBe(404);
  });

  it("rejects synthetic development tokens when ENVIRONMENT is production", async () => {
    const prodEnv: Env = {
      ...mockEnv,
      ENVIRONMENT: "production",
      DEV_AUTH_ENABLED: "true",
    };

    const req = new Request("https://relay.kadivox.com/ws", {
      headers: {
        Upgrade: "websocket",
        "X-Auth-Token": "token_desktop_instA",
      },
    });

    const res = await worker.fetch(req, prodEnv, {} as ExecutionContext);
    expect(res.status).toBe(401);
    expect(mockDOFetchCalled).toBe(false);
  });

  it("rejects synthetic development tokens when DEV_AUTH_ENABLED is not true", async () => {
    const disabledDevEnv: Env = {
      ...mockEnv,
      ENVIRONMENT: "development",
      DEV_AUTH_ENABLED: "false",
    };

    const req = new Request("https://relay.kadivox.com/ws", {
      headers: {
        Upgrade: "websocket",
        "X-Auth-Token": "token_mobile_A1",
      },
    });

    const res = await worker.fetch(req, disabledDevEnv, {} as ExecutionContext);
    expect(res.status).toBe(401);
    expect(mockDOFetchCalled).toBe(false);
  });
});
