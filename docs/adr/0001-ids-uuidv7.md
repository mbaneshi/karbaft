# 0001 — UUIDv7 for every record id · one-way

**Decision.** Every record id is a UUIDv7 string. No auto-increment integers, ever.
**Why.** Sites get merged, exported, imported and (later) synced offline. Integer ids collide across instances; v7 ids are globally unique and still sort by creation time.
**Consequences.** `IdGen` trait (`UuidV7`), reached through `Ctx`. Human-facing sequence numbers (invoice numbers) are a separate field; see 0011.
