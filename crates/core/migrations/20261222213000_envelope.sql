-- The envelope spine (#575): what enters or leaves a business's space, with
-- its origin, trust and sensitivity fixed at the door. Payload bytes of a
-- file stay in storage_object; these tables hold labels and short payloads.
CREATE TABLE envelope (
    id TEXT PRIMARY KEY,
    direction TEXT NOT NULL CHECK (direction IN ('in', 'out')),
    type TEXT NOT NULL,
    type_version INTEGER NOT NULL,
    source TEXT NOT NULL,
    dedupe_key TEXT,
    principal_kind TEXT NOT NULL
        CHECK (principal_kind IN ('person', 'channel', 'agent_run', 'system')),
    principal_id TEXT NOT NULL,
    occurred_at TEXT NOT NULL,
    received_at TEXT NOT NULL,
    subject TEXT,
    trust TEXT NOT NULL CHECK (trust IN ('external', 'agent', 'verified', 'internal')),
    sensitivity TEXT NOT NULL CHECK (sensitivity IN
        ('public', 'business', 'personal', 'financial', 'location', 'medical')),
    retention_until TEXT,
    visibility TEXT NOT NULL CHECK (visibility IN ('public', 'staff', 'owner')),
    consent_ref TEXT,
    licence TEXT,
    payload_kind TEXT NOT NULL CHECK (payload_kind IN ('inline', 'blob', 'stream')),
    inline TEXT,
    blob_id TEXT,
    content_hash TEXT,
    mime TEXT,
    size INTEGER,
    caused_by TEXT REFERENCES envelope (id),
    run_id TEXT,
    state TEXT NOT NULL CHECK (state IN ('received', 'quarantined', 'admitted', 'understood',
        'proposed', 'approved', 'delivered', 'failed', 'expired', 'tombstoned'))
);
CREATE UNIQUE INDEX envelope_dedupe ON envelope (source, dedupe_key)
    WHERE dedupe_key IS NOT NULL;
CREATE INDEX envelope_state ON envelope (state, received_at);

-- What a processor derived from an envelope. It carries the envelope's own
-- labels and is live only once a person accepted it.
CREATE TABLE envelope_artifact (
    id TEXT PRIMARY KEY,
    envelope_id TEXT NOT NULL REFERENCES envelope (id),
    kind TEXT NOT NULL
        CHECK (kind IN ('text', 'transcript', 'ocr', 'caption', 'fields', 'summary')),
    processor TEXT NOT NULL,
    processor_version TEXT NOT NULL,
    model TEXT,
    language TEXT,
    confidence REAL NOT NULL,
    content TEXT,
    content_hash TEXT NOT NULL,
    sensitivity TEXT NOT NULL,
    retention_until TEXT,
    status TEXT NOT NULL CHECK (status IN ('proposed', 'accepted', 'rejected', 'superseded')),
    created_by TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX envelope_artifact_of ON envelope_artifact (envelope_id, kind, processor);

CREATE TABLE envelope_link (
    from_id TEXT NOT NULL REFERENCES envelope (id),
    to_id TEXT NOT NULL REFERENCES envelope (id),
    relation TEXT NOT NULL CHECK (relation IN ('derived_from', 'reply_to', 'evidence_for')),
    created_at TEXT NOT NULL,
    PRIMARY KEY (from_id, to_id, relation)
);

-- An outbox row that delivers an outbound envelope names it; the row's
-- status is that envelope's delivery state.
ALTER TABLE outbox ADD COLUMN envelope_id TEXT;
CREATE INDEX outbox_envelope ON outbox (envelope_id) WHERE envelope_id IS NOT NULL;
