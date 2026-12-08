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
