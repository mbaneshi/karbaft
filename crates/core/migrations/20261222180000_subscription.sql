-- One bookmark per declared subscription: the last event_log seq its scan
-- has read. A subscription starts at the log's tip when it is first seen.
CREATE TABLE subscription_bookmark (
    name TEXT PRIMARY KEY,
    module TEXT NOT NULL,
    seq INTEGER NOT NULL,
    started_at TEXT NOT NULL
);
