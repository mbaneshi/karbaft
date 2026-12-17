-- The language a record's text was saved in, when it differs from the site's
-- base language (ADR 0027): a visitor's submission from a page in another
-- language. Later edits of the record save its text by this language. A
-- record in the base language has no row. Additive: nothing else reads it.
CREATE TABLE record_language (
    target_id TEXT PRIMARY KEY,
    lang      TEXT NOT NULL
);
