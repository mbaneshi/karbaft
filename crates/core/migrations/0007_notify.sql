-- One-time codes that link the owner's Bale chat to the platform bot. A new
-- code replaces all earlier ones; a code is live while unused and unexpired.
CREATE TABLE notify_link_codes (
    code TEXT PRIMARY KEY,
    expires_at TEXT NOT NULL,
    used_at TEXT,
    misses INTEGER NOT NULL DEFAULT 0
);
