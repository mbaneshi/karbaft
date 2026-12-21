ALTER TABLE job_state ADD COLUMN lane TEXT NOT NULL DEFAULT 'default' CHECK (lane IN ('default','network','heavy'));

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
