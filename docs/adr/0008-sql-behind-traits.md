# 0008 — SQL behind repository traits · two-way

**Decision.** SQLite (WAL) for a long time. SQL stays in sqlx, behind repository traits per module; each trait has contract tests that any second implementation must pass. No query builder (sea-query) for now.
**Why.** Postgres stays possible as a second trait implementation without paying portability costs today.
