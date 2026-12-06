# 0005 — One append-only, hash-chained event log · one-way

**Decision.** Every change is an append-only row: id (v7), time, actor, command, target `(entity_type, entity_id)`, event type, **before and after**, `prev_hash`, `hash` (SHA-256 over the previous hash and the row's canonical JSON). Triggers forbid UPDATE and DELETE. The audit view and module replays read this log.
**Why.** History can't be reconstructed after the fact. A hash chain makes tampering evident (a requirement once government or courts are in scope) and costs almost nothing on day one. A module switched on later can replay past events to build its own state (0009, rule 5).
**Consequences.** One chain per site (per instance). Signatures can be added later. `ground audit verify` checks the chain.

**Threat model.** The chain detects edits, deletions and reordering by anyone who cannot rewrite the whole file. It does **not** detect a full rewrite of the log, or truncation of its tail, by someone with write access to the database file, unless the head (the last `seq` and hash) is anchored somewhere they cannot change. `ground audit verify` prints `ok: <rows> events, head seq <n> hash <hex>` so operators can anchor it (a backup log, a message to themselves). Signing or an HMAC with a key kept outside the DB would close this gap; it is parked (see `PARKING.md`).
