-- C4: one row per wallet top-up payment. The state machine only moves
-- created -> redirected -> verified | failed | expired (or created -> failed
-- | expired); `verified` is set at most once, which is what keeps a replayed
-- gateway callback from crediting the wallet twice. `ref` is the idempotent
-- reference handed to the wallet credit.
CREATE TABLE payment_intent (
    id TEXT PRIMARY KEY,
    at TEXT NOT NULL,
    amount_rial INTEGER NOT NULL CHECK (amount_rial > 0),
    ref TEXT NOT NULL UNIQUE,
    provider TEXT NOT NULL,
    track_id TEXT,
    state TEXT NOT NULL
        CHECK (state IN ('created', 'redirected', 'verified', 'failed', 'expired')),
    verified_at TEXT,
    ref_number TEXT,
    card_mask TEXT
);
CREATE UNIQUE INDEX payment_intent_track ON payment_intent (provider, track_id)
    WHERE track_id IS NOT NULL;
CREATE INDEX payment_intent_open ON payment_intent (state, at);
