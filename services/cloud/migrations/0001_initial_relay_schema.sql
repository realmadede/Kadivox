-- Kadivox Cloud Relay Initial Schema Migration
-- Migration: 0001_initial_relay_schema.sql
-- Minimum persistent tables for relay prototype and isolated test identity model.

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
    device_name TEXT NOT NULL, -- e.g. "Pixel 8 Pro", "iPhone 15"
    public_key TEXT NOT NULL, -- Ed25519 public key (Base64)
    fcm_token TEXT, -- Optional push token for Android wakeup
    apns_token TEXT, -- Optional push token for iOS wakeup
    created_at INTEGER NOT NULL,
    last_active_at INTEGER NOT NULL,
    revoked_at INTEGER -- NULL if active; timestamp if revoked
);

CREATE INDEX IF NOT EXISTS idx_paired_devices_installation ON paired_devices(installation_id);
CREATE INDEX IF NOT EXISTS idx_paired_devices_revoked ON paired_devices(revoked_at);

-- 3. Development/Test Authentication Tokens (Isolated Dev Auth Boundary)
-- Note: Production pairing will issue cryptographic session credentials;
-- this table provides isolated, reproducible credentials for test harnesses.
CREATE TABLE IF NOT EXISTS test_auth_tokens (
    token TEXT PRIMARY KEY,
    client_id TEXT NOT NULL, -- inst_xxx (desktop) or dev_xxx (mobile)
    installation_id TEXT NOT NULL REFERENCES installations(id) ON DELETE CASCADE,
    role TEXT NOT NULL CHECK (role IN ('desktop', 'mobile')),
    device_name TEXT,
    expires_at INTEGER NOT NULL,
    revoked INTEGER NOT NULL DEFAULT 0 CHECK (revoked IN (0, 1)),
    created_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_test_auth_tokens_client ON test_auth_tokens(client_id);
CREATE INDEX IF NOT EXISTS idx_test_auth_tokens_inst ON test_auth_tokens(installation_id);
