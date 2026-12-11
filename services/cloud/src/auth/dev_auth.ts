import { ProtocolError, ProtocolErrorCode } from "@kadivox/protocol";
import { Env, WebSocketAttachment, ClientRole } from "../types.js";

/**
 * In-memory test token registry for unit/integration testing harnesses
 * where a live D1 database binding may not be initialized.
 */
interface TestTokenRecord {
  token: string;
  clientId: string;
  installationId: string;
  role: ClientRole;
  deviceName?: string;
  expiresAt: number;
  revoked: boolean;
}

const STANDARD_FUTURE_EXPIRY = 253402300799000; // Far future (year 9999)

const memoryTestTokens = new Map<string, TestTokenRecord>();

function initDefaultTestTokens(): void {
  const defaults: TestTokenRecord[] = [
    {
      token: "token_desktop_instA",
      clientId: "inst_A",
      installationId: "inst_A",
      role: "desktop",
      deviceName: "Host-Workstation-A",
      expiresAt: STANDARD_FUTURE_EXPIRY,
      revoked: false,
    },
    {
      token: "token_mobile_A1",
      clientId: "dev_mobile_A1",
      installationId: "inst_A",
      role: "mobile",
      deviceName: "Pixel 8 Pro (A1)",
      expiresAt: STANDARD_FUTURE_EXPIRY,
      revoked: false,
    },
    {
      token: "token_mobile_A2",
      clientId: "dev_mobile_A2",
      installationId: "inst_A",
      role: "mobile",
      deviceName: "iPhone 15 (A2)",
      expiresAt: STANDARD_FUTURE_EXPIRY,
      revoked: false,
    },
    {
      token: "token_desktop_instB",
      clientId: "inst_B",
      installationId: "inst_B",
      role: "desktop",
      deviceName: "Host-Workstation-B",
      expiresAt: STANDARD_FUTURE_EXPIRY,
      revoked: false,
    },
    {
      token: "token_mobile_B1",
      clientId: "dev_mobile_B1",
      installationId: "inst_B",
      role: "mobile",
      deviceName: "Galaxy S24 (B1)",
      expiresAt: STANDARD_FUTURE_EXPIRY,
      revoked: false,
    },
    {
      token: "token_expired",
      clientId: "dev_expired",
      installationId: "inst_A",
      role: "mobile",
      expiresAt: 1000, // Year 1970 (expired)
      revoked: false,
    },
    {
      token: "token_revoked",
      clientId: "dev_revoked",
      installationId: "inst_A",
      role: "mobile",
      expiresAt: STANDARD_FUTURE_EXPIRY,
      revoked: true,
    },
  ];

  for (const def of defaults) {
    memoryTestTokens.set(def.token, def);
  }
}

// Initialize on module load
initDefaultTestTokens();

/**
 * Registers an isolated test token in memory (used by automated test suites).
 */
export function registerMemoryTestToken(record: TestTokenRecord): void {
  memoryTestTokens.set(record.token, { ...record });
}

/**
 * Resets memory test tokens back to the standard defaults.
 */
export function clearMemoryTestTokens(): void {
  memoryTestTokens.clear();
  initDefaultTestTokens();
}

/**
 * Verifies whether the current Worker environment explicitly permits
 * synthetic development authentication credentials.
 *
 * Fail-closed invariant:
 * - Rejected if ENVIRONMENT is "production"
 * - Rejected unless DEV_AUTH_ENABLED is explicitly "true"
 */
export function isDevAuthPermitted(
  env?: Pick<Env, "ENVIRONMENT" | "DEV_AUTH_ENABLED">
): boolean {
  if (!env) return false;
  if (env.ENVIRONMENT === "production") return false;
  return env.DEV_AUTH_ENABLED === "true";
}

/**
 * Authenticates an incoming test token for local development and integration testing.
 * 
 * Strict invariants enforced:
 * 0. Fails closed unless DEV_AUTH_ENABLED === "true" and ENVIRONMENT !== "production".
 * 1. Checks memory registry first, then D1 database if present.
 * 2. Validates token expiration (expires_at > now).
 * 3. Validates revocation status (revoked === 0).
 * 4. Ensures desktop vs mobile roles are strictly distinguished.
 * 5. Returns validated transport identity (not from untrusted JSON).
 * 6. Never logs or leaks raw token strings.
 */
export async function authenticateTestToken(
  token: string | null | undefined,
  db?: D1Database,
  env?: Pick<Env, "ENVIRONMENT" | "DEV_AUTH_ENABLED">
): Promise<WebSocketAttachment> {
  if (!token || typeof token !== "string" || token.trim() === "") {
    throw new ProtocolError(
      ProtocolErrorCode.AUTH_MISSING_CREDENTIALS,
      "Authentication token is required to establish relay connection."
    );
  }

  if (!isDevAuthPermitted(env)) {
    throw new ProtocolError(
      ProtocolErrorCode.AUTH_INVALID_CREDENTIALS,
      "Development authentication is disabled in this environment."
    );
  }

  const now = Date.now();

  // 1. Check in-memory test registry (fast path for test suites)
  const memRecord = memoryTestTokens.get(token);
  if (memRecord) {
    if (memRecord.revoked) {
      throw new ProtocolError(
        ProtocolErrorCode.AUTH_DEVICE_REVOKED,
        "Authentication credentials have been revoked."
      );
    }
    if (memRecord.expiresAt <= now) {
      throw new ProtocolError(
        ProtocolErrorCode.AUTH_EXPIRED_CREDENTIALS,
        "Authentication credentials have expired."
      );
    }
    return {
      clientId: memRecord.clientId,
      role: memRecord.role,
      installationId: memRecord.installationId,
      deviceName: memRecord.deviceName,
      authenticatedAt: now,
    };
  }

  // 2. Check D1 Database if bound
  if (db) {
    try {
      const stmt = db.prepare(
        `SELECT token, client_id, installation_id, role, device_name, expires_at, revoked
         FROM test_auth_tokens
         WHERE token = ?`
      );
      const row = await stmt.bind(token).first<{
        token: string;
        client_id: string;
        installation_id: string;
        role: ClientRole;
        device_name: string | null;
        expires_at: number;
        revoked: number;
      }>();

      if (!row) {
        throw new ProtocolError(
          ProtocolErrorCode.AUTH_INVALID_CREDENTIALS,
          "Invalid authentication token."
        );
      }

      if (row.revoked === 1) {
        throw new ProtocolError(
          ProtocolErrorCode.AUTH_DEVICE_REVOKED,
          "Authentication credentials have been revoked."
        );
      }

      if (row.expires_at <= now) {
        throw new ProtocolError(
          ProtocolErrorCode.AUTH_EXPIRED_CREDENTIALS,
          "Authentication credentials have expired."
        );
      }

      return {
        clientId: row.client_id,
        role: row.role,
        installationId: row.installation_id,
        deviceName: row.device_name ?? undefined,
        authenticatedAt: now,
      };
    } catch (err) {
      if (err instanceof ProtocolError) throw err;
      throw new ProtocolError(
        ProtocolErrorCode.INTERNAL_ERROR,
        `Database authentication failure: ${(err as Error).message}`
      );
    }
  }

  // No matching token found
  throw new ProtocolError(
    ProtocolErrorCode.AUTH_INVALID_CREDENTIALS,
    "Invalid authentication credentials."
  );
}
