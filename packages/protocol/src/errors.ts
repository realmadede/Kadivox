/**
 * Standardized Protocol Error Taxonomy for Kadivox Protocol v1
 */

export const ProtocolErrorCode = {
  // Authentication & Authorization Errors
  AUTH_INVALID_SIGNATURE: "AUTH_INVALID_SIGNATURE",
  AUTH_DEVICE_REVOKED: "AUTH_DEVICE_REVOKED",
  AUTH_MISSING_CREDENTIALS: "AUTH_MISSING_CREDENTIALS",
  AUTH_INVALID_CREDENTIALS: "AUTH_INVALID_CREDENTIALS",
  AUTH_EXPIRED_CREDENTIALS: "AUTH_EXPIRED_CREDENTIALS",
  AUTH_UNAUTHORIZED_SENDER: "AUTH_UNAUTHORIZED_SENDER",
  CROSS_INSTALLATION_FORBIDDEN: "CROSS_INSTALLATION_FORBIDDEN",

  // Lifecycle & State Errors
  REQUEST_EXPIRED: "REQUEST_EXPIRED",
  REQUEST_ALREADY_RESOLVED: "REQUEST_ALREADY_RESOLVED",
  DIGEST_MISMATCH: "DIGEST_MISMATCH",
  ACTION_TRUNCATED_BLOCKED: "ACTION_TRUNCATED_BLOCKED",
  SESSION_NOT_FOUND: "SESSION_NOT_FOUND",

  // Framing & Transport Errors
  UNSUPPORTED_VERSION: "UNSUPPORTED_VERSION",
  INVALID_MESSAGE: "INVALID_MESSAGE",
  DESTINATION_UNREACHABLE: "DESTINATION_UNREACHABLE",
  PAYLOAD_TOO_LARGE: "PAYLOAD_TOO_LARGE",
  RATE_LIMIT_EXCEEDED: "RATE_LIMIT_EXCEEDED",
  INTERNAL_ERROR: "INTERNAL_ERROR",
} as const;

export type ProtocolErrorCode = (typeof ProtocolErrorCode)[keyof typeof ProtocolErrorCode];

export class ProtocolError extends Error {
  public readonly code: ProtocolErrorCode;
  public readonly correlationId?: string;
  public readonly retryable: boolean;

  constructor(
    code: ProtocolErrorCode,
    message: string,
    options?: { correlationId?: string; retryable?: boolean }
  ) {
    super(message);
    this.name = "ProtocolError";
    this.code = code;
    this.correlationId = options?.correlationId;
    this.retryable = options?.retryable ?? false;
  }
}
