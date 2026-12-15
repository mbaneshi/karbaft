-- Phone-code sign-in for dashboard users (#192). A user may have one
-- verified mobile (normalized 09xxxxxxxxx), unique on the site; it is set
-- only after a code sent to it is typed back, or by the host CLI.
-- The phone is personal data (K6): events carry its last 3 digits only.
ALTER TABLE users ADD COLUMN phone TEXT;
CREATE UNIQUE INDEX users_phone ON users(phone) WHERE phone IS NOT NULL;

-- At most one live code per purpose and phone: `sign_in` (a code to sign
-- in as `user_id`) or `verify` (`user_id` proves they hold this phone).
-- Only a hash of the code is kept; a row goes on success, on too many
-- wrong tries, and in the sweep once expired.
CREATE TABLE user_code (
    purpose    TEXT NOT NULL CHECK (purpose IN ('sign_in', 'verify')),
    phone      TEXT NOT NULL,
    user_id    TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    code_hash  TEXT NOT NULL,
    sent_at    TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    attempts   INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (purpose, phone)
);
CREATE INDEX user_code_expires ON user_code(expires_at);
