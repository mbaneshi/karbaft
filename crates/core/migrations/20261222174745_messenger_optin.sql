-- Who may be written to, per messenger and chat (messenger v2, slice F3 of the foreign adapter
-- contracts): when they opted in and how, the time of their last message (which opens a reply
-- window on networks that have one), and whether they withdrew. Chat ids are personal data; the
-- retention sweep deletes a row a year after the person's last message.
CREATE TABLE messenger_optin (
    provider        TEXT NOT NULL,
    chat_id         TEXT NOT NULL,
    user_id         TEXT NOT NULL DEFAULT '',
    opted_in_at     TEXT NOT NULL,
    how             TEXT NOT NULL,
    last_inbound_at TEXT NOT NULL,
    revoked_at      TEXT,
    PRIMARY KEY (provider, chat_id)
);
CREATE INDEX messenger_optin_last_inbound_at ON messenger_optin (last_inbound_at);
