-- What became of a sent message (outbox.rs). `status` stays what it was: it
-- says whether a provider took the message. `delivery` says whether it reached
-- the phone, and stays NULL for a message nobody can ask about: one sent
-- before this, a Bale message, a provider that cannot tell.
ALTER TABLE outbox ADD COLUMN provider TEXT;
ALTER TABLE outbox ADD COLUMN provider_id TEXT;
-- The provider's own word for the state, as it gave it.
ALTER TABLE outbox ADD COLUMN provider_code TEXT;
ALTER TABLE outbox ADD COLUMN delivery TEXT
    CHECK (delivery IN ('awaiting', 'delivered', 'undelivered', 'unknown'));
ALTER TABLE outbox ADD COLUMN delivery_asked_at TEXT;
CREATE INDEX outbox_provider_id ON outbox (provider, provider_id);
CREATE INDEX outbox_delivery ON outbox (delivery, sent_at) WHERE delivery IS NOT NULL;
