/**
 * Type definitions for Kadivox Cloud Services
 */

export interface Env {
  DESKTOP_SESSION_DO: DurableObjectNamespace;
  DB?: D1Database;
  ENVIRONMENT?: "development" | "test" | "production";
  DEV_AUTH_ENABLED?: string; // "true" or "false"
}

export type ClientRole = "desktop" | "mobile";

/**
 * Metadata serialized into WebSocket attachments during hibernation.
 * Preserves authenticated transport identity across Durable Object memory evictions.
 */
export interface WebSocketAttachment {
  clientId: string; // e.g. "inst_01..." or "dev_01..."
  role: ClientRole;
  installationId: string;
  deviceName?: string;
  authenticatedAt: number;
}
