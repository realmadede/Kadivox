# Update Security

No updater, update endpoint, manifest format, signing key, or update client exists. Cloudflare-hosted update delivery is only a possible future infrastructure use, not a trust decision or implemented service.

Before updates are implemented, define signed metadata and artifact verification, key custody and rotation, rollback/downgrade behavior, expiry, platform-specific signing, failure handling, and a recovery path. Transport security alone is not artifact authenticity. Never commit private signing keys or credentials.
