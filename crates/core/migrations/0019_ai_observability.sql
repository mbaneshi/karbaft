-- AI telemetry and the bot replay table.
--
-- `ai_invocation`: one row per model call. Numbers and names only, never
-- prompt or reply text (that stays in `agent_message`, 90-day retention).
-- Append-only like `ledger_entry`, with one exception: rows older than 400
-- days may be deleted, which is what the retention sweep does. `at` is
-- written by `clock::to_db` (`2026-11-01T08:00:00.000Z`), so the cutoff is
-- built in the same shape; comparing with `datetime('now')` would mis-order
-- the `T` against a space.
CREATE TABLE ai_invocation (
    id                   INTEGER PRIMARY KEY AUTOINCREMENT,
    at                   TEXT NOT NULL,
    turn_ref             TEXT NOT NULL,
    call_index           INTEGER NOT NULL,
    conversation_id      TEXT NOT NULL,
    actor_sub            TEXT NOT NULL,
    agent_sub            TEXT NOT NULL,
    provider             TEXT,
    model                TEXT,
    prompt_tokens        INTEGER,
    completion_tokens    INTEGER,
    cached_tokens        INTEGER,
    reasoning_tokens     INTEGER,
    estimated_cost_rial  INTEGER,
    actual_cost_rial     INTEGER,
    list_price_rial      INTEGER NOT NULL,
    customer_charge_rial INTEGER NOT NULL,
    currency             TEXT NOT NULL DEFAULT 'IRR',
    latency_ms           INTEGER,
    status               TEXT NOT NULL CHECK (status IN ('ok', 'error')),
    error_category       TEXT,
    tool_call_names      TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(tool_call_names)),
    UNIQUE (turn_ref, call_index)
);
CREATE INDEX ai_invocation_at ON ai_invocation (at);
CREATE INDEX ai_invocation_actor ON ai_invocation (actor_sub, at);

CREATE TRIGGER ai_invocation_no_update BEFORE UPDATE ON ai_invocation
BEGIN
    SELECT RAISE(ABORT, 'ai_invocation is append-only');
END;
CREATE TRIGGER ai_invocation_no_delete BEFORE DELETE ON ai_invocation
WHEN OLD.at >= strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-400 days')
BEGIN
    SELECT RAISE(ABORT, 'ai_invocation is append-only');
END;

-- Replay record for a bot turn, keyed "{owner_sub}:{turn_ref}" so a ref
-- replayed by another user finds nothing. `running` is deleted by the turn
-- itself on failure; `done` points at the stored reply. Swept at 90 days
-- with `agent_message`.
CREATE TABLE bot_turn (
    key             TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL,
    state           TEXT NOT NULL CHECK (state IN ('running', 'done')),
    reply_seq       INTEGER,
    changeset_id    TEXT,
    at              TEXT NOT NULL
);
CREATE INDEX bot_turn_at ON bot_turn (at);
