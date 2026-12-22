-- What the site is entitled to. A feature is entitled while one of its rows
-- has started, has not ended and is not revoked. `alerted_at`: the owner was
-- told it is ending. `ended_at`: seen past its end, so it never counts again.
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

-- A site that exists keeps what it has: every module that is on (or off only
-- until a service it needs comes back) is granted with no end. A new site has
-- no module rows yet, so it is granted nothing.
INSERT INTO site_entitlement (feature, source, ref, starts_at)
SELECT 'module:' || module, 'grant', 'upgrade', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
FROM site_modules
WHERE enabled = 1 OR reason LIKE 'capability.missing:%';
