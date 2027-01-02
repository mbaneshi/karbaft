-- Every table of the kernel, in the shape it has. One file until the lock: see README.md beside it.
-- Times are UTC ISO-8601 text as `clock::to_db` writes them (`2026-11-01T08:00:00.000Z`). IDs are UUIDv7 text.

-- ---------------------------------------------------------------------------
-- People of the dashboard, their roles and how they sign in
-- ---------------------------------------------------------------------------

-- `kind`: a person or an AI agent. `phone`: one verified mobile (normalized
-- 09xxxxxxxxx), unique on the site; it is set only after a code sent to it is
-- typed back, or by the host CLI. It is personal data (K6): events carry its
-- last 3 digits only. `active`: a colleague can be switched off and on.
CREATE TABLE users (
    id            TEXT PRIMARY KEY,
    username      TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    created_at    TEXT NOT NULL,
    kind          TEXT NOT NULL DEFAULT 'human' CHECK (kind IN ('human', 'agent')),
    phone         TEXT,
    active        INTEGER NOT NULL DEFAULT 1
);
CREATE UNIQUE INDEX users_phone ON users(phone) WHERE phone IS NOT NULL;

CREATE TABLE roles (
    id    TEXT PRIMARY KEY,
    name  TEXT NOT NULL UNIQUE,
    perms TEXT NOT NULL -- JSON array of "collection:action"
);

CREATE TABLE user_roles (
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_id TEXT NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, role_id)
);

CREATE TABLE sessions (
    token_hash TEXT PRIMARY KEY,
    user_id    TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL
);

-- At most one live code per purpose and phone: `sign_in` (a code to sign
-- in as `user_id`) or `verify` (`user_id` proves they hold this phone).
-- Only a hash of the code is kept; a row goes on success, on too many
-- wrong tries, and in the sweep once expired.
CREATE TABLE user_code (
    purpose    TEXT NOT NULL CHECK (purpose IN ('sign_in', 'verify')),
    phone      TEXT NOT NULL,
    user_id    TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    code_hash  TEXT NOT NULL,
    sent_at    TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    attempts   INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (purpose, phone)
);
CREATE INDEX user_code_expires ON user_code(expires_at);

