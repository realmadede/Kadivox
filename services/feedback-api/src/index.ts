type FeedbackCategory = "bug" | "idea" | "design" | "other";

interface FeedbackInput {
  rating: number;
  category: FeedbackCategory;
  message: string;
  email_optional: string | null;
  app_version: string;
  platform: "linux" | "windows" | "macos" | "other";
  website?: string;
}

interface D1Result<T = unknown> {
  results?: T[];
  success: boolean;
}

interface D1PreparedStatement {
  bind(...values: unknown[]): D1PreparedStatement;
  first<T = unknown>(): Promise<T | null>;
  run<T = unknown>(): Promise<D1Result<T>>;
}

interface D1Database {
  prepare(query: string): D1PreparedStatement;
}

interface Env {
  DB: D1Database;
  ENVIRONMENT?: string;
  ALLOWED_ORIGINS?: string;
  RATE_LIMIT_HMAC_SECRET?: string;
}

const MAX_BODY_BYTES = 8_192;
const MAX_MESSAGE_LENGTH = 2_000;
const RATE_LIMIT = 6;
const RATE_WINDOW_SECONDS = 3_600;
const RATE_RETENTION_SECONDS = 86_400;
const CATEGORIES = new Set<FeedbackCategory>(["bug", "idea", "design", "other"]);
const PLATFORMS = new Set(["linux", "windows", "macos", "other"]);

async function readBoundedBody(request: Request): Promise<string | null> {
  const reader = request.body?.getReader();
  if (!reader) return "";

  const chunks: Uint8Array[] = [];
  let totalBytes = 0;
  while (true) {
    const { done, value } = await reader.read();
    if (done) break;
    totalBytes += value.byteLength;
    if (totalBytes > MAX_BODY_BYTES) {
      await reader.cancel();
      return null;
    }
    chunks.push(value);
  }

  const body = new Uint8Array(totalBytes);
  let offset = 0;
  for (const chunk of chunks) {
    body.set(chunk, offset);
    offset += chunk.byteLength;
  }
  return new TextDecoder().decode(body);
}

function json(body: unknown, status: number, headers: HeadersInit = {}): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json; charset=utf-8", ...headers },
  });
}

function allowedOrigin(request: Request, env: Env): string | null | false {
  const origin = request.headers.get("Origin");
  if (!origin) return null;
  const origins = (env.ALLOWED_ORIGINS ?? "").split(",").map((value) => value.trim());
  return origins.includes(origin) ? origin : false;
}

export function validateInput(value: unknown): FeedbackInput | null {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return null;
  const data = value as Record<string, unknown>;
  const email = data.email_optional;
  const message = data.message ?? "";

  if (!Number.isInteger(data.rating) || Number(data.rating) < 1 || Number(data.rating) > 5) return null;
  if (typeof data.category !== "string" || !CATEGORIES.has(data.category as FeedbackCategory)) return null;
  if (typeof message !== "string" || message.length > MAX_MESSAGE_LENGTH) return null;
  if (email !== null && email !== undefined && (typeof email !== "string" || email.length > 254 || !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email))) return null;
  if (typeof data.app_version !== "string" || data.app_version.length < 1 || data.app_version.length > 32) return null;
  if (typeof data.platform !== "string" || !PLATFORMS.has(data.platform)) return null;
  if (data.website !== undefined && typeof data.website !== "string") return null;

  return {
    rating: Number(data.rating),
    category: data.category as FeedbackCategory,
    message,
    email_optional: typeof email === "string" && email.length > 0 ? email : null,
    app_version: data.app_version,
    platform: data.platform as FeedbackInput["platform"],
    website: typeof data.website === "string" ? data.website : "",
  };
}

async function rateLimitKey(ip: string, secret: string): Promise<string> {
  const key = await crypto.subtle.importKey(
    "raw",
    new TextEncoder().encode(secret),
    { name: "HMAC", hash: "SHA-256" },
    false,
    ["sign"],
  );
  const digest = await crypto.subtle.sign("HMAC", key, new TextEncoder().encode(ip));
  return [...new Uint8Array(digest)].map((byte) => byte.toString(16).padStart(2, "0")).join("");
}

