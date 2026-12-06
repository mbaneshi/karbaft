CREATE TABLE site_modules (
    module TEXT PRIMARY KEY,
    enabled INTEGER NOT NULL,
    reason TEXT,
    updated_at TEXT NOT NULL
);
