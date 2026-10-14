import { z } from "zod";
import { KadivoxEnvelopeSchema } from "./envelope.js";
import { MAX_SUMMARY_CHARS } from "../constants.js";

/**
 * Structured truncation metadata
 */
export const TruncationMetadataSchema = z.object({
  original_size_bytes: z.number().int().nonnegative(),
  preview_size_bytes: z.number().int().nonnegative(),
  original_lines: z.number().int().nonnegative(),
  preview_lines: z.number().int().nonnegative(),
});

/**
 * approval.request
 * Desktop -> Cloud Relay -> Mobile
 */
export const ApprovalRequestPayloadSchema = z.object({
  request_id: z.string().min(1, "request_id required").max(128),
  session_id: z.string().min(1, "session_id required").max(128),
  cwd: z.string().min(1, "cwd required").max(1024),
  tool_name: z.string().min(1, "tool_name required").max(128),
  summary: z.string().max(MAX_SUMMARY_CHARS, `summary must not exceed ${MAX_SUMMARY_CHARS} chars`),
  tool_input_preview: z.record(z.unknown()),
  is_truncated: z.boolean().default(false),
  truncation: TruncationMetadataSchema.optional(),
  action_digest: z.string().length(64, "action_digest must be 64-character hex SHA-256"),
  permission_suggestions: z.array(z.record(z.unknown())).optional(),
  expires_at: z.number().int().positive("expires_at must be positive epoch ms"),
});

export const ApprovalRequestEnvelopeSchema = KadivoxEnvelopeSchema.extend({
  type: z.literal("approval.request"),
  payload: ApprovalRequestPayloadSchema,
});

export type ApprovalRequestPayload = z.infer<typeof ApprovalRequestPayloadSchema>;
export type ApprovalRequestEnvelope = z.infer<typeof ApprovalRequestEnvelopeSchema>;

/**
 * approval.decision
 * Mobile -> Cloud Relay -> Desktop
 * MUST include mobile Ed25519 digital signature in `sig` field of envelope.
 */
export const ApprovalDecisionPayloadSchema = z.object({
  request_id: z.string().min(1, "request_id required").max(128),
  session_id: z.string().min(1, "session_id required").max(128),
  action_digest: z.string().length(64, "action_digest must be 64-character hex SHA-256"),
  decision: z.enum(["allow", "deny"], {
    errorMap: () => ({ message: "decision must be 'allow' or 'deny'" }),
  }),
  message: z.string().nullable().optional(),
  acknowledged_truncation: z.boolean().default(false),
  decision_ts: z.number().int().positive("decision_ts must be positive epoch ms"),
});

export const ApprovalDecisionEnvelopeSchema = KadivoxEnvelopeSchema.extend({
  type: z.literal("approval.decision"),
  payload: ApprovalDecisionPayloadSchema,
  // Note: sig is validated by desktop against mobile public key; envelope enforces signature present on decision
  sig: z.string().min(1, "Digital signature 'sig' is required on approval decisions"),
});

export type ApprovalDecisionPayload = z.infer<typeof ApprovalDecisionPayloadSchema>;
export type ApprovalDecisionEnvelope = z.infer<typeof ApprovalDecisionEnvelopeSchema>;

/**
 * approval.resolved
 * Desktop -> Cloud Relay -> Mobile devices
 */
export const ApprovalResolvedPayloadSchema = z.object({
  request_id: z.string().min(1, "request_id required").max(128),
  session_id: z.string().min(1, "session_id required").max(128),
  status: z.enum(["approved", "denied", "expired", "cancelled", "interrupted"]),
  resolved_by_device: z.string().min(1).max(128).optional(),
  resolved_at: z.number().int().positive(),
});

export const ApprovalResolvedEnvelopeSchema = KadivoxEnvelopeSchema.extend({
  type: z.literal("approval.resolved"),
  payload: ApprovalResolvedPayloadSchema,
});

export type ApprovalResolvedPayload = z.infer<typeof ApprovalResolvedPayloadSchema>;
export type ApprovalResolvedEnvelope = z.infer<typeof ApprovalResolvedEnvelopeSchema>;
