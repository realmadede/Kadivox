import { z } from "zod";
import { KadivoxEnvelopeSchema } from "./envelope.js";

/**
 * desktop.presence
 * Broadcast by Desktop to Cloud Relay and authorized paired mobile devices.
 */
export const DesktopPresencePayloadSchema = z.object({
  status: z.enum(["online", "offline", "away"]),
  hostname: z.string().max(256).optional(),
  keep_awake_enabled: z.boolean().default(false),
  active_agent_sessions: z.number().int().nonnegative().default(0),
});

export const DesktopPresenceEnvelopeSchema = KadivoxEnvelopeSchema.extend({
  type: z.literal("desktop.presence"),
  payload: DesktopPresencePayloadSchema,
});

export type DesktopPresencePayload = z.infer<typeof DesktopPresencePayloadSchema>;
export type DesktopPresenceEnvelope = z.infer<typeof DesktopPresenceEnvelopeSchema>;
