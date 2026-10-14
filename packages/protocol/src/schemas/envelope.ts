import { z } from "zod";
import { PROTOCOL_VERSION } from "../constants.js";

/**
 * Standard Envelope Schema for Kadivox Protocol v1
 */
export const KadivoxEnvelopeSchema = z.object({
  $schema: z.string().url().optional(),
  v: z.literal(PROTOCOL_VERSION, {
    errorMap: () => ({ message: `Unsupported protocol version. Must be '${PROTOCOL_VERSION}'.` }),
  }),
  id: z.string().min(1, "Message ID must not be empty").max(128, "Message ID too long"),
  type: z.string().min(1, "Message type must not be empty").max(64, "Message type too long"),
  ts: z.number().int().positive("Timestamp must be positive integer milliseconds"),
  from: z.string().min(1, "Sender ID must not be empty").max(128, "Sender ID too long"),
  to: z.string().min(1, "Destination ID must not be empty").max(128, "Destination ID too long"),
  payload: z.record(z.unknown()),
  sig: z.string().max(512, "Signature too long").optional(),
});

export type KadivoxEnvelope<T = Record<string, unknown>> = z.infer<typeof KadivoxEnvelopeSchema> & {
  payload: T;
};
