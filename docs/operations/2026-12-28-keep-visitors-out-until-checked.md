# Keeping visitors out until the new program is checked

For session 5. Written by session accounts, 28 December. A proposal, not built.

## The answer

Close the site from before the new program starts until it has passed. Then nobody can have written, so any
failure before opening goes back over the backup with no comparison at all, a migration's own changes
included. No digest is needed inside the window; `karb-ctl upgrade-release` already works like this.

A digest taken after the migration would only matter for a failure after opening, and with `deploy`'s smoke
test inside the window there is none. It would add about 7 s per GB twice, to catch one thing: a command
typed on the server during the window, which is lost on the way back (`upgrade-release` loses it too).

## A job that runs in between

None runs. Module jobs (the outbox and subscriptions among them), sends, sweeps and flushes wait for the
site to open and run then; visitors, webhooks and payment returns get 503. What does write: the migration,
the start-up bookkeeping (job rows, expired wallet holds released) and the heartbeat. All of it is undone by
the backup and done again by whichever program starts. Read in the code, and seen once: closed for 90 s, an
empty site's data stayed equal. A sender that does not retry after 503 was not checked.

## What it takes

`upgrade` uses `upgrade-release`'s steps: the upgrade lock, the job record (so a power cut in the window is
taken back at the next start), `close_site`, readiness, for `deploy` the smoke test, open. A program without
closed mode goes on open, with the digest rule as now. About 40 lines of karb-ctl, their tests and new
cases in test-cut. **Not small enough to build beside 13's reading**, so it is not built.

## Seconds closed

About **2 more**: 0.4 s to ready (1 s on a first start), 0.06 s for the smoke commands, the 1 s readiness
poll. Debug build, empty site, no systemd-run. The migration's own time is closed already today (the site is
not serving) and was not measured on a large database. A failed start stays closed up to 60 s.

## The three extra tables

`heartbeat` is one time. `subscription_bookmark` is a name, a number and a time. `job_state` is job names,
run times, outcome codes, a failure count and `paused`; a person pausing a job also writes an event, which
is compared. No customer's work can be read from any of them.

The event an idle site was said to write after about 20 s: not reproduced, closed.
