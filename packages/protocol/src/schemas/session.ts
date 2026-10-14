import { z } from "zod";
import { KadivoxEnvelopeSchema } from "./envelope.js";

/**
 * session.update
 * Emitted by Desktop when an agent session begins, updates state, or terminates.
 */
export const SessionUpdatePayloadSchema = z.object({
  session_id: z.string().min(1, "session_id required").max(128),
  agent_type: z.string().min(1, "agent_type required").max(64),
  cwd: z.string().min(1, "cwd required").max(1024),
  status: z.enum(["startup", "idle", "busy", "waiting_approval", "terminated"]),
  last_activity_ts: z.number().int().positive(),
  active_tool: z.string().nullable().optional(),
});

export const SessionUpdateEnvelopeSchema = KadivoxEnvelopeSchema.extend({
  type: z.literal("session.update"),
  payload: SessionUpdatePayloadSchema,
});

export type SessionUpdatePayload = z.infer<typeof SessionUpdatePayloadSchema>;
export type SessionUpdateEnvelope = z.infer<typeof SessionUpdateEnvelopeSchema>;
