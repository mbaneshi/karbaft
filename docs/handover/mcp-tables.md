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

## Done, on `train/b2` `d9f7a3ec9`

One commit for each table. The four are declared; `mcp` has six statements on them fewer (raw queries 322 to 317).
The server's own statements stay as they were.

- The key lookup takes the module's read as a future and asks for it only when a key was found, after the other
  statements, so no connection is held beside theirs. The list reads `unpublished` and the commands key by key (at most
  ten active keys).
- One test added for grants, sight and the sweep; it passed on the old code first. Other assertions are unchanged; the
  tests call the lookup through a helper that gives it the read.
- A database made by the old code starts under the new, and `sqlite_master` for `mcp%` is byte for byte the same.
- Runs: core 1375/0; server `mcp*`, `api_*`, `boundary_ratchet` 29/0, `kernel_invariants` 36/0; modules 21/0; workspace
  clippy clean. `kernel_invariants` was killed once for memory in a shared run and passed alone. Not run: the 22 parts.
- Reader: nothing under `crates/core/src` changed, so F2.
