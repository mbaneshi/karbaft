-- C6: privacy-preserving page-view counts. One row per day (site timezone),
-- path and referrer host; no visitor identifier of any kind is stored.
CREATE TABLE pageview_daily (
    day           TEXT    NOT NULL,
    path          TEXT    NOT NULL,
    referrer_host TEXT    NOT NULL DEFAULT '',
    views         INTEGER NOT NULL,
    PRIMARY KEY (day, path, referrer_host)
) WITHOUT ROWID;
