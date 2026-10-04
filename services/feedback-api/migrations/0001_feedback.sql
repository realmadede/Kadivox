CREATE TABLE IF NOT EXISTS feedback (
    id TEXT PRIMARY KEY NOT NULL,
    created_at INTEGER NOT NULL,
    rating INTEGER NOT NULL CHECK (rating BETWEEN 1 AND 5),
    category TEXT NOT NULL CHECK (category IN ('bug', 'idea', 'design', 'other')),
    message TEXT NOT NULL DEFAULT '',
    email_optional TEXT,
    app_version TEXT NOT NULL,
    platform TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS feedback_created_at_idx ON feedback(created_at);

CREATE TABLE IF NOT EXISTS rate_limits (
    bucket_key TEXT PRIMARY KEY NOT NULL,
    window_start INTEGER NOT NULL,
    hits INTEGER NOT NULL,
    expires_at INTEGER NOT NULL
);
