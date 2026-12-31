# The raw reads still in booking

By session m2, 31 December 2026, on `claude/appt-count` joined with `claude/crm-booking-4` (`7a160be70`). Outside `src/sql` there were 25 raw statements: 19 reads and 6 writes (`occupancy` 3, `schedule` 3). The writes wait for F's step on hooks.

## Gone now, by `Find`: five reads, none slower where it can be felt

Release build, 20,000 invented bookings, the same row in both:

| Read | Who waits | SQL | `Find` | Plan |
|---|---|---|---|---|
| `approve.rs` the booking to approve, by id | staff | 0.04 ms | 0.08 ms | the key |
| `cancel.rs` the booking of a link | a visitor | 0.04 | 0.05 | the index on the token, by `ge` and `le`; with `eq` it would be a SCAN, 23 ms |
| `cancel.rs` the clinic's phone, by id | a visitor | 0.03 | 0.06 | the key |
| `hold.rs` the booking of a repeated key | a visitor | 0.04 | 0.05 | the index on the key, by `ge` and `le` |
| `hold.rs` the holds of a mobile | a visitor | 23.0 | 23.1 | a SCAN before and after: no index on the mobile |

Order: the holds of a mobile came in the table's order, now the oldest first; all of them expire either way, and there is one at most by the flow's own rule.

## Left: fourteen reads

| Read | Way | Why, or what it waits for |
|---|---|---|
| `messages.rs` a service's or provider's name (`name_of`) | `Find`, by id | its caller `facts` takes the connection, and the server hands one in (`approval_text`): first that call takes a `Read` |
| `messages.rs` a place's zone (`location_tz`) | `Find`: `own::zone_of_place` exists | its last callers are `facts`, the booking's hooks (`schedule`) and `is_eve`; the hooks wait for F's step |
| `browse.rs` one record (`load`) | `Find`, by id | `service_ctx_as` takes the connection; it goes in one step with the three below |
| `browse.rs` records with a filter (`load_where`) | `Find` for all of a type and for one service; the lists of ids (`IN`) into `src/sql` or one `Find` each | **a visitor waits on this page**: measured first (`slots_yardstick`), alone in its set. `block.rs` calls it too, and a page's source gets a `Read` without the module's records |
| `browse.rs` the settings | `Find`: `own::stored_settings` exists | goes with the two above |
| `browse.rs` the taken cells | `src/sql` | `IN` over calendars and an OR. The text is put together for the number of calendars, so it needs a fixed form (`json_each`), which the guard refuses today; and `appointments_occupancy` is not declared |
| `occupancy.rs` is it free | `src/sql`, or `rows()` of a side table | runs inside the write that books: by F's rule it must see its own write, so not SQL. Waits for the table to be declared |
| `hold.rs` bookings of a provider on a day | `Find` and a filter in Rust | inside the write. Reads whole rows of the day: measure; only when a visitor takes "any provider" |
| `hold.rs` coming bookings of a mobile | `Find` and a filter in Rust | inside the write; few rows, a SCAN either way. Capacity and the limit for each mobile: with a second session's run |
| `hours.rs` all records of a type (`load`) | `Find` | easy, the next to go: whole rows with their version, for the owner's page of hours |
| `hours.rs` coming bookings outside the hours | `Find` and a filter in Rust, or `src/sql` | several statuses and a condition on one of them; it runs inside the write, but reads nothing that write changed: could move before it |
| `readiness.rs` the first missing step (5 texts) | `src/sql` | joins and EXISTS. The server's readiness has a `Read`; the texts are put together by `concat!` and must be written out |
| `readiness.rs` hours as a pack wrote them | waits | asks who made a row (`created_by`), which `Find` can't; `src/sql` once the server hands in a `Read` |
| `schedule.rs` the job of a key | waits | `appointments_job_at`, inside the booking's hook |

**The order I would take:** `hours.rs` load; `messages.rs` with `approval_text` on a `Read`; `readiness.rs` into `src/sql`; then `browse.rs` alone, measured; `hold.rs` and `occupancy.rs` last.

Seen beside it, not changed: `hours.rs` compares the start with `now` written as `...+00:00`, not in the kernel's form; that can be wrong only within the second in which a booking starts.
