-- H0-3: safe event payloads.
-- `changed`: JSON array of the top-level field names an event changed (names
-- only, never values). `cause`: why it happened when it was not the actor's
-- own initiative, e.g. `changeset:<id>`. Both join the row's hash only when
-- non-null, so every row written before this migration verifies unchanged.
ALTER TABLE event_log ADD COLUMN changed TEXT;
ALTER TABLE event_log ADD COLUMN cause TEXT;
