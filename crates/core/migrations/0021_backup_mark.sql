-- The newest backup this site took (one row), so the running server can show
-- its age on the dashboard overview without reading the backup folder,
-- which the service sandbox does not expose. Time only, never a path.
CREATE TABLE backup_mark (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    at TEXT NOT NULL
);
