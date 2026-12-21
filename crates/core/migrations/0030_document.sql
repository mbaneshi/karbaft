-- Stage 7 (#725): versioned documents. One row per version, beside the
-- owner's row (a page, the theme), which stays the head. `head` equals the
-- owner's own version counter. Deleting is allowed: retention prunes old
-- versions and deleting the owner erases its history.
CREATE TABLE document (
    kind TEXT NOT NULL,
    id TEXT NOT NULL,
    head INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    PRIMARY KEY (kind, id)
);
CREATE TABLE document_version (
    kind TEXT NOT NULL,
    id TEXT NOT NULL,
    version INTEGER NOT NULL CHECK (version >= 1),
    body TEXT NOT NULL,
    ops TEXT,
    hash TEXT NOT NULL,
    author TEXT NOT NULL,
    cause TEXT,
    at TEXT NOT NULL,
    PRIMARY KEY (kind, id, version)
);
CREATE INDEX document_version_at ON document_version (at);
CREATE TABLE document_pin (
    kind TEXT NOT NULL,
    id TEXT NOT NULL,
    version INTEGER NOT NULL,
    label TEXT CHECK (label IS NULL OR length(label) <= 60),
    pinned_by TEXT NOT NULL,
    at TEXT NOT NULL,
    PRIMARY KEY (kind, id, version)
);
