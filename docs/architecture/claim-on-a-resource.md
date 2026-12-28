# Claim on a resource (KERNEL.md, part 11)

One page, no code. Read at `train/v0.18.44` (8a78d472). F has read it: two kinds, yes. It waits for the founder;
nothing is built from it.

**Proposal: two on purpose, one set of rules.** Keep the wallet's claim and the slot's claim as two
implementations. Give them one vocabulary and one list of tests that runs. Change no stored shape.

## How each does the four steps today

| | Wallet: a quantity (`core/wallet.rs`) | Appointments: one exclusive slot (`modules/appointments`) |
| --- | --- | --- |
| Hold | `hold(capability, ref, amount)`; refused when `balance - held` is too small | `appointment.hold` writes a booking `held`; its hook writes one row per 5-minute cell (`occupancy::sync`) |
| Never twice | one `BEGIN IMMEDIATE` transaction; `CHECK (held_rial <= balance_rial)`; `ref` unique | one `BEGIN IMMEDIATE` transaction; primary key `(calendar_id, cell_start)`; idempotency key unique |
| Capture | `capture(hold, actual)`: at most the held amount; the excess is a separate `adjust` line, only up to what is free | `appointment.confirm` with the SMS code: status `booked`; the cells stay |
| Release | `release(hold)`; nothing if already settled. Captured money does not come back | a status outside `OCCUPYING` frees the cells, **also after capture** (cancel, move) |
| Expiry | 15 minutes; a run-once job per hold, an hourly sweep behind it. **The money stays held until one of them runs** | `hold_min` per service; a job per hold, an hourly pass behind it. **The slot is free at the time itself**: readers skip lapsed cells and the next writer removes them |
| Capture after expiry | succeeds if the job has not run yet (capture does not read `expires_at`) | refused: `confirm` reads the time and expires the booking |
| Crash in between | after the hold: the job releases it. The AI gate also releases a turn's left-over holds (`release_open`) | after the hold, before the SMS: the job expires it. SMS failed: `appointment.release_hold` |
| Two at once | the write turn orders them; the second sees less money | the write turn orders them; the second gets `slot.taken` |

## The same, and not the same

Same: hold, then capture or release, else expiry; a reference that makes a retry harmless; the check and the
write in one transaction; a job per claim with an hourly net behind it.

Not the same:
- **What is counted.** One number against a limit, against many keys that must all be free at once.
- **What capture means.** Money is spent and gone, maybe less than held. A slot stays occupied and can still be
  given back or moved.
- **When expiry takes effect.** When the job runs, against at the time itself.

One form is possible on paper (each cell a quantity of 1 with a limit of 1). It would bend both: money would need
many keys it does not have, and slots would need amounts, partial capture and a ledger. So: two.

## A third one already exists

`core/storage`: an upload reserves bytes against a quota. It is a claim on a quantity, inside one
`BEGIN IMMEDIATE` transaction ("Reserve first, so two uploads can't both pass the same check"). Capture is
`complete_upload`, release is abort, expiry is 24 hours and takes effect at once in the quota sum, with a sweep
that removes the leftovers. It is the wallet's kind, with the slot's way of expiring.

Others, only where the code shows a need:
- **Shop stock:** none. A product has `in_stock` yes or no, no count.
- **A table in a restaurant:** the appointments' resource units are exclusive slots already. No new form.

## Smallest common form (names are a proposal)

Words and rules, no shared trait and no shared table:

| Word | Rule | Wallet | Slot | Storage |
| --- | --- | --- | --- | --- |
| `claim(ref, what, until)` | refused if it does not fit; same `ref`, same claim | `hold` | `appointment.hold` | `start_upload` |
| `keep(claim)` | once; again is harmless | `capture` | `confirm` | `complete_upload` |
| `release(claim)` | again is harmless | `release` | `release_hold`, cancel | `abort_upload` |
| `lapse` | an unkept claim ends at `until`, with or without a running job | job, sweep | cells, job, pass | quota sum, sweep |

For the rows "Wallet's shop front" and "Paid plans": open the wallet's claim as it is (`hold`, `capture`,
`release`, and the spend inside one transaction that paid plans use, `spend_tx`). A module that needs money held
then uses this one and has no reason to build a fourth.

## For KERNEL.md (F's wording)

> The kernel has the rule and the tests of both kinds. It builds the quantity kind itself. The exclusive kind
> lives in appointments today and comes into the kernel when a second module needs it, instead of being copied.
>
> On the day stock is counted in numbers, the quantity kind needs a unit instead of rial, and that changes a
> stored shape. Not now.

## A wallet hold should end at its own time (a separate part of the founder's question)

As a slot and an upload do, the money is free at `until` without any job. Two conditions:

- A late capture is neither refused in silence nor accepted in silence. It is checked like a new spend, up to
  what is free; the rest is recorded with a clear event.
- The caller gives the end time and can extend it. No fixed 15 minutes.

It changes behaviour that callers rely on (a long upload, a long AI turn), so it is asked separately.

## What is stored

Nothing changes. `wallet`, `wallet_hold`, `ledger_entry`, `appointments_occupancy`, the booking records and
`storage_object` keep their shape. A shared claim table would be a new shape and would wait (FD-72).

## One set of rules: one list of tests that all three pass

"One set of rules" means something that runs: the same list, run against the wallet, the slot and storage. Today
there is no such list. This is what the existing tests and code show. A name is a test seen by name; "code" means
the code does it and no test was seen; bodies of the older tests were not read.

| Rule | Wallet (`core/tests/wallet.rs`) | Slot (`modules/appointments/tests`) | Storage (`core/tests/storage.rs`) |
| --- | --- | --- | --- |
| Never twice: two at once, one fits | `concurrent_holds_cannot_overspend` | `concurrent_holds_exactly_one_wins` | one after the other only: `quota_is_checked_before_urls_and_reserves_unfinished_uploads` |
| The same reference again is harmless | `hold_is_idempotent_on_reference` | `idempotent_retry_returns_the_same_booking` | **not held: an upload has no reference; a retry reserves again** |
| Keep once | code | `token_works_once` | code |
| Release again is harmless | code | `release_hold_leaves_a_booked_booking_alone` (after keep); twice: code | **not held: a second abort answers an error** |
| Ends at its own time without a running job | **not held: the money stays held** | `a_hold_left_unconfirmed_frees_the_slot_without_any_job` * | code; the removal: `the_sweep_removes_expired_files_and_abandoned_uploads` |
| A crash in between | `a_stop_between_hold_and_capture_leaves_the_money_held` * (the job frees it) | as above * | the sweep test |

\* on `claude/tender-tesla-k25k7k-claim-tests` (8e858233), not in the train. So is
`releasing_a_captured_hold_gives_nothing_back`.

Three rows of this list fail today, two in storage and one in the wallet. They are what "one set of rules" would
have to change.
