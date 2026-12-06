-- Wave 0 / M1: users, roles, sessions, settings, revisions, audit.
-- Times are UTC ISO-8601 text. IDs are UUIDv7 text.

CREATE TABLE users (
    id            TEXT PRIMARY KEY,
    username      TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    created_at    TEXT NOT NULL
);

CREATE TABLE roles (
    id    TEXT PRIMARY KEY,
    name  TEXT NOT NULL UNIQUE,
    perms TEXT NOT NULL -- JSON array of "collection:action"
);

CREATE TABLE user_roles (
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_id TEXT NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, role_id)
);

CREATE TABLE sessions (
    token_hash TEXT PRIMARY KEY,
    user_id    TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL
);

CREATE TABLE settings (
    "group"    TEXT PRIMARY KEY,
    value      TEXT NOT NULL,
    version    INTEGER NOT NULL,
    updated_by TEXT,
    updated_at TEXT
);

CREATE TABLE revisions (
    id        TEXT PRIMARY KEY,
    entity    TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    version   INTEGER NOT NULL,
    value     TEXT NOT NULL,
    author    TEXT,
    at        TEXT NOT NULL
);

CREATE TABLE audit (
    id        TEXT PRIMARY KEY,
    actor     TEXT,
    action    TEXT NOT NULL,
    entity    TEXT NOT NULL,
    entity_id TEXT,
    at        TEXT NOT NULL,
    detail    TEXT
);

CREATE INDEX audit_at ON audit(at);

INSERT INTO roles (id, name, perms) VALUES ('00000000-0000-7000-8000-000000000001', 'admin', '["*:*"]');
