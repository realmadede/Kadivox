import { z } from "zod";
import { MAX_FRAME_SIZE_BYTES } from "./constants.js";
import { ProtocolError, ProtocolErrorCode } from "./errors.js";
import { KadivoxEnvelope, KadivoxEnvelopeSchema } from "./schemas/envelope.js";
import {
  HandshakeHelloEnvelopeSchema,
  HandshakeWelcomeEnvelopeSchema,
  HandshakeRejectEnvelopeSchema,
} from "./schemas/handshake.js";
import { DesktopPresenceEnvelopeSchema } from "./schemas/presence.js";
import { SessionUpdateEnvelopeSchema } from "./schemas/session.js";
import {
  ApprovalRequestEnvelopeSchema,
  ApprovalDecisionEnvelopeSchema,
  ApprovalResolvedEnvelopeSchema,
} from "./schemas/approval.js";
import { ErrorResponseEnvelopeSchema } from "./schemas/error.js";

/**
 * Union map of all typed envelope schemas supported by Kadivox Protocol v1
 */
export const ProtocolMessageSchemaMap = {
  "handshake.hello": HandshakeHelloEnvelopeSchema,
  "handshake.welcome": HandshakeWelcomeEnvelopeSchema,
  "handshake.reject": HandshakeRejectEnvelopeSchema,
  "desktop.presence": DesktopPresenceEnvelopeSchema,
  "session.update": SessionUpdateEnvelopeSchema,
  "approval.request": ApprovalRequestEnvelopeSchema,
  "approval.decision": ApprovalDecisionEnvelopeSchema,
  "approval.resolved": ApprovalResolvedEnvelopeSchema,
  "error.response": ErrorResponseEnvelopeSchema,
} as const;

export type SupportedMessageType = keyof typeof ProtocolMessageSchemaMap;

export type AnyProtocolEnvelope =
  | z.infer<typeof HandshakeHelloEnvelopeSchema>
  | z.infer<typeof HandshakeWelcomeEnvelopeSchema>
  | z.infer<typeof HandshakeRejectEnvelopeSchema>
  | z.infer<typeof DesktopPresenceEnvelopeSchema>
  | z.infer<typeof SessionUpdateEnvelopeSchema>
  | z.infer<typeof ApprovalRequestEnvelopeSchema>
  | z.infer<typeof ApprovalDecisionEnvelopeSchema>
  | z.infer<typeof ApprovalResolvedEnvelopeSchema>
  | z.infer<typeof ErrorResponseEnvelopeSchema>;

/**
 * Parses and validates an incoming raw text frame against Kadivox Protocol v1.
 * 1. Enforces max 64 KiB frame size.
 * 2. Parses valid JSON.
 * 3. Enforces envelope structure.
 * 4. Validates payload according to message type.
 */
export function parseFrame(raw: string): AnyProtocolEnvelope {
  // 1. Frame size check (UTF-8 byte length)
  const byteLength = new TextEncoder().encode(raw).length;
  if (byteLength > MAX_FRAME_SIZE_BYTES) {
    throw new ProtocolError(
      ProtocolErrorCode.PAYLOAD_TOO_LARGE,
      `Frame size (${byteLength} bytes) exceeds maximum limit of ${MAX_FRAME_SIZE_BYTES} bytes (64 KiB).`
    );
  }

  // 2. Parse JSON
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch (err) {
    throw new ProtocolError(
      ProtocolErrorCode.INVALID_MESSAGE,
      `Malformed JSON: ${(err as Error).message}`
    );
  }

  if (typeof parsed !== "object" || parsed === null) {
    throw new ProtocolError(
      ProtocolErrorCode.INVALID_MESSAGE,
      "Message must be a JSON object"
    );
  }

  // 3. Inspect envelope header
  const envelopeResult = KadivoxEnvelopeSchema.safeParse(parsed);
  if (!envelopeResult.success) {
    const issue = envelopeResult.error.issues[0];
    const message = issue ? `${issue.path.join(".")}: ${issue.message}` : "Invalid envelope";
    
    // Check if error is version mismatch
    const isVersionMismatch = envelopeResult.error.issues.some((i) => i.path[0] === "v");
    if (isVersionMismatch) {
      throw new ProtocolError(ProtocolErrorCode.UNSUPPORTED_VERSION, message);
    }
    throw new ProtocolError(ProtocolErrorCode.INVALID_MESSAGE, message);
  }

  const envelope = envelopeResult.data;
  const messageType = envelope.type as SupportedMessageType;
  const schema = ProtocolMessageSchemaMap[messageType];

  if (!schema) {
    throw new ProtocolError(
      ProtocolErrorCode.INVALID_MESSAGE,
      `Unknown or unsupported message type: '${envelope.type}'`
    );
  }

  // 4. Validate specific payload contract
  const fullValidation = schema.safeParse(parsed);
  if (!fullValidation.success) {
    const issue = fullValidation.error.issues[0];
    const message = issue ? `${issue.path.join(".")}: ${issue.message}` : "Invalid payload";
    throw new ProtocolError(ProtocolErrorCode.INVALID_MESSAGE, message);
  }

  return fullValidation.data as AnyProtocolEnvelope;
}

/**
 * Serializes a validated protocol envelope to a JSON string frame.
 * Enforces the 64 KiB frame boundary before output.
 */
export function serializeFrame(envelope: AnyProtocolEnvelope | KadivoxEnvelope): string {
  const json = JSON.stringify(envelope);
  const byteLength = new TextEncoder().encode(json).length;
  if (byteLength > MAX_FRAME_SIZE_BYTES) {
    throw new ProtocolError(
      ProtocolErrorCode.PAYLOAD_TOO_LARGE,
      `Serialized frame size (${byteLength} bytes) exceeds maximum limit of ${MAX_FRAME_SIZE_BYTES} bytes (64 KiB).`
    );
  }
  return json;
}
