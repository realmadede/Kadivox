# Database Schema Specification (Cloudflare D1)

> **Status:** Initial relay schema executed in Phase 03 (`migrations/0001_initial_relay_schema.sql`). Full licensing, payments, and release schemas are proposed for Phase 06/07.

This document defines the structured schema for Cloudflare D1 (SQLite-compatible) supporting licensing, pairing records, release manifests, download metrics, and admin operations.

---

## 0. Executed Phase 03 Initial Relay Migration

File: `services/cloud/migrations/0001_initial_relay_schema.sql` (applied locally via `wrangler d1 migrations apply DB --local`):

```sql
-- Installations table (Desktop instances)
CREATE TABLE IF NOT EXISTS installations (
    id TEXT PRIMARY KEY,
    public_key TEXT NOT NULL,
    hostname TEXT,
    platform TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    last_seen_at INTEGER NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('active', 'revoked')) DEFAULT 'active'
);

-- Paired Devices table (Mobile clients bound to an installation)
CREATE TABLE IF NOT EXISTS paired_devices (
    id TEXT PRIMARY KEY,
    installation_id TEXT NOT NULL REFERENCES installations(id) ON DELETE CASCADE,
    device_name TEXT NOT NULL,
    public_key TEXT NOT NULL,
    fcm_token TEXT,
    apns_token TEXT,
    created_at INTEGER NOT NULL,
    last_active_at INTEGER NOT NULL,
    revoked_at INTEGER
);

CREATE INDEX IF NOT EXISTS idx_paired_devices_installation ON paired_devices(installation_id);

-- Test Authentication Tokens (Phase 03 dev/test prototype boundary ONLY)
CREATE TABLE IF NOT EXISTS test_auth_tokens (
    token TEXT PRIMARY KEY,
    installation_id TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('desktop', 'mobile')),
    device_id TEXT,
    client_id TEXT NOT NULL,
    expires_at INTEGER NOT NULL,
    revoked_at INTEGER
);

CREATE INDEX IF NOT EXISTS idx_test_auth_tokens_lookup ON test_auth_tokens(token, revoked_at);
```

---

## 1. Schema Definition (SQL DDL)

