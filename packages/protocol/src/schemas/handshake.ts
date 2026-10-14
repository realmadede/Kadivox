import { z } from "zod";
import { KadivoxEnvelopeSchema } from "./envelope.js";
import { PROTOCOL_VERSION, DEFAULT_HEARTBEAT_INTERVAL_MS } from "../constants.js";

/**
 * handshake.hello
 * Client initiates protocol negotiation upon WebSocket connection.
 */
export const HandshakeHelloPayloadSchema = z.object({
  supported_versions: z.array(z.string()).nonempty("Must declare at least one supported protocol version"),
  client_type: z.enum(["desktop", "mobile"], {
    errorMap: () => ({ message: "client_type must be either 'desktop' or 'mobile'" }),
  }),
  client_version: z.string().min(1).max(32),
  platform: z.string().min(1).max(64),
});

export const HandshakeHelloEnvelopeSchema = KadivoxEnvelopeSchema.extend({
  type: z.literal("handshake.hello"),
  to: z.literal("cloud"),
  payload: HandshakeHelloPayloadSchema,
});

export type HandshakeHelloPayload = z.infer<typeof HandshakeHelloPayloadSchema>;
export type HandshakeHelloEnvelope = z.infer<typeof HandshakeHelloEnvelopeSchema>;

/**
 * handshake.welcome
 * Server confirms protocol version and parameters.
 */
export const HandshakeWelcomePayloadSchema = z.object({
  session_ticket: z.string().optional(),
  heartbeat_interval_ms: z.number().int().positive().default(DEFAULT_HEARTBEAT_INTERVAL_MS),
  selected_version: z.literal(PROTOCOL_VERSION).default(PROTOCOL_VERSION),
});

export const HandshakeWelcomeEnvelopeSchema = KadivoxEnvelopeSchema.extend({
  type: z.literal("handshake.welcome"),
  from: z.literal("cloud"),
  payload: HandshakeWelcomePayloadSchema,
});

export type HandshakeWelcomePayload = z.infer<typeof HandshakeWelcomePayloadSchema>;
export type HandshakeWelcomeEnvelope = z.infer<typeof HandshakeWelcomeEnvelopeSchema>;

/**
 * handshake.reject
 * Server rejects connection (e.g. version mismatch or invalid auth).
 */
export const HandshakeRejectPayloadSchema = z.object({
  code: z.string().min(1),
  message: z.string().min(1),
  supported: z.array(z.string()).default([PROTOCOL_VERSION]),
});

export const HandshakeRejectEnvelopeSchema = KadivoxEnvelopeSchema.extend({
  type: z.literal("handshake.reject"),
  from: z.literal("cloud"),
  payload: HandshakeRejectPayloadSchema,
});

export type HandshakeRejectPayload = z.infer<typeof HandshakeRejectPayloadSchema>;
export type HandshakeRejectEnvelope = z.infer<typeof HandshakeRejectEnvelopeSchema>;
