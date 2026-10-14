import { ClientRole, WebSocketAttachment } from "../src/types.js";
import { registerMemoryTestToken, clearMemoryTestTokens } from "../src/auth/dev_auth.js";

/**
 * Mock WebSocket implementing Cloudflare WebSocket Hibernation API features.
 */
export class MockWebSocket {
  public readyState = 1; // OPEN
  public attachment: WebSocketAttachment | null = null;
  public tags: string[] = [];
  public sentMessages: string[] = [];
  public closed = false;
  public closeCode: number | null = null;
  public closeReason: string | null = null;

  // Peer socket in pair
  public peer: MockWebSocket | null = null;

  serializeAttachment(attachment: unknown): void {
    // Mimics Cloudflare Workers serializeAttachment (JSON-serializable)
    this.attachment = JSON.parse(JSON.stringify(attachment)) as WebSocketAttachment;
  }

  deserializeAttachment(): unknown {
    return this.attachment ? JSON.parse(JSON.stringify(this.attachment)) : null;
  }

  send(data: string | ArrayBuffer): void {
    if (this.closed) throw new Error("WebSocket is closed");
    const str = typeof data === "string" ? data : new TextDecoder().decode(data);
    this.sentMessages.push(str);
    if (this.peer && !this.peer.closed) {
      this.peer.sentMessages.push(str);
    }
  }

  close(code = 1000, reason = ""): void {
    this.readyState = 3; // CLOSED
    this.closed = true;
    this.closeCode = code;
    this.closeReason = reason;
    if (this.peer && !this.peer.closed) {
      this.peer.readyState = 3;
      this.peer.closed = true;
      this.peer.closeCode = code;
      this.peer.closeReason = reason;
    }
  }
}

/**
 * Mock DurableObjectState implementing WebSocket Hibernation API.
 */
export class MockDurableObjectState {
  public storageMap = new Map<string, unknown>();
  public acceptedSockets: MockWebSocket[] = [];

  public storage = {
    get: async <T>(key: string): Promise<T | undefined> => {
      return this.storageMap.get(key) as T | undefined;
    },
    put: async (key: string, value: unknown): Promise<void> => {
      this.storageMap.set(key, value);
    },
    delete: async (key: string): Promise<boolean> => {
      return this.storageMap.delete(key);
    },
  };

  acceptWebSocket(ws: unknown, tags?: string[]): void {
    const mockWs = ws as MockWebSocket;
    mockWs.tags = tags ?? [];
    this.acceptedSockets.push(mockWs);
  }

  getWebSockets(tag?: string): WebSocket[] {
    // Filter active (unclosed) sockets
    const active = this.acceptedSockets.filter((s) => !s.closed);
    if (!tag) return active as unknown as WebSocket[];
    return active.filter((s) => s.tags.includes(tag)) as unknown as WebSocket[];
  }
}

/**
 * Sets up standard test tokens in the dev auth registry.
 */
export function setupStandardTestTokens() {
  clearMemoryTestTokens();

  const now = Date.now();
  const future = now + 3600 * 1000;
  const past = now - 3600 * 1000;

  // Installation A
  registerMemoryTestToken({
    token: "token_desktop_instA",
    clientId: "inst_A",
    installationId: "inst_A",
    role: "desktop",
    deviceName: "Host-Workstation-A",
    expiresAt: future,
    revoked: false,
  });

  registerMemoryTestToken({
    token: "token_mobile_A1",
    clientId: "dev_mobile_A1",
    installationId: "inst_A",
    role: "mobile",
    deviceName: "Pixel 8 Pro (A1)",
    expiresAt: future,
    revoked: false,
  });

  registerMemoryTestToken({
    token: "token_mobile_A2",
    clientId: "dev_mobile_A2",
    installationId: "inst_A",
    role: "mobile",
    deviceName: "iPhone 15 (A2)",
    expiresAt: future,
    revoked: false,
  });

  // Installation B (Isolated installation)
  registerMemoryTestToken({
    token: "token_desktop_instB",
    clientId: "inst_B",
    installationId: "inst_B",
    role: "desktop",
    deviceName: "Host-Workstation-B",
    expiresAt: future,
    revoked: false,
  });

  registerMemoryTestToken({
    token: "token_mobile_B1",
    clientId: "dev_mobile_B1",
    installationId: "inst_B",
    role: "mobile",
    deviceName: "Galaxy S24 (B1)",
    expiresAt: future,
    revoked: false,
  });

  // Invalid / Expired / Revoked test tokens
  registerMemoryTestToken({
    token: "token_expired",
    clientId: "dev_expired",
    installationId: "inst_A",
    role: "mobile",
    expiresAt: past,
    revoked: false,
  });

  registerMemoryTestToken({
    token: "token_revoked",
    clientId: "dev_revoked",
    installationId: "inst_A",
    role: "mobile",
    expiresAt: future,
    revoked: true,
  });
}