-- One-time owner setup links (#201): a new site's owner sets a first
-- password with a token sent once. Only the token's SHA-256 is stored; a
-- link works once and is removed when used or found expired.
CREATE TABLE setup_link (
    token_hash TEXT PRIMARY KEY,
    user_id    TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at TEXT NOT NULL
);

-- Chat link: a signed-in user gets a short one-time code; an external chat
-- client redeems it with an opaque `external_ref` and receives a bearer
-- token. Only hashes are stored (same SHA-256 hex as session tokens), never
-- the code or the token.
--
-- `chat_link_code`: one outstanding code per user (issuing deletes the
-- earlier unused one); 10 minutes, single use.
CREATE TABLE chat_link_code (
    code_hash  TEXT PRIMARY KEY,
    user_id    TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at TEXT NOT NULL,
    used_at    TEXT
);
CREATE INDEX chat_link_code_user ON chat_link_code (user_id);

-- `chat_link`: 30 days, no renewal. At most one active (unrevoked) link per
-- user and per `external_ref`; a new redeem revokes the old one.
CREATE TABLE chat_link (
    id           TEXT PRIMARY KEY,
    user_id      TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    external_ref TEXT NOT NULL,
    token_hash   TEXT NOT NULL UNIQUE,
    created_at   TEXT NOT NULL,
    expires_at   TEXT NOT NULL,
    revoked_at   TEXT,
    last_used_at TEXT
);
CREATE UNIQUE INDEX chat_link_active_user ON chat_link (user_id) WHERE revoked_at IS NULL;
CREATE UNIQUE INDEX chat_link_active_ref ON chat_link (external_ref) WHERE revoked_at IS NULL;

-- One-time codes that link the owner's Bale chat to the platform bot. A new
-- code replaces all earlier ones; a code is live while unused and unexpired.
CREATE TABLE notify_link_codes (
    code TEXT PRIMARY KEY,
    expires_at TEXT NOT NULL,
    used_at TEXT,
    misses INTEGER NOT NULL DEFAULT 0
);

-- The role every site has. The others are made from `roles.json`.
INSERT INTO roles (id, name, perms) VALUES ('00000000-0000-7000-8000-000000000001', 'admin', '["*:*"]');

-- ---------------------------------------------------------------------------
-- End users: a site's own members, signed in with an SMS code (#91)
-- ---------------------------------------------------------------------------

-- Not operators: nothing here joins `users`, `roles` or `sessions`, so an end
-- user can never reach the dashboard or the admin API.
--
-- `end_user.id` is the opaque "subject" other capabilities key by
-- (`subject_id TEXT`, no foreign key). The phone is personal data (K6): it
-- never enters the event log, logs or audit values. Accounts are erased on
-- request and after 365 days without a sign-in (retention sweep).
CREATE TABLE end_user (
    id           TEXT PRIMARY KEY,
    phone        TEXT NOT NULL UNIQUE, -- normalized 09xxxxxxxxx
    created_at   TEXT NOT NULL,
    last_seen_at TEXT NOT NULL
);
CREATE INDEX end_user_last_seen ON end_user(last_seen_at);

-- End-user sessions: a separate table and cookie from the admin `sessions`.
CREATE TABLE end_user_session (
    token_hash  TEXT PRIMARY KEY,
    end_user_id TEXT NOT NULL REFERENCES end_user(id) ON DELETE CASCADE,
    created_at  TEXT NOT NULL,
    expires_at  TEXT NOT NULL
);
CREATE INDEX end_user_session_user ON end_user_session(end_user_id);
CREATE INDEX end_user_session_expires ON end_user_session(expires_at);

-- At most one live sign-in code per phone. Only a hash of the code is kept;
-- rows go on success, on too many wrong tries, and in the sweep once expired.
CREATE TABLE end_user_code (
    phone      TEXT PRIMARY KEY,
    code_hash  TEXT NOT NULL,
    sent_at    TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    attempts   INTEGER NOT NULL DEFAULT 0
);

-- ---------------------------------------------------------------------------
-- The event log, and the site's settings with their history
-- ---------------------------------------------------------------------------

-- One append-only, hash-chained event log (ADR 0005). `changed`: JSON array of
-- the top-level field names an event changed (names only, never values).
-- `cause`: why it happened when it was not the actor's own initiative, e.g.
-- `changeset:<id>`. Both join the row's hash only when non-null.
CREATE TABLE event_log (
    seq         INTEGER PRIMARY KEY,
    id          TEXT NOT NULL UNIQUE,
    at          TEXT NOT NULL,
    actor       TEXT,
    actor_kind  TEXT,
    command     TEXT,
    entity_type TEXT NOT NULL,
    entity_id   TEXT NOT NULL,
    event       TEXT NOT NULL,
    before      TEXT,
    after       TEXT,
    prev_hash   TEXT NOT NULL,
    hash        TEXT NOT NULL UNIQUE,
    changed     TEXT,
    cause       TEXT
);
CREATE INDEX event_log_entity ON event_log(entity_type, entity_id, seq);
CREATE INDEX event_log_cause ON event_log (cause) WHERE cause IS NOT NULL;
CREATE TRIGGER event_log_no_update BEFORE UPDATE ON event_log
BEGIN SELECT RAISE(ABORT, 'append-only'); END;
CREATE TRIGGER event_log_no_delete BEFORE DELETE ON event_log
BEGIN SELECT RAISE(ABORT, 'append-only'); END;

CREATE VIEW audit_view AS
    SELECT id, at, actor, event AS action, entity_type AS entity, entity_id FROM event_log;

-- Nothing writes to it: the event log took its place.
CREATE TABLE audit (
    id        TEXT PRIMARY KEY,
    actor     TEXT,
    action    TEXT NOT NULL,
    entity    TEXT NOT NULL,
    entity_id TEXT,
    at        TEXT NOT NULL,
    detail    TEXT
);
CREATE INDEX audit_at ON audit(at);

CREATE TABLE settings (
    "group"    TEXT PRIMARY KEY,
    value      TEXT NOT NULL,
    version    INTEGER NOT NULL,
    updated_by TEXT,
    updated_at TEXT
);

CREATE TABLE revisions (
    id        TEXT PRIMARY KEY,
    entity    TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    version   INTEGER NOT NULL,
    value     TEXT NOT NULL,
    author    TEXT,
    at        TEXT NOT NULL
);
CREATE TRIGGER revisions_no_update BEFORE UPDATE ON revisions
BEGIN SELECT RAISE(ABORT, 'append-only'); END;
CREATE TRIGGER revisions_no_delete BEFORE DELETE ON revisions
BEGIN SELECT RAISE(ABORT, 'append-only'); END;

-- ---------------------------------------------------------------------------
-- Modules, and what the site is entitled to
-- ---------------------------------------------------------------------------

CREATE TABLE site_modules (
    module TEXT PRIMARY KEY,
    enabled INTEGER NOT NULL,
    reason TEXT,
    updated_at TEXT NOT NULL
);

-- A feature is entitled while one of its rows has started, has not ended and
-- is not revoked. `alerted_at`: the owner was told it is ending. `ended_at`:
-- seen past its end, so it never counts again.
CREATE TABLE site_entitlement (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    feature    TEXT NOT NULL,
    source     TEXT NOT NULL CHECK (source IN ('plan', 'purchase', 'trial', 'grant')),
    ref        TEXT NOT NULL,
    starts_at  TEXT NOT NULL,
    expires_at TEXT,
    revoked_at TEXT,
    ended_at   TEXT,
    alerted_at TEXT,
    note       TEXT
);
CREATE INDEX site_entitlement_feature ON site_entitlement (feature);

-- Which row each pack seed key made or found (`karb pack apply`). A key
-- seen once is never seeded again: an owner's edit is kept, and a row the
-- owner deleted is not brought back. Ids and keys only, never row data.
CREATE TABLE pack_seed (
    pack_id TEXT NOT NULL,
    key TEXT NOT NULL,
    entity_type TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    PRIMARY KEY (pack_id, key)
);

-- ---------------------------------------------------------------------------
-- The site's pages and posts, their versions and translations
-- ---------------------------------------------------------------------------

-- These two are made before any module is registered, with the DDL the entity
-- engine uses (its CREATE TABLE IF NOT EXISTS then no-ops), so that their slugs
-- are unique. Index names follow `<table>_<field>_uq`, which the entity store
-- maps to a `<field>.taken` validation error.
CREATE TABLE site_page (
    id TEXT PRIMARY KEY, data TEXT NOT NULL, version INTEGER NOT NULL,
    search_key TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL,
    created_by TEXT, updated_by TEXT);
CREATE TABLE site_post (
    id TEXT PRIMARY KEY, data TEXT NOT NULL, version INTEGER NOT NULL,
    search_key TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL,
    created_by TEXT, updated_by TEXT);
CREATE UNIQUE INDEX site_page_slug_uq ON site_page (json_extract(data, '$.slug'));
CREATE UNIQUE INDEX site_post_slug_uq ON site_post (json_extract(data, '$.slug'));

-- Versioned documents (#725). One row per version, beside the owner's row (a
-- page, the theme), which stays the head. `head` equals the owner's own version
-- counter. Deleting is allowed: retention prunes old versions and deleting the
-- owner erases its history.
CREATE TABLE document (
    kind TEXT NOT NULL,
    id TEXT NOT NULL,
    head INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    PRIMARY KEY (kind, id)
);
CREATE TABLE document_version (
    kind TEXT NOT NULL,
    id TEXT NOT NULL,
    version INTEGER NOT NULL CHECK (version >= 1),
    body TEXT NOT NULL,
    ops TEXT,
    hash TEXT NOT NULL,
    author TEXT NOT NULL,
    cause TEXT,
    at TEXT NOT NULL,
    PRIMARY KEY (kind, id, version)
);
CREATE INDEX document_version_at ON document_version (at);
CREATE TABLE document_pin (
    kind TEXT NOT NULL,
    id TEXT NOT NULL,
    version INTEGER NOT NULL,
    label TEXT CHECK (label IS NULL OR length(label) <= 60),
    pinned_by TEXT NOT NULL,
    at TEXT NOT NULL,
    PRIMARY KEY (kind, id, version)
);

-- The language a record's text was saved in, when it differs from the site's
-- base language (ADR 0027): a visitor's submission from a page in another
-- language. Later edits of the record save its text by this language. A
-- record in the base language has no row.
CREATE TABLE record_language (
    target_id TEXT PRIMARY KEY,
    lang      TEXT NOT NULL
);

-- Translations kept beside the record they translate (ADR 0028, slice 2a).
-- `data` is a JSON object: field path -> {text, source_hash}.
CREATE TABLE translation (
    target_type TEXT NOT NULL,
    target_id   TEXT NOT NULL,
    lang        TEXT NOT NULL,
    data        TEXT NOT NULL,
    published   INTEGER NOT NULL DEFAULT 0,
    updated_at  TEXT NOT NULL,
    updated_by  TEXT NOT NULL,
    PRIMARY KEY (target_type, target_id, lang)
);

-- ---------------------------------------------------------------------------
-- What waits for a person's yes, and the assistant
-- ---------------------------------------------------------------------------

-- Every write an agent asks for is queued as a changeset that a person
-- previews and approves (or rejects).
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

CREATE TABLE proposal (
    id TEXT PRIMARY KEY,
    origin TEXT NOT NULL,
    key TEXT NOT NULL,
    command TEXT NOT NULL,
    input TEXT,
    content_hash TEXT NOT NULL,
    summary TEXT,
    provenance TEXT NOT NULL CHECK (provenance IN ('trusted', 'internal', 'untrusted')),
    effect_key TEXT NOT NULL,
    proposed_by TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'approved', 'rejected', 'expired')),
    result TEXT,
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    decided_at TEXT,
    decided_by TEXT
);
CREATE INDEX proposal_status ON proposal (status, created_at);
CREATE UNIQUE INDEX proposal_pending_key ON proposal (origin, key, content_hash) WHERE status = 'pending';

