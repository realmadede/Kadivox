# Kadivox Feedback API

This Cloudflare Worker accepts explicit user feedback at `POST /v1/feedback` and stores it in D1. No production endpoint or account is configured. The checked-in D1 IDs are local placeholders; do not deploy them. Configure production D1 IDs, `ALLOWED_ORIGINS`, and the `RATE_LIMIT_HMAC_SECRET` secret in the deployment environment before any deployment.

The request accepts `rating` (integer 1-5), `category` (`bug`, `idea`, `design`, `other`), `message` (up to 2,000 characters), optional `email_optional` (up to 254 characters), `app_version` (up to 32 characters), `platform` (`linux`, `windows`, `macos`, `other`), and an optional honeypot field `website`. The Worker rejects oversized bodies, malformed values, unapproved browser origins, and requests exceeding six submissions per hour per short-lived HMAC IP fingerprint. Raw IP addresses are not stored. Rate-limit fingerprints expire after 24 hours and the scheduled cleanup removes expired entries.

## Data Model

The `feedback` D1 table stores only `id`, `created_at`, `rating`, `category`, `message`, nullable `email_optional`, `app_version`, and `platform`. The `rate_limits` table stores an HMAC-derived fingerprint plus an hourly bucket, hit count, and expiry; entries are deleted after 24 hours. The raw client IP is used only in memory to derive the fingerprint and is never written to D1. Feedback has no automatic deletion policy yet; production deployment requires an approved retention period and a documented operator access policy.

The API does not attach source code, transcripts, terminal contents, screenshots, camera data, paths, commands, or other device data. The optional email address is stored only when the user supplies it. D1 feedback records are retained until an operator deletes them; retention and access procedures must be set before production deployment.

Local development requires Wrangler and a local D1 database. Apply the migration locally with `npx wrangler d1 migrations apply kadivox-feedback-local --local`, then run `npm run dev`. The worker defaults to local-only development configuration; it is not linked from the desktop app until a real endpoint is configured.
