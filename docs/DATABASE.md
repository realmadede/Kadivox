# Database (proposed, D1)

All schemas are **proposed** until implemented.

## Entities

- `licence_allocations`: per OS (linux/windows/macos), free_limit (25), free_claimed count.
- `entitlements`: id, os, kind (free|paid), status, email (nullable, paid only), created_at, payment_id.
- `payments`: provider reference, status, amount, currency, verified_at (set only after provider verification).
- `pricing`: per OS, amount, currency, effective_at, set by admin.
- `downloads`: release id, os, timestamp, coarse metadata. Independent of entitlements.
- `releases`: version, channel, status.
- `release_artifacts`: release id, os, arch, format, R2 key, checksum, signature, available flag.
- `installations`: installation id, entitlement id, public key, status (activation limit unresolved, OD-1).
- `paired_devices`: mobile device id, installation id, public key, status, revoked_at.
- `admin_users`, `audit_log`.

## Relationships

entitlement 1—N installations; installation 1—N paired_devices; payment 1—0..1 entitlement; release 1—N artifacts; releases 1—N downloads.

## Notes

Live session content is not planned for persistent cloud storage. Counter increments for free allocations must be atomic to avoid exceeding 25.
