-- Chat link: a signed-in user gets a short one-time code; an external chat
-- client redeems it with an opaque `external_ref` and receives a bearer
-- token. Only hashes are stored (same SHA-256 hex as session tokens), never
-- the code or the token. Times are `clock::to_db` text.
--
-- `chat_link_code`: one outstanding code per user (issuing deletes the
-- earlier unused one); 10 minutes, single use.
CREATE TABLE chat_link_code (
    code_hash  TEXT PRIMARY KEY,
    user_id    TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at TEXT NOT NULL,
    used_at    TEXT
);
CREATE INDEX chat_link_code_user ON chat_link_code (user_id);

-- `chat_link`: 30 days, no renewal. At most one active (unrevoked) link per
-- user and per `external_ref`; a new redeem revokes the old one.
CREATE TABLE chat_link (
    id           TEXT PRIMARY KEY,
    user_id      TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    external_ref TEXT NOT NULL,
    token_hash   TEXT NOT NULL UNIQUE,
    created_at   TEXT NOT NULL,
    expires_at   TEXT NOT NULL,
    revoked_at   TEXT,
    last_used_at TEXT
);
CREATE UNIQUE INDEX chat_link_active_user ON chat_link (user_id) WHERE revoked_at IS NULL;
CREATE UNIQUE INDEX chat_link_active_ref ON chat_link (external_ref) WHERE revoked_at IS NULL;