-- Chat history of the agent panel. Owner data, deletable: it is deliberately
-- not event-logged (ruling S2-R4). `content` is a JSON Message. `owner` is the
-- sub of the person whose agent holds the conversation; only they may read or
-- continue it. `view`: the view an assistant's reply carries, a JSON view tree
-- as the kernel checked it. It holds types, words, binds and paths, never a
-- value read from the business's data. NULL: text alone. It goes with its
-- message.
CREATE TABLE agent_message (
    conversation_id TEXT NOT NULL,
    owner TEXT NOT NULL,
    seq INTEGER NOT NULL,
    role TEXT NOT NULL,
    content TEXT NOT NULL,
    at TEXT NOT NULL,
    view TEXT,
    PRIMARY KEY (conversation_id, seq)
);

-- One row per model call. Numbers and names only, never prompt or reply text
-- (that stays in `agent_message`, 90-day retention). Append-only like
-- `ledger_entry`, with one exception: rows older than 400 days may be deleted,
-- which is what the retention sweep does. The cutoff is built in the shape of
-- `at`; comparing with `datetime('now')` would mis-order the `T` against a
-- space. `images`: how many pictures the call sent.
CREATE TABLE ai_invocation (
    id                   INTEGER PRIMARY KEY AUTOINCREMENT,
    at                   TEXT NOT NULL,
    turn_ref             TEXT NOT NULL,
    call_index           INTEGER NOT NULL,
    conversation_id      TEXT NOT NULL,
    actor_sub            TEXT NOT NULL,
    agent_sub            TEXT NOT NULL,
    provider             TEXT,
    model                TEXT,
    prompt_tokens        INTEGER,
    completion_tokens    INTEGER,
    cached_tokens        INTEGER,
    reasoning_tokens     INTEGER,
    estimated_cost_rial  INTEGER,
    actual_cost_rial     INTEGER,
    list_price_rial      INTEGER NOT NULL,
    customer_charge_rial INTEGER NOT NULL,
    currency             TEXT NOT NULL DEFAULT 'IRR',
    latency_ms           INTEGER,
    status               TEXT NOT NULL CHECK (status IN ('ok', 'error')),
    error_category       TEXT,
    tool_call_names      TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(tool_call_names)),
    images               INTEGER NOT NULL DEFAULT 0,
    UNIQUE (turn_ref, call_index)
);
CREATE INDEX ai_invocation_at ON ai_invocation (at);
CREATE INDEX ai_invocation_actor ON ai_invocation (actor_sub, at);
CREATE TRIGGER ai_invocation_no_update BEFORE UPDATE ON ai_invocation
BEGIN
    SELECT RAISE(ABORT, 'ai_invocation is append-only');
