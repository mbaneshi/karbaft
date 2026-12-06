# 0007 — API contract · one-way

**Decision.** The API is versioned under `/v1`, generated from schemas where possible, and is the **only** way the Svelte dashboard talks to the server. Errors are RFC 9457 problem+json with a stable `code` and `type: "/errors/<code>"`, plus `errors` (JSON pointer → message) for validation.
**Why.** Bots, mobile apps and MCP clients connect later without rewrites; clients branch on codes, never on prose.
**Consequences.** Codes are never renamed, only added. Breaking changes go to `/v2` alongside `/v1`.
