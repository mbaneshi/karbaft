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