END;
CREATE TRIGGER ai_invocation_no_delete BEFORE DELETE ON ai_invocation
WHEN OLD.at >= strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-400 days')
BEGIN
    SELECT RAISE(ABORT, 'ai_invocation is append-only');
END;

-- Replay record for a bot turn, keyed "{owner_sub}:{turn_ref}" so a ref
-- replayed by another user finds nothing. `running` is deleted by the turn
-- itself on failure; `done` points at the stored reply. Swept at 90 days
-- with `agent_message`.
CREATE TABLE bot_turn (
    key             TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL,
    state           TEXT NOT NULL CHECK (state IN ('running', 'done')),
    reply_seq       INTEGER,
    changeset_id    TEXT,
    at              TEXT NOT NULL
);
CREATE INDEX bot_turn_at ON bot_turn (at);

-- ---------------------------------------------------------------------------
-- What goes out, what comes in, and what runs by the clock
-- ---------------------------------------------------------------------------

-- Transactional outbox: rows are written inside the business transaction
-- (outbox::enqueue) and delivered later by outbox::run_due with backoff.
-- Delivery bookkeeping (attempts, sent, failed) is operational state and is
-- not event-logged (ruling S1-R2).
--
-- `status` says whether a provider took the message. `delivery` says whether
-- it reached the phone, and stays NULL for a message nobody can ask about: a
-- Bale message, a provider that cannot tell. `provider_code`: the provider's
-- own word for the state, as it gave it.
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
    sent_at TEXT,
    provider TEXT,
    provider_id TEXT,
    provider_code TEXT,
    delivery TEXT
        CHECK (delivery IN ('awaiting', 'delivered', 'undelivered', 'unknown')),
    delivery_asked_at TEXT
);
CREATE INDEX outbox_due ON outbox (status, next_at);
CREATE INDEX outbox_provider_id ON outbox (provider, provider_id);
CREATE INDEX outbox_delivery ON outbox (delivery, sent_at) WHERE delivery IS NOT NULL;

