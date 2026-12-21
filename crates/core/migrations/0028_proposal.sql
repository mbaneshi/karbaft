CREATE TABLE proposal (
    id TEXT PRIMARY KEY,
    origin TEXT NOT NULL,
    key TEXT NOT NULL,
    command TEXT NOT NULL,
    input TEXT,
    content_hash TEXT NOT NULL,
    summary TEXT,
    provenance TEXT NOT NULL CHECK (provenance IN ('trusted', 'internal', 'untrusted')),
    effect_key TEXT NOT NULL,
    proposed_by TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'approved', 'rejected', 'expired')),
    result TEXT,
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    decided_at TEXT,
    decided_by TEXT
);
CREATE INDEX proposal_status ON proposal (status, created_at);
CREATE UNIQUE INDEX proposal_pending_key ON proposal (origin, key, content_hash) WHERE status = 'pending';
CREATE INDEX event_log_cause ON event_log (cause) WHERE cause IS NOT NULL;
