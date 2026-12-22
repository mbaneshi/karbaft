-- Inbound provider events (slice F2a, design 2026-12-22-inbound-event-intake-design.md).
-- One row per accepted event; (provider, event_id) is unique, so a repeat is a duplicate and does no work.
-- `body` holds the raw request body for retries and is emptied by the retention sweep after 7 days;
-- the row itself is kept 30 days so the de-duplication key outlives the replay window and the retry horizon.
CREATE TABLE inbound_event (
    id          TEXT PRIMARY KEY,
    provider    TEXT NOT NULL CHECK (provider <> ''),
    event_id    TEXT NOT NULL CHECK (event_id <> ''),
    received_at TEXT NOT NULL,
    status      TEXT NOT NULL DEFAULT 'new' CHECK (status IN ('new', 'done', 'failed')),
    body        TEXT NOT NULL DEFAULT '',
    UNIQUE (provider, event_id)
);
CREATE INDEX inbound_event_received_at ON inbound_event (received_at);
