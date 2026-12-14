-- One-time owner setup links (#201): a new site's owner sets a first
-- password with a token sent once. Only the token's SHA-256 is stored; a
-- link works once and is removed when used or found expired.
CREATE TABLE setup_link (
    token_hash TEXT PRIMARY KEY,
    user_id    TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at TEXT NOT NULL
);
