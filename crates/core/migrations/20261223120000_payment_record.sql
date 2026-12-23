-- A payment for a module's own record (spec 2026-12-23-payment-for-a-record):
-- the intent keeps purpose 'purchase' and names the record it pays for. A
-- program without these columns finds no plan purchase for such a row, rolls
-- back and leaves it open.
ALTER TABLE payment_intent ADD COLUMN record_type TEXT;
ALTER TABLE payment_intent ADD COLUMN record_id TEXT;

-- One open attempt per record.
CREATE UNIQUE INDEX payment_intent_record_open ON payment_intent (record_type, record_id)
    WHERE record_type IS NOT NULL AND state IN ('created', 'redirected');
CREATE INDEX payment_intent_record ON payment_intent (record_type, record_id)
    WHERE record_type IS NOT NULL;