```sql
-- 1. Free Lifetime Licence Allocations (per operating system)
CREATE TABLE IF NOT EXISTS licence_allocations (
    os TEXT PRIMARY KEY CHECK (os IN ('linux', 'windows', 'macos')),
    free_limit INTEGER NOT NULL DEFAULT 25,
    free_claimed INTEGER NOT NULL DEFAULT 0 CHECK (free_claimed <= free_limit),
    updated_at INTEGER NOT NULL
);

-- Initialize fixed 25 allocations per platform
INSERT OR IGNORE INTO licence_allocations (os, free_limit, free_claimed, updated_at) VALUES
('linux', 25, 0, unixepoch() * 1000),
('windows', 25, 0, unixepoch() * 1000),
('macos', 25, 0, unixepoch() * 1000);

-- 2. Entitlements (Lifetime Licences)
CREATE TABLE IF NOT EXISTS entitlements (
    id TEXT PRIMARY KEY, -- e.g. "ent_019345..." (UUIDv7)
    os TEXT NOT NULL CHECK (os IN ('linux', 'windows', 'macos')),
    kind TEXT NOT NULL CHECK (kind IN ('free', 'paid')),
    status TEXT NOT NULL CHECK (status IN ('active', 'revoked', 'refunded')) DEFAULT 'active',
    email TEXT, -- Nullable for free; collected for paid receipts & recovery
    payment_id TEXT REFERENCES payments(id),
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_entitlements_email ON entitlements(email);
CREATE INDEX IF NOT EXISTS idx_entitlements_os ON entitlements(os);

-- 3. Payments
CREATE TABLE IF NOT EXISTS payments (
    id TEXT PRIMARY KEY, -- Internal payment record UUID
    provider TEXT NOT NULL CHECK (provider IN ('stripe', 'lemonsqueezy')),
    provider_ref TEXT NOT NULL UNIQUE, -- Provider transaction / checkout ID
    status TEXT NOT NULL CHECK (status IN ('pending', 'succeeded', 'failed', 'refunded')),
    amount INTEGER NOT NULL, -- In smallest currency unit (e.g. cents)
    currency TEXT NOT NULL DEFAULT 'usd',
    email TEXT NOT NULL,
    os TEXT NOT NULL CHECK (os IN ('linux', 'windows', 'macos')),
    created_at INTEGER NOT NULL,
    verified_at INTEGER -- Set strictly after server-side provider verification
);

CREATE INDEX IF NOT EXISTS idx_payments_provider_ref ON payments(provider_ref);

-- 4. Pricing Configuration (Managed by Admin)
CREATE TABLE IF NOT EXISTS pricing (
    os TEXT PRIMARY KEY CHECK (os IN ('linux', 'windows', 'macos')),
    amount INTEGER NOT NULL, -- e.g. 4900 = $49.00
    currency TEXT NOT NULL DEFAULT 'usd',
    effective_at INTEGER NOT NULL,
    updated_by TEXT NOT NULL
);

-- 5. Downloads Tracking (Separated from Entitlements)
CREATE TABLE IF NOT EXISTS downloads (
    id TEXT PRIMARY KEY,
    release_id TEXT NOT NULL REFERENCES releases(id),
    os TEXT NOT NULL CHECK (os IN ('linux', 'windows', 'macos')),
    arch TEXT NOT NULL CHECK (arch IN ('x86_64', 'aarch64')),
    format TEXT NOT NULL, -- deb, tar.gz, AppImage, msi, dmg
    ip_hash TEXT NOT NULL, -- Anonymized daily salted hash for coarse metrics
    downloaded_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_downloads_os_date ON downloads(os, downloaded_at);

-- 6. Releases and Artifacts
CREATE TABLE IF NOT EXISTS releases (
    id TEXT PRIMARY KEY, -- e.g. "rel_0.1.0"
    version TEXT NOT NULL UNIQUE, -- SemVer string
    channel TEXT NOT NULL CHECK (channel IN ('stable', 'beta')),
    release_notes TEXT,
    released_at INTEGER NOT NULL,
    is_published INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS release_artifacts (
    id TEXT PRIMARY KEY,
    release_id TEXT NOT NULL REFERENCES releases(id),
    os TEXT NOT NULL CHECK (os IN ('linux', 'windows', 'macos')),
    arch TEXT NOT NULL CHECK (arch IN ('x86_64', 'aarch64')),
    format TEXT NOT NULL,
    r2_key TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    signature TEXT, -- Minisign / ed25519 signature
    available INTEGER NOT NULL DEFAULT 1
);

-- 7. Desktop Installations
CREATE TABLE IF NOT EXISTS installations (
    id TEXT PRIMARY KEY, -- installation_id (UUIDv4)
    entitlement_id TEXT NOT NULL REFERENCES entitlements(id),
    public_key TEXT NOT NULL, -- Ed25519 public key (Base64)
    hostname TEXT,
    platform TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    last_seen_at INTEGER NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('active', 'revoked')) DEFAULT 'active'
);

-- 8. Ephemeral Pairing Tickets
CREATE TABLE IF NOT EXISTS pairing_tickets (
    ticket_id TEXT PRIMARY KEY, -- UUIDv4
    installation_id TEXT NOT NULL REFERENCES installations(id),
    e_pub_d TEXT NOT NULL, -- Ephemeral X25519 public key of desktop
    t_invite_hash TEXT NOT NULL, -- SHA256 of invitation token
    attempts INTEGER NOT NULL DEFAULT 0,
    max_attempts INTEGER NOT NULL DEFAULT 3,
    expires_at INTEGER NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_pairing_tickets_expires ON pairing_tickets(expires_at);

-- 9. Paired Devices (Mobile)
CREATE TABLE IF NOT EXISTS paired_devices (
    id TEXT PRIMARY KEY, -- device_id (UUIDv4)
    installation_id TEXT NOT NULL REFERENCES installations(id),
    device_name TEXT NOT NULL, -- e.g. "Pixel 8 Pro"
    public_key TEXT NOT NULL, -- Ed25519 public key (Base64)
    fcm_token TEXT, -- Optional push token for Android
    apns_token TEXT, -- Optional push token for iOS
    created_at INTEGER NOT NULL,
    last_active_at INTEGER NOT NULL,
    revoked_at INTEGER -- NULL if active; timestamp if revoked
);

CREATE INDEX IF NOT EXISTS idx_paired_devices_installation ON paired_devices(installation_id);

-- 10. Admin Users and Audit Log
CREATE TABLE IF NOT EXISTS admin_users (
    id TEXT PRIMARY KEY,
    email TEXT NOT NULL UNIQUE,
    webauthn_public_key TEXT NOT NULL, -- FIDO2 / Passkey public key
    role TEXT NOT NULL CHECK (role IN ('superadmin', 'support')),
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS audit_log (
    id TEXT PRIMARY KEY,
    admin_user_id TEXT REFERENCES admin_users(id),
    action TEXT NOT NULL,
    target_entity TEXT NOT NULL,
    target_id TEXT,
    details_json TEXT,
    ip_address TEXT,
    created_at INTEGER NOT NULL
);
```

---

## 2. Key Constraints & Atomic Operations

### 2.1 Atomic Allocation Claim (Concurrency Protection)
To ensure the 25 free lifetime allocations per OS can never be over-allocated during race conditions:
```sql
UPDATE licence_allocations
SET free_claimed = free_claimed + 1,
    updated_at = unixepoch() * 1000
WHERE os = ?1
  AND free_claimed < free_limit;
```
If `changes() == 0`, the allocation is exhausted and the user must be redirected to the paid checkout flow.

### 2.2 Activation Limits (Open Decision OD-1)
As defined in [docs/DECISIONS.md](DECISIONS.md), the activation limit per entitlement (how many distinct desktop installations can be bound to one entitlement) remains an unresolved decision. The schema defines `entitlement_id` as a foreign key on `installations` with `status: 'active'`, leaving the specific enforcement threshold configurable.