async function checkRateLimit(request: Request, env: Env, now: number): Promise<boolean> {
  const secret = env.RATE_LIMIT_HMAC_SECRET ??
    (env.ENVIRONMENT === "development" ? "local-development-only" : "");
  if (!secret) throw new Error("RATE_LIMIT_HMAC_SECRET is not configured");

  const ip = request.headers.get("CF-Connecting-IP") ?? "local-client";
  const fingerprint = await rateLimitKey(ip, secret);
  const bucket = Math.floor(now / RATE_WINDOW_SECONDS);
  const bucketKey = `${fingerprint}:${bucket}`;
  await env.DB.prepare(
    "INSERT INTO rate_limits (bucket_key, window_start, hits, expires_at) VALUES (?, ?, 1, ?) ON CONFLICT(bucket_key) DO UPDATE SET hits = hits + 1",
  ).bind(bucketKey, bucket, now + RATE_RETENTION_SECONDS).run();
  const record = await env.DB.prepare(
    "SELECT hits FROM rate_limits WHERE bucket_key = ?",
  ).bind(bucketKey).first<{ hits: number }>();
  return (record?.hits ?? RATE_LIMIT + 1) <= RATE_LIMIT;
}

async function handleFeedback(request: Request, env: Env): Promise<Response> {
  const origin = allowedOrigin(request, env);
  if (origin === false) return json({ error: "origin_not_allowed" }, 403);
  const cors: Record<string, string> = origin
    ? { "Access-Control-Allow-Origin": origin, Vary: "Origin" }
    : {};

  if (request.method === "OPTIONS") {
    return new Response(null, {
      status: 204,
      headers: {
        ...cors,
        "Access-Control-Allow-Methods": "POST, OPTIONS",
        "Access-Control-Allow-Headers": "Content-Type",
        "Access-Control-Max-Age": "600",
      },
    });
  }
  if (request.method !== "POST") return json({ error: "method_not_allowed" }, 405, cors);
  if (Number(request.headers.get("Content-Length") ?? 0) > MAX_BODY_BYTES) {
    return json({ error: "payload_too_large" }, 413, cors);
  }

  let body: unknown;
  try {
    const raw = await readBoundedBody(request);
    if (raw === null) return json({ error: "payload_too_large" }, 413, cors);
    body = JSON.parse(raw);
  } catch {
    return json({ error: "invalid_json" }, 400, cors);
  }

  const input = validateInput(body);
  if (!input) return json({ error: "invalid_feedback" }, 400, cors);
  if (input.website) return json({ ok: true }, 202, cors);

  const now = Math.floor(Date.now() / 1_000);
  try {
    if (!(await checkRateLimit(request, env, now))) {
      return json({ error: "rate_limited" }, 429, { ...cors, "Retry-After": String(RATE_WINDOW_SECONDS) });
    }
    await env.DB.prepare(
      "INSERT INTO feedback (id, created_at, rating, category, message, email_optional, app_version, platform) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    ).bind(
      crypto.randomUUID(),
      now,
      input.rating,
      input.category,
      input.message,
      input.email_optional,
      input.app_version,
      input.platform,
    ).run();
  } catch {
    return json({ error: "feedback_unavailable" }, 503, cors);
  }
  return json({ ok: true }, 201, cors);
}

export default {
  fetch(request: Request, env: Env): Promise<Response> {
    const url = new URL(request.url);
    if (url.pathname !== "/v1/feedback") return Promise.resolve(json({ error: "not_found" }, 404));
    return handleFeedback(request, env);
  },
  async scheduled(_controller: unknown, env: Env): Promise<void> {
    await env.DB.prepare("DELETE FROM rate_limits WHERE expires_at < ?")
      .bind(Math.floor(Date.now() / 1_000)).run();
  },
};
