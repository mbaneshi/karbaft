-- One append-only, hash-chained event log (ADR 0005). The old `audit` table
-- stays (migrations are additive) but is deprecated: nothing writes to it.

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
    hash        TEXT NOT NULL UNIQUE
);

CREATE INDEX event_log_entity ON event_log(entity_type, entity_id, seq);

CREATE TRIGGER event_log_no_update BEFORE UPDATE ON event_log
BEGIN SELECT RAISE(ABORT, 'append-only'); END;
CREATE TRIGGER event_log_no_delete BEFORE DELETE ON event_log
BEGIN SELECT RAISE(ABORT, 'append-only'); END;
CREATE TRIGGER revisions_no_update BEFORE UPDATE ON revisions
BEGIN SELECT RAISE(ABORT, 'append-only'); END;
CREATE TRIGGER revisions_no_delete BEFORE DELETE ON revisions
BEGIN SELECT RAISE(ABORT, 'append-only'); END;

CREATE VIEW audit_view AS
    SELECT id, at, actor, event AS action, entity_type AS entity, entity_id FROM event_log;
