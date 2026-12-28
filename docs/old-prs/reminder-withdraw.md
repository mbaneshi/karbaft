# Withdrawing a waiting reminder: what was found

Read in the code of dev 302c6c80e. Nothing was built or run for this piece.
The task said to stop where the design does not hold; it does not hold in one
case, so there is no branch.

## The case that does not hold: the server itself is off past midnight

- The end-of-day withdrawal would be a run-once job of booking, in the
  `default` lane (`crates/modules/appointments/src/schedule.rs`, `put`).
- Messages leave through `outbox.send`, every 5 seconds, in the `network` lane
  (`crates/server/src/app.rs`, `OUTBOX_JOB`).
- Each lane has its own task, side by side (`spawn_jobs`). A server that was off
  from before the send until after midnight starts with both due, and nothing
  puts the withdrawal first. The reminder can leave with "tomorrow" in it on the
  day itself. The same holds after the site was closed for maintenance.
- Putting the job in the `network` lane makes it worse: a pass runs the
  every-N-seconds jobs first and the run-once jobs after them
  (`crates/core/src/jobs.rs`, `run_due_in`), so the send would always win.

When only the text message provider is down and the server is up, the job runs
at midnight and the design holds.

## Three ways on, one to choose

1. At start, and after maintenance, the `network` lane waits until the `default`
   lane has finished one pass. Small, in `spawn_jobs` only; no new name. A long
   first pass delays messages by as much, and a pass takes a limited number of
   run-once jobs, so a long backlog needs the pass repeated until none is due.
2. The text names the day and never says "tomorrow". Then a late message is late
   and not wrong. It changes the words that patients read.
3. A check just before sending: #972 (check before a message leaves), which waits
   for the change-of-shape design.

My choice is 1.

## What does hold

- **A second run-once job for one booking.** Jobs are held by key, so
  `late:<id>` stands beside `remind:<id>`. It can run the same command,
  `appointment.remind`, so no command is added. `schedule::forget` must learn the
  new key: today it would drop its record, because it keeps only bookings that
  have not been reminded.
- **Withdrawing on cancel** has two callers, `appointment.set_status` and
  `appointment.cancel_by_link`; **on a move** one, `appointment.reschedule`.
- **Moving** makes a new booking, whose own job queues a new reminder with the new
  text when the new day still gets one. To queue it in the same transaction when
  the reminder hour has already passed, `reschedule` has to call `remind_one`
  itself.
- **Removing the row** needs no new status: the daily brief already deletes its
  own waiting messages (`crates/server/src/brief.rs`, `drop_stale`).
- **The owner's line** shows a `reason` when there is no message. Each new reason
  needs its words in Persian, English and Portuguese.
- An approval message that stands for the reminder must not be withdrawn: its
  note carries `reason: approval`.

## One thing the queue cannot tell today

A message being sent and one waiting after a failed try look the same: both are
`pending` with `next_at` ahead. Without a difference, `withdraw` would either
report a message as withdrawn that is just leaving, or refuse one that only waits.

It can be told apart without a column: the claim in `run_due` also clears
`last_error`. Then `pending`, `next_at` ahead and no `last_error` means being sent;
with a `last_error` it is waiting. `last_error` keeps its meaning, the error of
the last finished try.

## The name

`outbox::withdraw(conn, id) -> Withdrawn`, with `Withdrawn` one of `Yes`, `TooLate`
(sent, being sent or failed) and `NotFound`. That is two names in the sdk, the
function and its answer, not one.

## Reasons kept in the booking

A new `reason` in `reminder` (withdrawn on cancel, on a move, too late, already
sent) is a new stored value. An older release shows no line for one it does not
know and keeps it as it is; that is from reading the dashboard, not from a run.
