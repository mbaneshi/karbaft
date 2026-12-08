-- End users (#91): a site's own members, signed in with an SMS code. Not
-- operators: nothing here joins `users`, `roles` or `sessions`, so an end
-- user can never reach the dashboard or the admin API.
--
-- `end_user.id` is the opaque "subject" other capabilities key by
-- (`subject_id TEXT`, no foreign key). The phone is personal data (K6): it
-- never enters the event log, logs or audit values. Accounts are erased on
-- request and after 365 days without a sign-in (retention sweep).

CREATE TABLE end_user (
    id           TEXT PRIMARY KEY,
    phone        TEXT NOT NULL UNIQUE, -- normalized 09xxxxxxxxx
    created_at   TEXT NOT NULL,
    last_seen_at TEXT NOT NULL
);

CREATE INDEX end_user_last_seen ON end_user(last_seen_at);

-- End-user sessions: a separate table and cookie from the admin `sessions`.
CREATE TABLE end_user_session (
    token_hash  TEXT PRIMARY KEY,
    end_user_id TEXT NOT NULL REFERENCES end_user(id) ON DELETE CASCADE,
    created_at  TEXT NOT NULL,
    expires_at  TEXT NOT NULL
);

CREATE INDEX end_user_session_user ON end_user_session(end_user_id);
CREATE INDEX end_user_session_expires ON end_user_session(expires_at);

-- At most one live sign-in code per phone. Only a hash of the code is kept;
-- rows go on success, on too many wrong tries, and in the sweep once expired.
CREATE TABLE end_user_code (
    phone      TEXT PRIMARY KEY,
    code_hash  TEXT NOT NULL,
    sent_at    TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    attempts   INTEGER NOT NULL DEFAULT 0
);
