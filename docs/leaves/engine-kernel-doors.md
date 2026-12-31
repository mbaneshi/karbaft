# What the engine asks or changes in kernel tables: the functions to add (half a page, for F)

Kernel functions in `karb_core`, not `core::sdk` names; each is still a new
name, so asked first. Lines on dev `f806346b5`, `crates/engine/src/`.

| Where | Today | Proposed |
|---|---|---|
| `assistant/turn.rs` 310 | the changeset filed under a cause | `eventlog::entity_caused(pool, cause, event) -> Option<String>` |
| `journal.rs` 280 | did anything commit under a cause | `eventlog::caused(pool, cause) -> bool` |
| `store/alerts.rs` 13 | was an entity logged since | `eventlog::logged_since(conn, entity, id, since) -> bool` |
| `assistant/turn.rs` 365 | the proposal of an origin and key | `Proposals::filed(origin, key) -> Option<String>` |
| `assistant/turn.rs` 1278 | did this run file anything | `eventlog::caused_under(pool, prefix, event) -> bool`; proposals: `ids_by_key_prefix` is there |
| `assistant/turn.rs` 858 | changesets and their conversation | `Changesets::conversations_of(ids) -> [(id, conversation, at)]`; the engine asks its own runs |
| `assistant/turn.rs` 1201 | what the wallet took for a run | `wallet::charged_under(pool, ref_prefix) -> i64` |
| `retention.rs` 47 | runs not held by a pending proposal or an open changeset | `Proposals::held(conn, origin) -> [key]`, `Changesets::open_conversations(conn) -> [id]` |
| `retention.rs` 93 (write) | delete decided proposals of dropped runs | `Proposals::forget_decided(conn, origin, prefixes) -> u64`, in the sweep's transaction, no event, as today |

`retention.rs` 47 was counted as "needs SQL" on the engine's page; it reads two
kernel tables too. Split in two, the sweep must page its own runs by id, or a
batch of held runs would stop it.

**With the morning brief (step 3, not yet in dev).**

| Where (`brief.rs`) | Proposed |
|---|---|
| drop the day-old briefs (2 writes on the outbox) | `outbox::drop_stale(pool, ids)`: a waiting row is deleted, a failed one loses its text |
| their ids, the day's decision, the notice's hold (event log, joined to the outbox) | `eventlog::of_entity(pool, "brief", since) -> [(id, event, after)]`, `outbox::sent_at(id)` |
| the owners' ids | `auth::admins(pool) -> [id]` |

**Order:** the four `eventlog` reads and `Proposals::filed` (small, no write);
then the wallet and changeset reads; then the sweep; the brief's after step 3
is in.