-- Inbound provider events. One row per accepted event; (provider, account, event_id)
-- is unique, so a repeat is a duplicate and does no work. `body` holds the raw request
-- body for retries and is emptied by the retention sweep after 7 days; the row itself is
-- kept 30 days so the de-duplication key outlives the replay window and the retry horizon.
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

-- One bookmark per declared subscription: the last event_log seq its scan
-- has read. A subscription starts at the log's tip when it is first seen.
CREATE TABLE subscription_bookmark (
    name TEXT PRIMARY KEY,
    module TEXT NOT NULL,
    seq INTEGER NOT NULL,
    started_at TEXT NOT NULL
);

CREATE TABLE job_state (
    name             TEXT PRIMARY KEY,
    module           TEXT NOT NULL,
    command          TEXT NOT NULL,
    every_secs       INTEGER NOT NULL CHECK (every_secs >= 1),
    next_due_at      TEXT NOT NULL,
    last_started_at  TEXT,
    last_finished_at TEXT,
    last_outcome     TEXT,
    failures         INTEGER NOT NULL DEFAULT 0 CHECK (failures >= 0),
    paused           INTEGER NOT NULL DEFAULT 0 CHECK (paused IN (0, 1)),
    lane             TEXT NOT NULL DEFAULT 'default' CHECK (lane IN ('default','network','heavy'))
);

