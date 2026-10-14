/**
 * Protocol Constants for Kadivox Protocol v1
 */

export const PROTOCOL_VERSION = "1" as const;

/**
 * Maximum frame size: 64 KiB (65,536 bytes).
 * Any WebSocket text frame exceeding this length MUST be rejected and dropped.
 */
export const MAX_FRAME_SIZE_BYTES = 64 * 1024;

/**
 * Maximum tool input preview size: 4 KiB (4,096 bytes).
 */
export const MAX_TOOL_INPUT_PREVIEW_BYTES = 4 * 1024;

/**
 * Maximum preview line count before truncation: 50 lines.
 */
export const MAX_TOOL_INPUT_PREVIEW_LINES = 50;

/**
 * Maximum characters allowed for high-level action summary.
 */
export const MAX_SUMMARY_CHARS = 256;

/**
 * Default approval request timeout: 90 seconds (90,000 ms).
 */
export const DEFAULT_REQUEST_TIMEOUT_MS = 90_000;
export const DEFAULT_APPROVAL_TIMEOUT_MS = DEFAULT_REQUEST_TIMEOUT_MS;

/**
 * Default heartbeat interval: 30 seconds (30,000 ms).
 */
export const DEFAULT_HEARTBEAT_INTERVAL_MS = 30_000;
