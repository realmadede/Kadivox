import { z } from "zod";
import { KadivoxEnvelopeSchema } from "./envelope.js";

/**
 * error.response
 * Standardized protocol error envelope.
 */
export const ErrorResponsePayloadSchema = z.object({
  code: z.string().min(1, "error code required"),
  message: z.string().min(1, "error message required"),
  correlation_id: z.string().optional(),
  retryable: z.boolean().default(false),
});

export const ErrorResponseEnvelopeSchema = KadivoxEnvelopeSchema.extend({
  type: z.literal("error.response"),
  payload: ErrorResponsePayloadSchema,
});

export type ErrorResponsePayload = z.infer<typeof ErrorResponsePayloadSchema>;
export type ErrorResponseEnvelope = z.infer<typeof ErrorResponseEnvelopeSchema>;
