-- #92: plans a site sells to its own end users, their purchases and the
-- entitlements a verified payment grants. End users are opaque `subject_id`s
-- (issued by end-user sign-in, #91): no foreign key, no user table here.
-- Money is integer rials (K11).

-- The site's plan catalogue. Plans are never deleted, only archived
-- (`active = 0`), so every purchase keeps a plan to point at. `quotas` is a
-- JSON object of non-negative integers keyed by snake_case names
-- (e.g. `storage_bytes`), read by the capabilities that enforce them.
CREATE TABLE plan (
    id            TEXT PRIMARY KEY,
    slug          TEXT NOT NULL UNIQUE,
    name          TEXT NOT NULL,
    description   TEXT NOT NULL DEFAULT '',
    price_rial    INTEGER NOT NULL CHECK (price_rial > 0),
    duration_days INTEGER NOT NULL CHECK (duration_days BETWEEN 1 AND 3660),
    quotas        TEXT NOT NULL DEFAULT '{}',
    active        INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
    position      INTEGER NOT NULL DEFAULT 0,
    version       INTEGER NOT NULL DEFAULT 1,
    created_at    TEXT NOT NULL,
    updated_at    TEXT NOT NULL
);

-- One row per checkout. The plan's name, price, duration and quotas are
-- copied at checkout, so a later edit of the plan never changes what was
-- bought. Its payment is `intent_id`; it is paid when that intent is
-- verified, and `receipt_no` (the site's receipt sequence) is set in the
-- same transaction. A refund is recorded by hand (`refund_*`), at most once.
-- `einvoice_ref` is left for the national e-invoice (Moodian) adapter.
CREATE TABLE plan_purchase (
    id            TEXT PRIMARY KEY,
    at            TEXT NOT NULL,
    subject_id    TEXT NOT NULL,
    plan_id       TEXT NOT NULL REFERENCES plan (id),
    plan_name     TEXT NOT NULL,
    amount_rial   INTEGER NOT NULL CHECK (amount_rial > 0),
    duration_days INTEGER NOT NULL CHECK (duration_days > 0),
    quotas        TEXT NOT NULL,
    intent_id     TEXT NOT NULL UNIQUE REFERENCES payment_intent (id),
    receipt_no    INTEGER UNIQUE,
    paid_at       TEXT,
    ref_number    TEXT,
    refund_rial   INTEGER CHECK (refund_rial > 0),
    refunded_at   TEXT,
    refund_note   TEXT,
    refunded_by   TEXT,
    einvoice_ref  TEXT,
    CHECK (refund_rial IS NULL OR refund_rial <= amount_rial),
    CHECK ((refund_rial IS NULL) = (refunded_at IS NULL))
);
CREATE INDEX plan_purchase_subject ON plan_purchase (subject_id, at);
CREATE INDEX plan_purchase_at ON plan_purchase (at);

-- What a subject may use, from when to when. One per paid purchase; a
-- refund revokes it. Expiry needs no job: queries compare `expires_at`.
CREATE TABLE entitlement (
    id          TEXT PRIMARY KEY,
    subject_id  TEXT NOT NULL,
    plan_id     TEXT NOT NULL REFERENCES plan (id),
    purchase_id TEXT NOT NULL UNIQUE REFERENCES plan_purchase (id),
    quotas      TEXT NOT NULL,
    starts_at   TEXT NOT NULL,
    expires_at  TEXT NOT NULL,
    revoked_at  TEXT,
    CHECK (starts_at < expires_at)
);
CREATE INDEX entitlement_subject ON entitlement (subject_id, expires_at);

-- A payment intent now serves one of two purposes: a business wallet
-- top-up (every existing row) or an end user's plan purchase.
ALTER TABLE payment_intent ADD COLUMN purpose TEXT NOT NULL DEFAULT 'topup'
    CHECK (purpose IN ('topup', 'purchase'));