CREATE TABLE job_once (
    id TEXT PRIMARY KEY,
    module TEXT NOT NULL,
    key TEXT NOT NULL,
    command TEXT NOT NULL,
    input TEXT NOT NULL,
    perms TEXT NOT NULL,                 -- JSON array
    lane TEXT NOT NULL CHECK (lane IN ('default','network','heavy')),
    status TEXT NOT NULL CHECK (status IN ('pending','running','done','failed','cancelled')),
    run_at TEXT NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 0,
    max_attempts INTEGER NOT NULL CHECK (max_attempts BETWEEN 1 AND 5),
    lease_until TEXT,
    stop_requested INTEGER NOT NULL DEFAULT 0 CHECK (stop_requested IN (0, 1)),
    progress TEXT,                       -- JSON {done, total, step}
    last_outcome TEXT,
    created_at TEXT NOT NULL,
    finished_at TEXT
);
CREATE INDEX job_once_due ON job_once (lane, status, run_at);
CREATE UNIQUE INDEX job_once_live_key ON job_once (module, key) WHERE status IN ('pending','running');

-- /readyz proves the database takes writes by updating this one row.
CREATE TABLE heartbeat (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    at TEXT NOT NULL
);

-- The newest backup this site took (one row), so the running server can show
-- its age on the dashboard overview without reading the backup folder,
-- which the service sandbox does not expose. Time only, never a path.
CREATE TABLE backup_mark (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    at TEXT NOT NULL
);

-- ---------------------------------------------------------------------------
-- The site's wallet and payments
-- ---------------------------------------------------------------------------

-- The site's prepaid wallet and its metering ledger (#59). Money is integer
-- rials (K11). One site is one business, so there is at most one wallet row.
-- No wallet row means free mode: usage is recorded at a price of 0 and never
-- blocked.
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

-- The operator's price list, not the business owner's: set only by
-- `karb wallet prices set`, never through /v1 or the dashboard. A
-- `[wallet.prices]` table in the site config file takes precedence.
CREATE TABLE wallet_price_list (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    value      TEXT NOT NULL,
    version    INTEGER NOT NULL,
    updated_by TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- One row per payment. The state machine only moves created -> redirected ->
-- verified | failed | expired (or created -> failed | expired); `verified` is
-- set at most once, which is what keeps a replayed gateway callback from
-- crediting twice. `ref` is the idempotent reference handed to the wallet
-- credit. `purpose`: a business wallet top-up, or an end user's plan purchase.
-- `amount_rial` holds minor units of `currency`.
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
    card_mask TEXT,
    purpose TEXT NOT NULL DEFAULT 'topup'
        CHECK (purpose IN ('topup', 'purchase')),
    currency TEXT NOT NULL DEFAULT 'IRR'
        CHECK (currency IN ('IRR', 'AED', 'USD', 'EUR'))
);
CREATE UNIQUE INDEX payment_intent_track ON payment_intent (provider, track_id)
    WHERE track_id IS NOT NULL;
CREATE INDEX payment_intent_open ON payment_intent (state, at);

