-- Inbound provider events (slice F2a, design 2026-12-22-inbound-event-intake-design.md).
-- One row per accepted event; (provider, account, event_id) is unique, so a repeat is a duplicate and does no work.
-- `body` holds the raw request body for retries and is emptied by the retention sweep after 7 days;
-- the row itself is kept 30 days so the de-duplication key outlives the replay window and the retry horizon.
CREATE TABLE inbound_event (
    id          TEXT PRIMARY KEY,
    provider    TEXT NOT NULL CHECK (provider <> ''),
    -- Which of the site's accounts at the provider received it (a bot, a page); empty when there is one.
    account     TEXT NOT NULL DEFAULT '' CHECK (length(CAST(account AS BLOB)) <= 128),
    event_id    TEXT NOT NULL CHECK (event_id <> '' AND length(CAST(event_id AS BLOB)) <= 256),
    received_at TEXT NOT NULL,
    status      TEXT NOT NULL DEFAULT 'new' CHECK (status IN ('new', 'done', 'failed')),
    body        TEXT NOT NULL DEFAULT '' CHECK (length(CAST(body AS BLOB)) <= 1048576),
    UNIQUE (provider, account, event_id)
);
CREATE INDEX inbound_event_received_at ON inbound_event (received_at);
