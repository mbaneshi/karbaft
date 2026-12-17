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