-- ---------------------------------------------------------------------------
-- Plans a site sells to its own end users (#92)
-- ---------------------------------------------------------------------------

-- End users are opaque `subject_id`s (issued by end-user sign-in, #91): no
-- foreign key, no user table here. Money is integer rials (K11).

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

-- ---------------------------------------------------------------------------
-- Files (#90)
-- ---------------------------------------------------------------------------

-- Bytes live in a blob store (local disk or an S3-compatible bucket); these
-- tables hold what the kernel knows about them. Owners are an opaque
-- `subject_id` (the end-user id issued elsewhere, or `site` for the site's own
-- media), deliberately with no foreign key.
CREATE TABLE storage_object (
    id             TEXT PRIMARY KEY,
    subject_id     TEXT NOT NULL,
    -- `file`: a private file, downloaded only by its owner or a share link.
    -- `media`: an image for the public site, served as variants.
    kind           TEXT NOT NULL CHECK (kind IN ('file', 'media')),
    blob_key       TEXT NOT NULL UNIQUE,
    filename       TEXT NOT NULL,
    content_type   TEXT NOT NULL,
    -- Reserved against the quota while uploading; an upper bound on the size.
    declared_bytes INTEGER NOT NULL CHECK (declared_bytes >= 0),
    size_bytes     INTEGER CHECK (size_bytes IS NULL OR size_bytes >= 0),
    state          TEXT NOT NULL CHECK (state IN ('uploading', 'ready', 'deleted')),
    upload_id      TEXT,
    part_size      INTEGER NOT NULL DEFAULT 0,
    hold_id        INTEGER,
    created_at     TEXT NOT NULL,
    completed_at   TEXT,
    -- Removed by the sweep after this instant (NULL: kept until deleted).
    expires_at     TEXT,
    deleted_at     TEXT
);
CREATE INDEX storage_object_subject ON storage_object (subject_id, state);
CREATE INDEX storage_object_sweep ON storage_object (state, expires_at);

-- A per-subject override of the configured default quota.
CREATE TABLE storage_quota (
    subject_id TEXT PRIMARY KEY,
    max_bytes  INTEGER NOT NULL CHECK (max_bytes >= 0),
    updated_at TEXT NOT NULL
);

-- A public link to one object. Only the SHA-256 of the token is stored.
CREATE TABLE storage_share (
    id            TEXT PRIMARY KEY,
    object_id     TEXT NOT NULL REFERENCES storage_object (id),
    token_hash    TEXT NOT NULL UNIQUE,
    created_at    TEXT NOT NULL,
    expires_at    TEXT NOT NULL,
    max_downloads INTEGER CHECK (max_downloads IS NULL OR max_downloads > 0),
    downloads     INTEGER NOT NULL DEFAULT 0 CHECK (downloads >= 0),
    revoked_at    TEXT
);
CREATE INDEX storage_share_object ON storage_share (object_id);

-- Derived images of a `media` object (WebP; see storage::media).
CREATE TABLE storage_variant (
    object_id    TEXT NOT NULL REFERENCES storage_object (id),
    name         TEXT NOT NULL,
    blob_key     TEXT NOT NULL UNIQUE,
    width        INTEGER NOT NULL,
    height       INTEGER NOT NULL,
    size_bytes   INTEGER NOT NULL,
    content_type TEXT NOT NULL,
    PRIMARY KEY (object_id, name)
);

-- ---------------------------------------------------------------------------
-- Visits
-- ---------------------------------------------------------------------------

-- Privacy-preserving page-view counts. One row per day (site timezone),
-- path and referrer host; no visitor identifier of any kind is stored.
CREATE TABLE pageview_daily (
    day           TEXT    NOT NULL,
    path          TEXT    NOT NULL,
    referrer_host TEXT    NOT NULL DEFAULT '',
    views         INTEGER NOT NULL,
    PRIMARY KEY (day, path, referrer_host)
) WITHOUT ROWID;

-- Bazdid (visitor analytics v2). No address, user agent or form value is
-- stored anywhere here. `visit_session.key` is HMAC(daily salt, site, address,
-- user agent) with a salt that lives only in memory and changes at local
-- midnight and on restart, so a key cannot be linked across days or
-- recomputed. Session rows are deleted after 30 days by the retention sweep;
-- the `visit_daily*` aggregates stay.

-- One daily visit path: entry, ordered paths (capped), exit, seconds visible.
CREATE TABLE visit_session (
    id          TEXT    PRIMARY KEY,
    key         TEXT    NOT NULL,
    day         TEXT    NOT NULL,
    started_at  TEXT    NOT NULL,
    last_at     TEXT    NOT NULL,
    entry_path  TEXT    NOT NULL,
    exit_path   TEXT    NOT NULL,
    paths       TEXT    NOT NULL, -- JSON array of paths, in order
    views       INTEGER NOT NULL,
    seconds     INTEGER NOT NULL DEFAULT 0,
    device      TEXT    NOT NULL,
    country     TEXT    NOT NULL DEFAULT '',
    province    TEXT    NOT NULL DEFAULT '',
    city        TEXT    NOT NULL DEFAULT '',
    -- 1 once the session's entry, exit and flow are in the aggregates.
    closed      INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX visit_session_last ON visit_session (last_at);
CREATE INDEX visit_session_open ON visit_session (closed) WHERE closed = 0;

-- Per day: distinct daily keys, closed sessions, one-view sessions, and the
-- seconds those sessions were visible.
CREATE TABLE visit_daily (
    day             TEXT    PRIMARY KEY,
    visitors        INTEGER NOT NULL DEFAULT 0,
    sessions        INTEGER NOT NULL DEFAULT 0,
    bounces         INTEGER NOT NULL DEFAULT 0,
    session_seconds INTEGER NOT NULL DEFAULT 0
) WITHOUT ROWID;

-- Per day and path. `seconds`/`timed`: visible seconds reported by the
-- beacon and the number of views that reported them.
CREATE TABLE visit_daily_page (
    day      TEXT    NOT NULL,
    path     TEXT    NOT NULL,
    views    INTEGER NOT NULL DEFAULT 0,
    visitors INTEGER NOT NULL DEFAULT 0,
    seconds  INTEGER NOT NULL DEFAULT 0,
    timed    INTEGER NOT NULL DEFAULT 0,
    entries  INTEGER NOT NULL DEFAULT 0,
    exits    INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (day, path)
) WITHOUT ROWID;

-- Per day and referrer host (empty = direct); internal navigation is not a source.
CREATE TABLE visit_daily_source (
    day      TEXT    NOT NULL,
    host     TEXT    NOT NULL,
    kind     TEXT    NOT NULL,
    views    INTEGER NOT NULL DEFAULT 0,
    visitors INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (day, host)
) WITHOUT ROWID;

-- Per day breakdowns: dim is device, os, browser, screen or time (a
-- histogram bucket of seconds visible).
CREATE TABLE visit_daily_dim (
    day      TEXT    NOT NULL,
    dim      TEXT    NOT NULL,
    key      TEXT    NOT NULL,
    views    INTEGER NOT NULL DEFAULT 0,
    visitors INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (day, dim, key)
) WITHOUT ROWID;

-- Per day and place (country; for Iran also province and city).
CREATE TABLE visit_daily_place (
    day      TEXT    NOT NULL,
    country  TEXT    NOT NULL,
    province TEXT    NOT NULL,
    city     TEXT    NOT NULL,
    views    INTEGER NOT NULL DEFAULT 0,
    visitors INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (day, country, province, city)
) WITHOUT ROWID;

-- Per day, page, kind and target label (never a form value).
CREATE TABLE visit_daily_click (
    day    TEXT    NOT NULL,
    path   TEXT    NOT NULL,
    kind   TEXT    NOT NULL,
    target TEXT    NOT NULL,
    clicks INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (day, path, kind, target)
) WITHOUT ROWID;

-- Per day: counted flows (the first steps of closed sessions, as a JSON array).
CREATE TABLE visit_daily_flow (
    day      TEXT    NOT NULL,
    steps    TEXT    NOT NULL,
    sessions INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (day, steps)
) WITHOUT ROWID;
