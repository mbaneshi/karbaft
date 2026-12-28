Status 2026-12-28: finished (design for F, nothing built). Stuck: nothing. Next: F reads it.

# Ready constraints between records (design, not a decision)

Input: engine-spec's verdicts (`e8983452c`, 21 calls filed as constraints), each read again in the source on `dev`
`35747afd8`; plus the reads filed as `count`, `find` or `join` that guard a write. Paths are under `crates/modules/`.

## What holds for all of them
- **Where the rule is checked:** by the kernel, inside the write transaction, before the write is committed. Nothing
  new is stored. Indexes a module already creates stay as they are.
- **Two writers:** write transactions are `BEGIN IMMEDIATE` (`crates/core/src/db.rs`), so check and write are one
  step and the second writer sees the first one's row. A raw write passes by such a check, so it is a full
  guarantee only for rows written through the store. Where an index exists, SQLite still holds it for every write.
- **Version before (FD-72):** it finds the same rows and indexes and runs its own checks. A rule that only the new
  version has is not applied by the old one; rows it writes are then treated as old data.
- **Why no new index or trigger:** module setup runs at every start, so a unique index over rows that already break
  it stops the start; and after a return the old version would be bound by a rule it cannot explain.
- **Old data that breaks a rule:** stays, untouched and readable. The rule is asked when a row is new or one of
  the fields it names changes. A read-only check lists the old breaks for the owner; nothing is repaired by itself.
- **On refusal the module needs the row in the way**, not only a no: replays answer "again" and compare fields.
- **Several of these rows are in side tables**, not records. A constraint that serves only record types misses
  `charges_line`, `charges_expense`, `charges_run` and `crm_payment`.

## The four that stay

| | Unique (also: once per request, one row only) | Unique while open | No overlap | Kept while referred to |
|---|---|---|---|---|
| Guarantees | one row per value or pair of values | one row per value among rows in named states | rows with the same owner share no day | a row with others pointing at it is not removed, and named fields stay |
| Replaces | `aliases/src/lib.rs:112`; `charges/src/ledger.rs:208,314,487`; `charges/src/run.rs:236`; `appointments/src/tracking.rs:24`; `appointments/src/hold.rs:267`, `staff.rs:88`; `shop/src/order.rs:601`; `seo/src/lib.rs:304` | `crm/src/payments.rs:122`; `fleet/src/request.rs:269` | `charges/src/records.rs:134` | `charges/src/records.rs:162,207` |
| Owner sees | the module's own sentence, by the field ("this address already has an alias"); a repeated request gets the first answer; a taken code is retried, never shown | "this reference is already used"; "this site name is already asked for" | "the unit has another lease in these days" | "it has money lines; it stays"; "end it and make a new one" |
| Old data | two equal rows stay; editing the value of one asks the rule | two open rows stay; closing one is always allowed | overlapping leases stay; today any save of one is refused, here only a change of unit or days | nothing can break it that the check does not already allow |
| Can SQLite hold it | yes: unique index (several exist already; none for `shop/src/order.rs:601`) | yes: partial unique index | no index; a trigger could | no foreign key over JSON; a trigger could |
| Planted mistake that must turn a test red | check made before the write transaction opens: two writers both succeed | a closed row counted as open: a voided reference cannot be used again | `<` for `<=`: a lease starting the day another ends is accepted | the field rule asked on delete only: the tenant of a lease with money can change |

Partly carried:
- `fleet/src/request.rs:165` asks three rules in one statement (name taken, message already used, one per phone per
  day). The first two fit "unique while open"; the day limit does not, so the call goes only if the statement splits.
- `crm/src/offer.rs:466` (one draft offer per deal) finds the draft to overwrite it. It goes only if the write can
  say "insert, or update the row in the way".

## What falls out

| Candidate or call | Why |
|---|---|
| balance never below zero | no module call checks one |
| declared sum | no module call checks one (`charges/src/remind.rs:57` reads what is owed and guards no write of it) |
| "at most N" (`shop/src/order.rs:978`, `mcp/src/lib.rs:323`, `crm/src/outreach.rs:263`, `pulse.rs:405`, `charges/src/remind.rs:70`) | a count read in the same write transaction holds it |
| `appointments/src/occupancy.rs:192` | already unique over (calendar, cell) on derived rows with expiry; an interval rule would need other stored rows |
| `occupancy.rs:239` `is_free`, `charges/src/run.rs:170` `posted` | answers to a question, not guards: they stay reads |
| `crm/src/pulse.rs:473` | the same call also decides the "stale" mark, so it stays whatever refuses the draft |
| `crm/src/offer.rs:595` | closes the earlier offer; a constraint would refuse instead |
| `content/src/lib.rs:283,404`, `shop/src/order_commands.rs:596` | these are the writes themselves (upsert, insert-or-skip), already held by a key |
| `fleet/src/request.rs:614` | one value across two fields of other rows; one caller |
| `fleet/src/demo.rs:209` | "not present in either of two other record types"; one caller |
| `shop/src/order.rs:966` | holds for visitors only; who writes is not a fact of the row |
| `seo/src/lib.rs:165` | unique over a value the module computes; a constraint would need it stored |
| `charges/src/records.rs:180` | looks inside a list stored in another row |

## The wallet's hold and booking's slots
They stay two things. The hold is a quantity: one row, two numbers, changed only if `balance - held` still covers
the amount (`crates/core/src/wallet.rs`, kernel code, not among the module calls). A slot is identity: a row per
calendar and time cell, unique, with expiry. The second is "unique"; the first is a balance, which no module asks
for today.

## For F to weigh
- About 15 of 387 calls go. These rules make a module safer to write; they do not by themselves remove raw access.
- "No overlap" has one caller (leases). Booking does not use it. By the two-consumers rule it waits.
- Read from the source and not run: no test was written, and nothing was tried against old data.
