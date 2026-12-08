-- #90: file storage. Bytes live in a blob store (local disk or an
-- S3-compatible bucket); these tables hold what the kernel knows about them.
-- Owners are an opaque `subject_id` (the end-user id issued elsewhere, or
-- `site` for the site's own media), deliberately with no foreign key.

CREATE TABLE storage_object (
    id             TEXT PRIMARY KEY,
    subject_id     TEXT NOT NULL,
    -- `file`: a private file, downloaded only by its owner or a share link.
    -- `media`: an image for the public site, served as variants.
    kind           TEXT NOT NULL CHECK (kind IN ('file', 'media')),
    blob_key       TEXT NOT NULL UNIQUE,
    filename       TEXT NOT NULL,
    content_type   TEXT NOT NULL,
    -- Reserved against the quota while uploading; an upper bound on the size.
    declared_bytes INTEGER NOT NULL CHECK (declared_bytes >= 0),
    size_bytes     INTEGER CHECK (size_bytes IS NULL OR size_bytes >= 0),
    state          TEXT NOT NULL CHECK (state IN ('uploading', 'ready', 'deleted')),
    upload_id      TEXT,
    part_size      INTEGER NOT NULL DEFAULT 0,
    hold_id        INTEGER,
    created_at     TEXT NOT NULL,
    completed_at   TEXT,
    -- Removed by the sweep after this instant (NULL: kept until deleted).
    expires_at     TEXT,
    deleted_at     TEXT
);
CREATE INDEX storage_object_subject ON storage_object (subject_id, state);
CREATE INDEX storage_object_sweep ON storage_object (state, expires_at);

-- A per-subject override of the configured default quota.
CREATE TABLE storage_quota (
    subject_id TEXT PRIMARY KEY,
    max_bytes  INTEGER NOT NULL CHECK (max_bytes >= 0),
    updated_at TEXT NOT NULL
);

-- A public link to one object. Only the SHA-256 of the token is stored.
CREATE TABLE storage_share (
    id            TEXT PRIMARY KEY,
    object_id     TEXT NOT NULL REFERENCES storage_object (id),
    token_hash    TEXT NOT NULL UNIQUE,
    created_at    TEXT NOT NULL,
    expires_at    TEXT NOT NULL,
    max_downloads INTEGER CHECK (max_downloads IS NULL OR max_downloads > 0),
    downloads     INTEGER NOT NULL DEFAULT 0 CHECK (downloads >= 0),
    revoked_at    TEXT
);
CREATE INDEX storage_share_object ON storage_share (object_id);

-- Derived images of a `media` object (WebP; see storage::media).
CREATE TABLE storage_variant (
    object_id    TEXT NOT NULL REFERENCES storage_object (id),
    name         TEXT NOT NULL,
    blob_key     TEXT NOT NULL UNIQUE,
    width        INTEGER NOT NULL,
    height       INTEGER NOT NULL,
    size_bytes   INTEGER NOT NULL,
    content_type TEXT NOT NULL,
    PRIMARY KEY (object_id, name)
);
