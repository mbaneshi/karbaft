-- Phase S2: the agent. Every write an agent asks for is queued as a
-- changeset that a person previews and approves (or rejects).
-- `ops` is a JSON array of {command, input}; `base` is the JSON object
-- {page_id: version} the ops were simulated against; `result` is set when
-- the changeset is decided.
CREATE TABLE changeset (
    id TEXT PRIMARY KEY,
    status TEXT NOT NULL CHECK (status IN ('proposed', 'applied', 'rejected', 'partial')),
    summary TEXT NOT NULL,
    ops TEXT NOT NULL,
    base TEXT NOT NULL,
    proposed_by TEXT NOT NULL,
    conversation_id TEXT,
    created_at TEXT NOT NULL,
    decided_at TEXT,
    decided_by TEXT,
    result TEXT
);
CREATE INDEX changeset_status ON changeset (status, created_at);

-- Chat history of the agent panel (Task 6). Owner data, deletable: it is
-- deliberately not event-logged (ruling S2-R4). `content` is a JSON Message.
-- `owner` is the sub of the person whose agent holds the conversation; only
-- they may read or continue it.
CREATE TABLE agent_message (
    conversation_id TEXT NOT NULL,
    owner TEXT NOT NULL,
    seq INTEGER NOT NULL,
    role TEXT NOT NULL,
    content TEXT NOT NULL,
    at TEXT NOT NULL,
    PRIMARY KEY (conversation_id, seq)
);
