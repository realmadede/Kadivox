# Database Schema Specification (Cloudflare D1)

> **Status:** Initial relay schema executed in Phase 03 (`migrations/0001_initial_relay_schema.sql`). Ephemeral pairing tickets and release manifest tables are planned for Phase 06 and Phase 08/09. Commercial licensing/payment tables were retired by `ADR-019` (MIT Open-Source Model B).

This document defines the structured schema for Cloudflare D1 (SQLite-compatible) supporting desktop installations, paired mobile devices, ephemeral pairing tickets, release manifests, and optional anonymous download counts.

---

## 1. Executed Phase 03 Initial Relay Migration

File: `services/cloud/migrations/0001_initial_relay_schema.sql` (applied locally via `wrangler d1 migrations apply DB --local`):

```sql
-- 1. Desktop Installations
CREATE TABLE IF NOT EXISTS installations (
    id TEXT PRIMARY KEY, -- installation_id (UUIDv4)
    public_key TEXT NOT NULL, -- Ed25519 public key (Base64)
    hostname TEXT,
    platform TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    last_seen_at INTEGER NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('active', 'revoked')) DEFAULT 'active'
);

CREATE INDEX IF NOT EXISTS idx_installations_status ON installations(status);

-- 2. Paired Devices (Mobile Clients bound to an Installation)
CREATE TABLE IF NOT EXISTS paired_devices (
    id TEXT PRIMARY KEY, -- device_id (UUIDv4)
    installation_id TEXT NOT NULL REFERENCES installations(id) ON DELETE CASCADE,
    device_name TEXT NOT NULL,
    public_key TEXT NOT NULL, -- Ed25519 public key (Base64)
    fcm_token TEXT,
    apns_token TEXT,
    created_at INTEGER NOT NULL,
    last_active_at INTEGER NOT NULL,
    revoked_at INTEGER
);

CREATE INDEX IF NOT EXISTS idx_paired_devices_installation ON paired_devices(installation_id);
CREATE INDEX IF NOT EXISTS idx_paired_devices_revoked ON paired_devices(revoked_at);

-- 3. Development/Test Authentication Tokens (Isolated Dev Auth Boundary — disabled in production)
CREATE TABLE IF NOT EXISTS test_auth_tokens (
    token TEXT PRIMARY KEY,
    client_id TEXT NOT NULL,
    installation_id TEXT NOT NULL REFERENCES installations(id) ON DELETE CASCADE,
    role TEXT NOT NULL CHECK (role IN ('desktop', 'mobile')),
    device_name TEXT,
    expires_at INTEGER NOT NULL,
    revoked INTEGER NOT NULL DEFAULT 0 CHECK (revoked IN (0, 1)),
    created_at INTEGER NOT NULL
);
```

---

## 2. Planned Phase 06 & Phase 08/09 Schema Additions (SQL DDL)

```sql
-- 4. Ephemeral Pairing Tickets (Phase 06)
CREATE TABLE IF NOT EXISTS pairing_tickets (
    ticket_id TEXT PRIMARY KEY, -- UUIDv4
    installation_id TEXT NOT NULL REFERENCES installations(id) ON DELETE CASCADE,
    e_pub_d TEXT NOT NULL, -- Ephemeral X25519 public key of desktop
    t_invite_hash TEXT NOT NULL, -- SHA256 of invitation token
    manual_code_hash TEXT, -- Optional hashed 6-char fallback code
    attempts INTEGER NOT NULL DEFAULT 0,
    max_attempts INTEGER NOT NULL DEFAULT 3,
    expires_at INTEGER NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_pairing_tickets_expires ON pairing_tickets(expires_at);

-- 5. Releases and Verified Artifacts (Phase 08/09)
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
    release_id TEXT NOT NULL REFERENCES releases(id) ON DELETE CASCADE,
    os TEXT NOT NULL CHECK (os IN ('linux', 'windows', 'macos')),
    arch TEXT NOT NULL CHECK (arch IN ('x86_64', 'aarch64')),
    format TEXT NOT NULL, -- deb, tar.gz, AppImage, msi, dmg
    r2_key TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    signature TEXT, -- Minisign signature
    available INTEGER NOT NULL DEFAULT 1
);

-- 6. Anonymous Release Download Counts (FR-14, optional coarse metrics)
CREATE TABLE IF NOT EXISTS downloads (
    id TEXT PRIMARY KEY,
    release_id TEXT NOT NULL REFERENCES releases(id) ON DELETE CASCADE,
    os TEXT NOT NULL CHECK (os IN ('linux', 'windows', 'macos')),
    arch TEXT NOT NULL CHECK (arch IN ('x86_64', 'aarch64')),
    format TEXT NOT NULL,
    downloaded_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_downloads_os_date ON downloads(os, downloaded_at);
```
