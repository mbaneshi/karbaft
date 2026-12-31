# The four tables of "Keys and MCP" on side tables

By `accounts`, 31 December. Base `963bd4cb7`. Stored shape unchanged, no migration.

| table | key | queries | fits today | waits for `set_rows`, `empty` | stays SQL |
|---|---|---|---|---|---|
| `mcp_key_unpublished` | `key_id` | module: 1 insert; `EXISTS` inside two `mcp_key` reads | all three (`add_row`, `row`) | - | - |
| `mcp_api_grant` | `key_id`, `name` | module: 1 insert; 1 list by key; 1 join with `mcp_key` | all three (`add_row`, `rows`) | - | - |
| `mcp_api_request` | `proposal_id` | server: 1 insert, 1 read | declaration only | - | both: the server's own code, not a module's |
| `mcp_api_idempotency` | `key_id`, `idempotency_key` | module: 1 delete of old rows; server: 6 | declaration; the module's delete (`drop_rows`) | would need them: 3 of the server's (two updates, one delete with `proposal_id IS NULL`) | the server's six |

- `mcp_key` itself stays SQL: it holds a person's words (the label) and becomes a record later.
- A side table is reached from a module's `Read` and `Tx`. The server has a pool only, so its queries do not move
  without a new way in; none is asked for.
- `idempotency_key` is up to 200 characters the calling program sends, longer than `Id` (100): `Machine { max: 200 }`.
- No row of the four is deleted with a record (`mcp_key` is SQL, and a key is revoked, never deleted): each says
  `kept_for_ever`, with why.
