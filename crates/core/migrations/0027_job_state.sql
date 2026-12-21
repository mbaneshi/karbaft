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
    paused           INTEGER NOT NULL DEFAULT 0 CHECK (paused IN (0, 1))
);
