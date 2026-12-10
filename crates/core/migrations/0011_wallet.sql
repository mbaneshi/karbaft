-- C1: the site's prepaid wallet and its metering ledger (issue #59).
-- Money is integer rials (K11). One site is one business, so there is at
-- most one wallet row. No wallet row means free mode: usage is recorded at
-- a price of 0 and never blocked.
CREATE TABLE wallet (
    id           INTEGER PRIMARY KEY CHECK (id = 1),
    balance_rial INTEGER NOT NULL DEFAULT 0 CHECK (balance_rial >= 0),
    held_rial    INTEGER NOT NULL DEFAULT 0 CHECK (held_rial >= 0),
    version      INTEGER NOT NULL DEFAULT 0,
    created_at   TEXT NOT NULL,
    CHECK (held_rial <= balance_rial)
);

-- A reservation taken before paid work and settled after it. `ref` makes
-- taking a hold idempotent. `free` marks a hold taken in free mode (it
-- reserves and charges nothing).
CREATE TABLE wallet_hold (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    at          TEXT NOT NULL,
    amount_rial INTEGER NOT NULL CHECK (amount_rial >= 0),
    capability  TEXT NOT NULL,
    ref         TEXT NOT NULL UNIQUE,
    state       TEXT NOT NULL CHECK (state IN ('open', 'captured', 'released')),
    expires_at  TEXT NOT NULL,
    free        INTEGER NOT NULL DEFAULT 0 CHECK (free IN (0, 1)),
    settled_at  TEXT
);
CREATE INDEX wallet_hold_open ON wallet_hold (state, expires_at);

-- Append-only. `amount_rial` is a magnitude; `kind` gives its direction:
-- topup credits the balance, capture and adjust debit it, hold and release
-- only move money in and out of `held_rial`.
CREATE TABLE ledger_entry (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    at          TEXT NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('topup', 'hold', 'capture', 'release', 'adjust')),
    amount_rial INTEGER NOT NULL CHECK (amount_rial >= 0),
    capability  TEXT,
    provider    TEXT,
    unit        TEXT,
    quantity    REAL,
    ref         TEXT,
    hold_id     INTEGER REFERENCES wallet_hold (id),
    actor       TEXT NOT NULL,
    note        TEXT
);
CREATE UNIQUE INDEX ledger_topup_ref ON ledger_entry (ref) WHERE kind = 'topup';
CREATE INDEX ledger_entry_capability ON ledger_entry (capability, kind);

CREATE TRIGGER ledger_entry_no_update BEFORE UPDATE ON ledger_entry
BEGIN
    SELECT RAISE(ABORT, 'ledger_entry is append-only');
END;
CREATE TRIGGER ledger_entry_no_delete BEFORE DELETE ON ledger_entry
BEGIN
    SELECT RAISE(ABORT, 'ledger_entry is append-only');
END;

-- The operator's price list (Karbaft's, not the business owner's): set only
-- by `ground wallet prices set`, never through /v1 or the dashboard. A
-- `[wallet.prices]` table in the site config file takes precedence.
CREATE TABLE wallet_price_list (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    value      TEXT NOT NULL,
    version    INTEGER NOT NULL,
    updated_by TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
