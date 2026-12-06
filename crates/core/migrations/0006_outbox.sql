-- Transactional outbox: rows are written inside the business transaction
-- (outbox::enqueue) and delivered later by outbox::run_due with backoff.
-- Delivery bookkeeping (attempts, sent, failed) is operational state and is
-- not event-logged (ruling S1-R2).
CREATE TABLE outbox (
    id TEXT PRIMARY KEY,
    channel TEXT NOT NULL,
    recipient TEXT NOT NULL,
    body TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('pending', 'sent', 'failed')),
    attempts INTEGER NOT NULL DEFAULT 0,
    next_at TEXT NOT NULL,
    last_error TEXT,
    created_at TEXT NOT NULL,
    sent_at TEXT
);
CREATE INDEX outbox_due ON outbox (status, next_at);
