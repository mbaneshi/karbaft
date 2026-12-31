# SQL out of crm and booking: what goes now, cut into sets

By reading, on dev `97fed9c54` (list by session G, 31 December 2026; put here by session 5). Counts can be off by one or two in a file. Same terms as `docs/operations/2026-12-30-module-queries.md` (#1543): "now" is `find`, `find_as`, `count`, `get` and records in hooks.

| module | all | now | side table | waits for something else |
|---|---|---|---|---|
| crm | 110 | 30 | 11 | 69 |
| appointments | 60 | 35 | 11 | 14 |

**One condition for "now".** Most of these functions take `&mut SqliteConnection` and are called with a `Read` and with a `Tx`; `Records` opens only from those two. The way: a small trait inside the module itself that gives both `conn()` and `records()`. No new name in the kernel.

## The sets

The two zero sets come first, alone and small. Each makes that trait and puts the new form of the shared functions (`fetch`, `closed`, `settings`, `location_tz`) BESIDE the old one, so that the later sets don't touch each other's files.

| Set | Files | Queries | Risk |
|---|---|---|---|
| **crm-0** | new `rows.rs`, `lib.rs` | 3 | low |
| **appt-0** | new `own.rs`, `lib.rs`, `counts.rs`, `rows.rs`, `owner.rs`, `server/booking_facts.rs` | 8 | low; the morning's numbers |
| crm-1 | `prospect.rs` | 5 | a business twice |
| crm-2 | `first_contact.rs`, `inbox.rs` | 4 | "already contacted" |
| crm-3 | `pulse.rs`, `referral.rs` | 6 | a draft twice |
| appt-1 | `upcoming.rs`, `block.rs` | 4 | low |
| appt-2 | `staff.rs`, `tracking.rs`, `confirm.rs` (one call) | 6 | the key against doubles |
| appt-3 | `hours.rs`, `browse.rs` | 5 | SPEED: a visitor waits |
| crm-4 | `nudge.rs`, `notice.rs`, `server/proactive.rs`, `server/api/brief.rs` | 6 | a message to a customer |
| appt-4, after crm-4 | `cancel.rs`, `messages.rs`, `approve.rs`, `server/proactive.rs` | 4 | a message to a patient |
| appt-5 | `due.rs` | 4 | a reminder twice |
| crm-5, last of crm | `outreach.rs`; calls in `offer.rs`, `payments.rs`, `assess.rs` | 6 | sent twice |
| appt-6, last | `hold.rs` | 4 | capacity and the limit of bookings |

After the zero sets, crm-1 to 3 and appt-1 to 3 can go at the same time.

## Four traps

- `COALESCE(state,'draft')` isn't `eq`: a row without `state` gets lost. Filter in Rust.
- `find` gives broken data as `null`; `fetch` is an error today. Keep the error.
- Where the filter is in Rust, the `LIMIT` comes after it.
- `closed` reads all businesses and contacts; with `find` it gets heavier: measure first.

## Rules for a maker

Same answers, same order (say how ties were broken before and now), a broken stored row as before; made-up data only; nothing is sent; no test loosened or removed; no kernel line. Shared numbers (`debt_guard.rs`, `boundary_ratchet.json`, `LEAVES.md`, `line-budget`) are not touched: the commit says how many queries fell, and the one who joins counts. Pattern: `crates/modules/redirects/src/lib.rs` (#1542). One set, one branch (`claude/<set>`), pushed as soon as it compiles, again when the module's tests, the server tests that name it and clippy are green, with exit codes and counts. Ready is a line `Handover: ... | for: steward` in the commit.
