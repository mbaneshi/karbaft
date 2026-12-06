# 0005 — One append-only, hash-chained event log · one-way

**Decision.** Every change is an append-only row: id (v7), time, actor, command, target `(entity_type, entity_id)`, event type, **before and after**, `prev_hash`, `hash` (SHA-256 over the previous hash and the row's canonical JSON). Triggers forbid UPDATE and DELETE. The audit view and module replays read this log.
**Why.** History can't be reconstructed after the fact. A hash chain makes tampering evident (a requirement once government or courts are in scope) and costs almost nothing on day one. A module switched on later can replay past events to build its own state (0009, rule 5).
**Consequences.** One chain per site (per instance). Signatures can be added later. `ground audit verify` checks the chain.
