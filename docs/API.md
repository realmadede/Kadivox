# API (proposed)

No endpoints exist. This lists proposed boundaries and message categories only; names are not final.

## Boundaries

- **Public web/cloud HTTP:** release manifest, download resolution, purchase initiation, payment webhooks, entitlement claim.
- **Admin HTTP:** price configuration, allocation counters, entitlements, releases, audit log. Strongly authenticated.
- **Pairing:** pairing session creation, completion, revocation.
- **Live connection (WebSocket via Durable Object):** authenticated desktop and mobile channels.

## Message categories (live channel)

- Presence/status: desktop online, agent sessions summary.
- Session events: started, updated, ended.
- Permission request / decision.
- Question / answer.
- Cancel request / result.
- Keep-awake command / state.
- Device revocation notice.
- Errors and protocol version negotiation.

## Rules

- All messages versioned, schema-defined in `packages/protocol`.
- Decisions reference a request id, session id and device id; replay-protected and expiring.
- No message category for shell execution or file access.
