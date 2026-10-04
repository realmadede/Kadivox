import assert from "node:assert/strict";
import { test } from "node:test";
import worker, { validateInput } from "../src/index.ts";

const validFeedback = {
  rating: 5,
  category: "idea",
  message: "A useful settings experience.",
  email_optional: null,
  app_version: "0.1.0",
  platform: "linux",
};

test("accepts the documented feedback fields", () => {
  assert.deepEqual(validateInput(validFeedback), {
    ...validFeedback,
    website: "",
  });
});

test("rejects ratings outside the integer 1 through 5 range", () => {
  assert.equal(validateInput({ ...validFeedback, rating: 0 }), null);
  assert.equal(validateInput({ ...validFeedback, rating: 6 }), null);
  assert.equal(validateInput({ ...validFeedback, rating: 2.5 }), null);
});

test("rejects unsupported categories, platforms, and malformed email", () => {
  assert.equal(validateInput({ ...validFeedback, category: "support" }), null);
  assert.equal(validateInput({ ...validFeedback, platform: "bsd" }), null);
  assert.equal(validateInput({ ...validFeedback, email_optional: "not-an-email" }), null);
});

test("enforces message, email, and app version length limits", () => {
  assert.equal(validateInput({ ...validFeedback, message: "m".repeat(2_001) }), null);
  assert.equal(validateInput({ ...validFeedback, email_optional: `a${"b".repeat(250)}@x.co` }), null);
  assert.equal(validateInput({ ...validFeedback, app_version: "v".repeat(33) }), null);
});

test("rejects non-object input and malformed honeypot values", () => {
  assert.equal(validateInput(null), null);
  assert.equal(validateInput([]), null);
  assert.equal(validateInput({ ...validFeedback, website: 4 }), null);
});

function createEnvironment() {
  const statements: Array<{ query: string; values: unknown[] }> = [];
  const hitsByKey = new Map<string, number>();
  const env = {
    ENVIRONMENT: "development",
    ALLOWED_ORIGINS: "https://kadivox.example",
    DB: {
      prepare(query: string) {
        let values: unknown[] = [];
        const statement = {
          bind(...bound: unknown[]) {
            values = bound;
            return statement;
          },
          async run() {
            statements.push({ query, values });
            if (query.includes("INSERT INTO rate_limits")) {
              const bucketKey = String(values[0]);
              hitsByKey.set(bucketKey, (hitsByKey.get(bucketKey) ?? 0) + 1);
            }
            return { success: true };
          },
          async first() {
            return { hits: hitsByKey.get(String(values[0])) ?? 0 };
          },
        };
        return statement;
      },
    },
  };
  return { env, statements };
}

function feedbackRequest(body: unknown, origin = "https://kadivox.example") {
  return new Request("https://feedback.example/v1/feedback", {
    method: "POST",
    headers: { Origin: origin, "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
}

test("stores accepted feedback after the explicit POST", async () => {
  const { env, statements } = createEnvironment();
  const response = await worker.fetch(feedbackRequest(validFeedback), env);
  assert.equal(response.status, 201);
  assert.ok(statements.some(({ query }) => query.includes("INSERT INTO feedback")));
  assert.equal(response.headers.get("Access-Control-Allow-Origin"), "https://kadivox.example");
});

test("rejects unapproved origins before touching the database", async () => {
  const { env, statements } = createEnvironment();
  const response = await worker.fetch(feedbackRequest(validFeedback, "https://untrusted.example"), env);
  assert.equal(response.status, 403);
  assert.equal(statements.length, 0);
});

test("returns an accepted response for the honeypot without storing the submission", async () => {
  const { env, statements } = createEnvironment();
  const response = await worker.fetch(feedbackRequest({ ...validFeedback, website: "spam" }), env);
  assert.equal(response.status, 202);
  assert.equal(statements.length, 0);
});

test("limits a client to six submissions per hour", async () => {
  const { env } = createEnvironment();
  const statuses: number[] = [];
  for (let attempt = 0; attempt < 7; attempt += 1) {
    statuses.push((await worker.fetch(feedbackRequest(validFeedback), env)).status);
  }
  assert.deepEqual(statuses, [201, 201, 201, 201, 201, 201, 429]);
});

test("rejects oversized streamed bodies without a content-length header", async () => {
  const { env } = createEnvironment();
  const request = new Request("https://feedback.example/v1/feedback", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: new ReadableStream({
      start(controller) {
        controller.enqueue(new Uint8Array(9_000));
        controller.close();
      },
    }),
    duplex: "half",
  } as RequestInit);
  const response = await worker.fetch(request, env);
  assert.equal(response.status, 413);
});
