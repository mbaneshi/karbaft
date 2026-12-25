-- Colleagues: a dashboard user can be switched off and on. Everyone who
-- exists stays on, with the roles they had.
ALTER TABLE users ADD COLUMN active INTEGER NOT NULL DEFAULT 1;
