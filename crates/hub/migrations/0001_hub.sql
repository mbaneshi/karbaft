-- The hub's own state: poll offset, update log, links, selection, conversations.
CREATE TABLE meta (
    k TEXT PRIMARY KEY,
    v TEXT NOT NULL
) STRICT;

CREATE TABLE update_log (
    update_id  INTEGER PRIMARY KEY,
    from_id    TEXT NOT NULL,
    chat_id    TEXT NOT NULL,
    message_id TEXT NOT NULL,
    state      TEXT NOT NULL CHECK (state IN ('received', 'processing', 'done', 'unknown', 'ignored')),
    site_id    TEXT,
    turn_ref   TEXT,
    at         TEXT NOT NULL
) STRICT;

CREATE TABLE link (
    id           TEXT PRIMARY KEY,
    bale_user_id TEXT NOT NULL,
    site_id      TEXT NOT NULL,
    token        TEXT NOT NULL,
    expires_at   TEXT NOT NULL,
    revoked_at   TEXT
) STRICT;

-- One live link per (user, site); revoked rows may pile up.
CREATE UNIQUE INDEX link_active ON link (bale_user_id, site_id) WHERE revoked_at IS NULL;

CREATE TABLE selection (
    bale_user_id TEXT PRIMARY KEY,
    link_id      TEXT NOT NULL
) STRICT;

CREATE TABLE conversation (
    link_id         TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL
) STRICT;
