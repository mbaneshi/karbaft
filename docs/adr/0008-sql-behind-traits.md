# 0008 — SQL behind repository traits · two-way

**Decision.** SQLite (WAL) for a long time. SQL stays in sqlx, behind repository traits per module; each trait has contract tests that any second implementation must pass. No query builder (sea-query) for now.
**Why.** Postgres stays possible as a second trait implementation without paying portability costs today.

**Amendment (baseline v1, approved 2026-12-07, FD-1).** In practice SQL lives in the kernel: one generic `EntityStore` plus kernel stores, all sqlx. Modules write no SQL; they persist through the SDK boundary. A repository *trait* is introduced only when a second backend is actually built; until then the store's integration tests are the contract any second implementation must pass. The original "repository traits per module" is withdrawn.
