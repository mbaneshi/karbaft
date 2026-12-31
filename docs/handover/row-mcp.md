# Row "MCP and keys": F's six doors against the lines

Read, not built or run: `api/mcp.rs` (439), `api/keyed.rs` (818), `api/partial.rs` (196)
and the `mcp` module on `train/b2` `d9f7a3ec9`. Line counts are approximate.

## (a) All 1,453 lines go, but not with six doors alone

The six are right. These are missing:

| # | Missing | Why |
|---|---|---|
| 7 | A body the module reads itself, with the failure | MCP answers a wrong type, bad JSON and too large as 200, `-32700`; keys as 400 `api.body`, after the rate limit and the grant. Today's POST answers 415 or 413 before the module |
| 8 | A 202 with no body | A JSON-RPC notification. `Answer::Data` sends `null` today: F's list counts this as built, it is not |
| 9 | A command's refusal as status and JSON | Keys' refusals are rebuilt from JSON, so their fields are in another order than `Refuse::Command` would send |
| 10 | `offered` gives more than names | type labels, input schema, autonomy, tool names (`command_tools` is not in the sdk), and the one named command, `appointment.find_slots` |
| 11 | The same facts inside a command | `mcp.key.create` refuses a read of a type with no public rule; the server checks it in `api/commands.rs` today, and a command has no `Request` |
| 12 | The build's version | `initialize` says it |

No new name needed: the key's id, label and limits (the module looks the key up again
in `answer`).

Depends on, built elsewhere: `req.limit` (step 5, `claude/limits-b2`, not on `train/b2`).

## (b) Order

| Step | What | First user | Lines gone from the server, about, in all |
|---|---|---|---|
| 0 | The byte test, on today's code | - | 0 |
| 1 | The assistant's door: `partial.rs`, the waiting limits and their lock | both files call it | 230 |
| 2 | `Who::Key`, `req.header`, `Refuse::Said`, module-off, 7, 8, 10, 12, limits; move `mcp.rs` | MCP | 650 |
| 3 | Run to the end; side table forms; 9, 11; move `keyed.rs` | keys | 1,453 |

Steps 2 and 3 should enter `dev` in one release: today one counter of 120 a minute holds a
key at both doors, and between the two there would be two. `keyed.rs` uses parts of
`mcp.rs`, so in between it calls them from the module.

## (c) What must not change, and what proves it

| Callers see | Held today by | Gap |
|---|---|---|
| JSON-RPC answers, tool list | `mcp_door.rs` | meaning, not bytes |
| Keys' answers, proposals, idempotency | `api_keyed.rs` | meaning, not bytes |
| `openapi.json` | `api_contract.rs` | input schemas only |

New, first, then untouched: `tests/key_doors_same.rs`. Every route of the two doors with:
no key, a wrong key, revoked, module off, over the limit, wrong type, bad JSON, too large,
unknown name, published-only, waiting, repeated, reused, in progress, too many waiting,
each proposal state, the whole `openapi.json` and tool list of one fixed key. It records
status, every header name, the values of `content-type`, `www-authenticate`,
`retry-after`, and the body (ids, times and the version replaced).

Stored data stays: both origins, the proposal key `key_id:hash`, the `cause`, four tables.

`api_contract.rs` and `api_keyed.rs` import `API_VERSION`, `surface` and `door_schema`
from the server, and `keyed.rs` holds one unit test: these change their form when the
code moves, not what they ask.

## (d) Who else touches these now

- `claude/mcp-side-tables` (accounts): the module's four tables, `mcp.rs`, the debt
  counts. Should be in before step 2.
- `claude/door-asks`: `Proposals::submit` and `api/commands.rs`. Step 1 calls `submit`.
- Step 5 limits (steward worker 1): the limits of step 2.
- k1's files: also in `address/takes.rs`, where 7 goes.
- contract-crate's signed-in customer: also in `who.rs`.

## Not sure

- Whether side tables can say all six idempotency statements once `set_rows` and `empty`
  exist: the claim also asks "older than a minute" (`lt` is there). Not tried.
- Two key lookups in one call in place of one: not measured.
